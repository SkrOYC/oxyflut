//! Readiness gates and Phase 3B promotion binding validation.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use oxyflut_qualification::constitution::load_flow_bindings;
use oxyflut_qualification::evidence::canonical_json_bytes;
use oxyflut_qualification::hash::{Sha256Digest, hash_reader};
use oxyflut_qualification::identifiers::{RepositoryPath, SpecificationVersion};
use oxyflut_qualification::readiness::{
    EXTERNAL_CONTRACT_LOCK_PATH, ExternalContractLockReadinessError, QUALIFICATION_CANDIDATE_ORDER,
    QUALIFICATION_ENVIRONMENT_ORDER, SCORING_ANCHORS_AND_TWO_ASSESSORS_KNOWN_UNKNOWN,
    StagedInputRegistry, external_contract_lock_referent_for_readiness,
    layout_prequalification_identities_complete,
};
use oxyflut_qualification::schema::{SchemaError, SchemaRegistry};
use serde_json::{Map, Value, json};
use thiserror::Error;

use super::digests::{self, DigestError};
use super::schema::ContractSchemaError;
use super::traceability::{
    BASELINE_SCHEMA_VERSION, CAPABILITY_BASELINE_SCHEMA, TraceabilityError,
    validate_baseline_structure,
};

#[path = "readiness_promotion.rs"]
mod promotion;

const LOCK_PATH: &str = "qualification/contracts/qualification-lock.json";
const PHASE_PATH: &str = "qualification/contracts/specification-phase.json";
const PLATFORM_CONTRACTS_PATH: &str = "qualification/contracts/platform-contracts.json";
const RAW_MEASUREMENT_SCHEMA_PATH: &str = "qualification/data-models/raw-measurement.schema.json";
const TOOLCHAIN_MANIFEST_PATH: &str = "qualification/tools/native-contract-toolchain.json";
const LOCK_SCHEMA: &str = "urn:oxyflut:schema:qualification-lock:7";
const PHASE_SCHEMA: &str = "urn:oxyflut:schema:specification-phase:2";
const PLATFORM_SCHEMA: &str = "urn:oxyflut:schema:platform-contracts:5";
const EXTERNAL_LOCK_SCHEMA: &str = "urn:oxyflut:schema:external-contract-lock:1";
const COMPARATIVE_INPUTS: [(&str, &str); 2] = [
    ("scoringAnchors", "two-entrant-scoring-anchors"),
    ("assessors", "two-entrant-assessors"),
];
const INVENTORY_VALUE_FIELDS: [&str; 12] = [
    "operatingSystem",
    "minimumVersion",
    "architecture",
    "hardwareId",
    "gpuId",
    "driverVersion",
    "compilerIdentity",
    "sdkIdentity",
    "rustToolchain",
    "compositor",
    "session",
    "protocolVersion",
];
const INVENTORY_MISSING_REASONS: [&str; 9] = [
    "not-declared-by-lock",
    "manual-capture",
    "unavailable-on-host",
    "source-unavailable",
    "unsupported-by-source",
    "not-active-session",
    "not-installed",
    "inventory-exceeds-bound",
    "ambiguous-source",
];
const SCHEMA_WAYLAND_REQUIRED_INTERFACES: [&str; 8] = [
    "wl_compositor",
    "wl_shm",
    "wl_seat",
    "wl_output",
    "xdg_wm_base",
    "zwp_linux_dmabuf_v1",
    "wp_viewporter",
    "wp_fractional_scale_manager_v1",
];

/// The validation state of one readiness gate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum GateStatus {
    /// The committed lock claims the gate and every required input validates.
    Ready,
    /// The lock is valid but the gate remains deliberately open.
    Open(Vec<String>),
}

impl GateStatus {
    /// Returns the remaining content-free known-unknown identifiers for an open gate.
    #[must_use]
    pub(crate) fn remaining_known_unknowns(&self) -> &[String] {
        match self {
            Self::Ready => &[],
            Self::Open(known_unknowns) => known_unknowns,
        }
    }
}

/// The Phase 3B promotion state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PromotionStatus {
    /// The active Phase 3A specification does not claim production promotion.
    NotClaimed,
}

/// The content-free result of validating lock readiness and promotion inputs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ReadinessReport {
    /// Candidate implementation readiness state.
    pub(crate) candidate_implementation: GateStatus,
    /// Measurement readiness state.
    pub(crate) measurement: GateStatus,
    /// Production-promotion resolution state.
    pub(crate) promotion: PromotionStatus,
}

/// Reports why readiness or promotion validation failed.
#[derive(Debug, Error)]
pub(crate) enum ReadinessError {
    /// The local schema registry required for typed artifacts could not be compiled.
    #[error("readiness schema registry failed")]
    SchemaRegistry(#[source] ContractSchemaError),
    /// A typed document violated its declared local schema.
    #[error("readiness typed document failed schema validation")]
    Schema {
        /// The typed document family.
        family: &'static str,
        /// The schema validator failure.
        #[source]
        source: SchemaError,
    },
    /// A local readiness input could not be read.
    #[error("could not read readiness input")]
    Io {
        /// The affected local path.
        path: PathBuf,
        /// The underlying filesystem error.
        #[source]
        source: io::Error,
    },
    /// A local readiness input could not be parsed as JSON.
    #[error("could not parse readiness input")]
    Json {
        /// The affected local path.
        path: PathBuf,
        /// The parser failure.
        #[source]
        source: serde_json::Error,
    },
    /// A repository-relative immutable reference failed confinement or digest validation.
    #[error("immutable readiness reference failed")]
    Digest(#[from] DigestError),
    /// A required readiness relationship was absent, malformed, or inconsistent.
    #[error("readiness invariant failed: {code}")]
    Invariant {
        /// Stable content-free failure code.
        code: &'static str,
    },
    /// A lock claimed readiness while a required input remained unresolved.
    #[error("readiness gate was claimed before inputs resolved")]
    InvalidClaim {
        /// The incorrectly claimed gate.
        gate: &'static str,
    },
    /// A baseline or qualification evidence record failed shared semantic validation.
    #[error("qualification traceability validation failed")]
    Traceability(#[from] TraceabilityError),
    /// A production artifact cannot prove its required lock, candidate, and version binding.
    #[error("artifact cannot prove lock binding: {key}")]
    ArtifactCannotProveBinding {
        /// The Phase 3B promotion artifact key.
        key: &'static str,
    },
}

/// Distinguishes readiness-gate errors from promotion-only errors.
#[derive(Debug, Error)]
pub(crate) enum ReadinessValidationError {
    /// A lock input or readiness gate failed validation.
    #[error("readiness validation failed")]
    Readiness(#[from] ReadinessError),
    /// A Phase 3B promotion artifact failed validation after readiness succeeded.
    #[error("promotion validation failed")]
    Promotion(#[source] ReadinessError),
}

impl ReadinessValidationError {
    /// Returns whether the failure occurred only while resolving Phase 3B promotion artifacts.
    #[must_use]
    pub(crate) fn is_promotion_only(&self) -> bool {
        matches!(self, Self::Promotion(_))
    }

    #[cfg(test)]
    fn into_readiness_error(self) -> ReadinessError {
        match self {
            Self::Readiness(error) | Self::Promotion(error) => error,
        }
    }
}

/// Validates the committed lock, requested immutable bindings, and specification phase.
///
/// # Errors
///
/// Returns a typed readiness or promotion error for an invalid lock claim, a malformed local input, a missing or mismatched immutable reference, or unresolved production promotion.
pub(crate) fn validate_workspace(root: &Path) -> Result<ReadinessReport, ReadinessValidationError> {
    validate_workspace_for(root, ValidationScope::Full)
}

/// Verifies the lock for candidate status, including comparative inputs used by claimed measurement.
pub(crate) fn validate_candidate_workspace(
    root: &Path,
) -> Result<ReadinessReport, ReadinessValidationError> {
    validate_workspace_for(root, ValidationScope::CandidateImplementation)
}

#[derive(Clone, Copy)]
enum ValidationScope {
    Full,
    CandidateImplementation,
}

fn validate_workspace_for(
    root: &Path,
    scope: ValidationScope,
) -> Result<ReadinessReport, ReadinessValidationError> {
    let registry =
        super::schema::compile_workspace(root).map_err(ReadinessError::SchemaRegistry)?;
    let lock_path = root.join(LOCK_PATH);
    let phase_path = root.join(PHASE_PATH);
    let lock = read_json(&lock_path)?;
    let phase = read_json(&phase_path)?;
    validate_schema(&registry, LOCK_SCHEMA, &lock, "qualification-lock")?;
    validate_schema(&registry, PHASE_SCHEMA, &phase, "specification-phase")?;
    validate_documents_with_attribution(root, &lock, &phase, &registry, scope)
}

/// Validates a readiness fixture after resolving its manifest-relative Rustup paths.
///
/// Fixture files retain a host-independent Rustup path. This test-only loader resolves that path
/// through the staged manifest without modifying the fixture bytes that promotion digests bind.
#[cfg(test)]
pub(crate) fn validate_fixture_workspace(
    root: &Path,
) -> Result<ReadinessReport, ReadinessValidationError> {
    let registry =
        super::schema::compile_workspace(root).map_err(ReadinessError::SchemaRegistry)?;
    let lock_path = root.join(LOCK_PATH);
    let phase_path = root.join(PHASE_PATH);
    let mut lock = read_json(&lock_path)?;
    let manifest_path = root.join(TOOLCHAIN_MANIFEST_PATH);
    let manifest = crate::toolchain::ToolchainManifest::from_json(
        &fs::read(&manifest_path).map_err(|source| ReadinessError::Io {
            path: manifest_path,
            source,
        })?,
    )
    .map_err(|_| invariant("resolved-tool-manifest"))?;
    let tools = lock
        .get_mut("resolvedTools")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| invariant("resolved-tool-manifest"))?;
    *tools = crate::toolchain::lock::resolve_fixture_rustup_paths(&manifest, tools)
        .map_err(|_| invariant("resolved-tool-manifest"))?;
    let phase = read_json(&phase_path)?;
    validate_schema(&registry, LOCK_SCHEMA, &lock, "qualification-lock")?;
    validate_schema(&registry, PHASE_SCHEMA, &phase, "specification-phase")?;
    validate_documents_with_attribution(root, &lock, &phase, &registry, ValidationScope::Full)
}

#[cfg(test)]
pub(crate) fn validate_documents(
    root: &Path,
    lock: &Value,
    phase: &Value,
    registry: &SchemaRegistry,
) -> Result<ReadinessReport, ReadinessError> {
    validate_documents_with_attribution(root, lock, phase, registry, ValidationScope::Full)
        .map_err(ReadinessValidationError::into_readiness_error)
}

fn validate_documents_with_attribution(
    root: &Path,
    lock: &Value,
    phase: &Value,
    registry: &SchemaRegistry,
    scope: ValidationScope,
) -> Result<ReadinessReport, ReadinessValidationError> {
    let active_version = string_field(phase, "specificationVersion")?;
    let entered_candidates = validate_entered_candidates(lock)?;
    validate_environment_sequence_prefix(lock, "candidateImplementationReady")?;
    validate_environment_sequence_prefix(lock, "measurementReady")?;
    validate_measurement_implies_candidate(lock)?;
    validate_environment_inventory_bindings(root, lock)?;

    let mut candidate_issues = Vec::new();
    let mut measurement_issues = Vec::new();
    let mut verify_comparative_inputs = matches!(scope, ValidationScope::Full);
    for (environment, key) in ordered_environments() {
        let environment_candidate_issues =
            candidate_input_issues_scoped(root, lock, active_version, registry, environment)?;
        let environment_candidate_claimed =
            environment_flag(lock, key, "candidateImplementationReady")?;
        if environment_candidate_claimed && !environment_candidate_issues.is_empty() {
            return Err(ReadinessError::InvalidClaim {
                gate: "candidate-implementation",
            }
            .into());
        }
        let environment_measurement_issues = measurement_input_issues(
            root,
            lock,
            active_version,
            registry,
            environment,
            environment_candidate_claimed,
            &environment_candidate_issues,
            &entered_candidates,
        )?;
        let environment_measurement_claimed = environment_flag(lock, key, "measurementReady")?;
        if environment_measurement_claimed && !environment_measurement_issues.is_empty() {
            return Err(ReadinessError::InvalidClaim {
                gate: "measurement",
            }
            .into());
        }
        verify_comparative_inputs |= environment_measurement_claimed;
        append_unique_issues(&mut candidate_issues, environment_candidate_issues);
        append_unique_issues(&mut measurement_issues, environment_measurement_issues);
    }

    if verify_comparative_inputs && entered_candidates.len() == 2 {
        let policy = object_field(lock, "measurementPolicy")?;
        for (field, _) in COMPARATIVE_INPUTS {
            if let Some(digest) = policy.get(field).and_then(Value::as_str) {
                let path = staged_policy_path(field)?;
                let _ =
                    digests::verify_reference(root, path, digest).map_err(ReadinessError::from)?;
            }
        }
    }

    let candidate_claimed = all_environments_claim(lock, "candidateImplementationReady")?;
    let candidate_implementation = gate_status(
        candidate_claimed,
        "candidate-implementation-ready-not-claimed",
        candidate_issues,
    );
    let measurement_claimed = all_environments_claim(lock, "measurementReady")?;
    let measurement = gate_status(
        measurement_claimed,
        "measurement-ready-not-claimed",
        measurement_issues,
    );

    let promotion = match string_field(phase, "phase")? {
        "qualification-3a" => PromotionStatus::NotClaimed,
        "production-3b" => {
            if !matches!(measurement, GateStatus::Ready) {
                return Err(invariant("promotion-measurement-readiness").into());
            }
            promotion::resolve(root, lock, phase, registry)
                .map_err(ReadinessValidationError::Promotion)?;
            return Err(ReadinessValidationError::Promotion(invariant(
                "promotion-untyped-artifact-set",
            )));
        }
        _ => return Err(invariant("specification-phase").into()),
    };

    let report = ReadinessReport {
        candidate_implementation,
        measurement,
        promotion,
    };
    // Verify resolved tools last so invalid claims and promotion errors remain actionable.
    let tools = array_field(lock, "resolvedTools")?;
    if !tools.is_empty() {
        verify_resolved_tools(root, tools)?;
    }
    Ok(report)
}

fn ordered_environments() -> [(&'static str, &'static str); 4] {
    [
        ("wayland", "wayland-linux-x86_64"),
        ("x11", "x11-linux-x86_64"),
        ("macos", "macos-arm64"),
        ("windows", "windows-x86_64"),
    ]
}

fn environment_flag(lock: &Value, key: &str, field: &str) -> Result<bool, ReadinessError> {
    lock.pointer(&format!("/referenceEnvironments/{key}/{field}"))
        .and_then(Value::as_bool)
        .ok_or_else(|| invariant("readiness-flag"))
}

fn all_environments_claim(lock: &Value, field: &str) -> Result<bool, ReadinessError> {
    ordered_environments()
        .into_iter()
        .map(|(_, key)| environment_flag(lock, key, field))
        .try_fold(true, |all, claimed| claimed.map(|claimed| all && claimed))
}

fn validate_environment_sequence_prefix(lock: &Value, field: &str) -> Result<(), ReadinessError> {
    let mut earlier_open = false;
    for (_, key) in ordered_environments() {
        let claimed = environment_flag(lock, key, field)?;
        if claimed && earlier_open {
            return fail("environment-sequence-prefix");
        }
        earlier_open |= !claimed;
    }
    Ok(())
}

fn validate_measurement_implies_candidate(lock: &Value) -> Result<(), ReadinessError> {
    for (_, key) in ordered_environments() {
        if environment_flag(lock, key, "measurementReady")?
            && !environment_flag(lock, key, "candidateImplementationReady")?
        {
            return fail("measurement-without-candidate-readiness");
        }
    }
    Ok(())
}

fn validate_entered_candidates(lock: &Value) -> Result<Vec<&'static str>, ReadinessError> {
    let sequence = object_field(lock, "qualificationSequence")?;
    let candidate_order = string_array_from_object(sequence, "candidateOrder")?;
    if candidate_order != QUALIFICATION_CANDIDATE_ORDER {
        return fail("candidate-order");
    }
    let environment_order = string_array_from_object(sequence, "environmentOrder")?;
    if environment_order != QUALIFICATION_ENVIRONMENT_ORDER {
        return fail("environment-order");
    }

    let values = object_value(sequence, "enteredCandidates")?
        .as_array()
        .ok_or_else(|| invariant("entered-candidates"))?;
    let mut entered = Vec::with_capacity(values.len());
    for value in values {
        match value.as_str() {
            Some("integrated") => entered.push("integrated"),
            Some("focused") => entered.push("focused"),
            Some(_) | None => return fail("entered-candidates"),
        }
    }
    if entered.len() > QUALIFICATION_CANDIDATE_ORDER.len()
        || entered.as_slice() != &QUALIFICATION_CANDIDATE_ORDER[..entered.len()]
    {
        return fail("entered-candidates-prefix");
    }
    Ok(entered)
}

fn string_array_from_object<'a>(
    value: &'a Map<String, Value>,
    field: &str,
) -> Result<Vec<&'a str>, ReadinessError> {
    object_value(value, field)?
        .as_array()
        .ok_or_else(|| invariant("qualification-sequence"))?
        .iter()
        .map(|value| {
            value
                .as_str()
                .ok_or_else(|| invariant("qualification-sequence"))
        })
        .collect()
}

fn validate_environment_inventory_bindings(
    root: &Path,
    lock: &Value,
) -> Result<(), ReadinessError> {
    for (short, key) in ordered_environments() {
        validate_environment_inventory_binding(root, lock, short, key)?;
    }
    Ok(())
}

fn validate_environment_inventory_binding(
    root: &Path,
    lock: &Value,
    short: &str,
    key: &str,
) -> Result<(), ReadinessError> {
    let environment = object_value(object_field(lock, "referenceEnvironments")?, key)?
        .as_object()
        .ok_or_else(|| invariant("reference-environment"))?;
    let candidate_claimed = environment_flag(lock, key, "candidateImplementationReady")?;
    for binding_name in ["projection", "inventory"] {
        let binding = object_value(environment, binding_name)?
            .as_object()
            .ok_or_else(|| invariant("environment-artifact-binding"))?;
        let path = binding
            .get("path")
            .ok_or_else(|| invariant("environment-artifact-binding"))?;
        let digest = binding
            .get("sha256")
            .ok_or_else(|| invariant("environment-artifact-binding"))?;
        match (path, digest) {
            (Value::Null, Value::Null) if candidate_claimed => {
                return fail("candidate-environment-capture-binding");
            }
            (Value::Null, Value::Null) => {}
            (Value::String(path), Value::String(digest)) => {
                if binding_name == "inventory" {
                    let projection_path = environment
                        .get("projection")
                        .and_then(Value::as_object)
                        .and_then(|projection| projection.get("path"))
                        .and_then(Value::as_str)
                        .ok_or_else(|| invariant("environment-inventory-name"))?;
                    if companion_inventory_path(projection_path) != *path {
                        return fail("environment-inventory-name");
                    }
                }
                let verified = digests::verify_reference(root, path, digest)?;
                let artifact = read_json(&verified.resolved_path)?;
                if binding_name == "projection" {
                    for field in [
                        "operatingSystem",
                        "minimumVersion",
                        "hardwareId",
                        "gpuId",
                        "driverVersion",
                        "systemPackageLockDigest",
                    ] {
                        if artifact.get(field) != environment.get(field) {
                            return fail("environment-projection-binding");
                        }
                    }
                } else {
                    if artifact.get("environment").and_then(Value::as_str) != Some(short) {
                        return fail("environment-inventory-binding");
                    }
                    if !validate_environment_inventory_document(short, &artifact) {
                        return fail("environment-inventory-document");
                    }
                    let projection = object_value(environment, "projection")?
                        .as_object()
                        .ok_or_else(|| invariant("environment-artifact-binding"))?;
                    let artifact_projection = artifact
                        .get("lockProjection")
                        .and_then(Value::as_object)
                        .ok_or_else(|| invariant("environment-inventory-binding"))?;
                    if artifact_projection.get("path") != projection.get("path")
                        || artifact_projection.get("sha256") != projection.get("sha256")
                    {
                        return fail("environment-inventory-binding");
                    }
                    let (Some(projection_path), Some(projection_digest)) = (
                        projection.get("path").and_then(Value::as_str),
                        projection.get("sha256").and_then(Value::as_str),
                    ) else {
                        return fail("environment-inventory-binding");
                    };
                    let verified_projection =
                        digests::verify_reference(root, projection_path, projection_digest)?;
                    let projection_document = read_json(&verified_projection.resolved_path)?;
                    if !inventory_matches_projection_and_lock(
                        &artifact,
                        &projection_document,
                        environment,
                    ) {
                        return fail("environment-inventory-projection");
                    }
                }
            }
            _ => return fail("environment-artifact-binding-pair"),
        }
    }
    Ok(())
}

fn companion_inventory_path(projection_path: &str) -> String {
    let stem = projection_path
        .strip_suffix(".json")
        .unwrap_or(projection_path);
    format!("{stem}.inventory.json")
}

fn validate_environment_inventory_document(environment: &str, artifact: &Value) -> bool {
    let Some(object) = artifact.as_object() else {
        return false;
    };
    if object.len() != INVENTORY_VALUE_FIELDS.len() + 3
        || object.get("environment").and_then(Value::as_str) != Some(environment)
        || INVENTORY_VALUE_FIELDS
            .iter()
            .any(|field| !inventory_value_valid(object.get(*field)))
        || !object.contains_key("lockProjection")
        || !object.contains_key("systemPackageLock")
    {
        return false;
    }
    if !inventory_projection_valid(object.get("lockProjection"))
        || !system_package_lock_valid(object.get("systemPackageLock"))
    {
        return false;
    }
    environment != "wayland"
        || object
            .get("protocolVersion")
            .and_then(inventory_observed_value)
            .is_some_and(wayland_protocol_has_schema_required_interfaces)
}

fn inventory_projection_valid(value: Option<&Value>) -> bool {
    let Some(object) = value.and_then(Value::as_object) else {
        return false;
    };
    object.len() == 2
        && object
            .get("path")
            .and_then(Value::as_str)
            .is_some_and(|path| RepositoryPath::parse(path).is_ok())
        && object
            .get("sha256")
            .and_then(Value::as_str)
            .is_some_and(|digest| digest.parse::<Sha256Digest>().is_ok())
}

fn inventory_value_valid(value: Option<&Value>) -> bool {
    let Some(object) = value.and_then(Value::as_object) else {
        return false;
    };
    if object.len() != 2 {
        return false;
    }
    match object.get("status").and_then(Value::as_str) {
        Some("observed") => object
            .get("value")
            .and_then(Value::as_str)
            .is_some_and(valid_inventory_observed_value),
        Some("missing") => object
            .get("reason")
            .and_then(Value::as_str)
            .is_some_and(|reason| INVENTORY_MISSING_REASONS.contains(&reason)),
        Some(_) | None => false,
    }
}

fn valid_inventory_observed_value(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(byte, b'.' | b'-' | b'_' | b':' | b'+' | b'=' | b'/' | b'~')
        })
}

fn inventory_observed_value(value: &Value) -> Option<&str> {
    let object = value.as_object()?;
    (object.get("status").and_then(Value::as_str) == Some("observed"))
        .then(|| object.get("value").and_then(Value::as_str))?
}

fn inventory_missing_reason(value: &Value) -> Option<&str> {
    let object = value.as_object()?;
    (object.get("status").and_then(Value::as_str) == Some("missing"))
        .then(|| object.get("reason").and_then(Value::as_str))?
}

fn inventory_matches_projection_and_lock(
    inventory: &Value,
    projection: &Value,
    environment: &Map<String, Value>,
) -> bool {
    for field in [
        "operatingSystem",
        "minimumVersion",
        "hardwareId",
        "gpuId",
        "driverVersion",
    ] {
        let Some(observation) = inventory.get(field) else {
            return false;
        };
        if !inventory_observation_matches_lock_value(
            observation,
            projection.get(field),
            environment.get(field),
        ) {
            return false;
        }
    }
    let Some(digest) = inventory
        .get("systemPackageLock")
        .and_then(Value::as_object)
        .and_then(|package_lock| package_lock.get("digest"))
    else {
        return false;
    };
    inventory_observation_matches_lock_value(
        digest,
        projection.get("systemPackageLockDigest"),
        environment.get("systemPackageLockDigest"),
    )
}

fn inventory_observation_matches_lock_value(
    observation: &Value,
    projection_value: Option<&Value>,
    lock_value: Option<&Value>,
) -> bool {
    if let Some(observed) = inventory_observed_value(observation) {
        return matches!(projection_value, Some(Value::String(value)) if value == observed)
            && matches!(lock_value, Some(Value::String(value)) if value == observed);
    }
    inventory_missing_reason(observation).is_some()
        && matches!(projection_value, Some(Value::Null))
        && matches!(lock_value, Some(Value::Null))
}

fn system_package_lock_valid(value: Option<&Value>) -> bool {
    let Some(object) = value.and_then(Value::as_object) else {
        return false;
    };
    if object.len() != 2 {
        return false;
    }
    let digest = object.get("digest");
    if !inventory_value_valid(digest) {
        return false;
    }
    let Some(packages) = object.get("packages").and_then(Value::as_array) else {
        return false;
    };
    if packages.len() > 64 {
        return false;
    }
    let mut records = Vec::with_capacity(packages.len());
    for package in packages {
        let Some(package) = package.as_object() else {
            return false;
        };
        if package.len() != 2 {
            return false;
        }
        let Some(name) = package.get("name").and_then(Value::as_str) else {
            return false;
        };
        if !valid_inventory_observed_value(name) {
            return false;
        }
        let version = package.get("version");
        if !inventory_value_valid(version) {
            return false;
        }
        let Some(version) = version else {
            return false;
        };
        records.push((name, version));
    }
    let mut names = records.iter().map(|(name, _)| *name).collect::<Vec<_>>();
    names.sort_unstable();
    if names.windows(2).any(|pair| pair[0] == pair[1]) {
        return false;
    }
    match digest.and_then(inventory_observed_value) {
        Some(expected) => !records.is_empty() && system_package_digest_matches(expected, &records),
        None => {
            records.is_empty()
                || records
                    .iter()
                    .any(|(_, version)| inventory_missing_reason(version).is_some())
        }
    }
}

fn system_package_digest_matches(expected: &str, records: &[(&str, &Value)]) -> bool {
    let Some(canonical_records) = records
        .iter()
        .map(|(name, version)| {
            inventory_observed_value(version)
                .map(|version| json!({"name": name, "version": version}))
        })
        .collect::<Option<Vec<_>>>()
    else {
        return false;
    };
    let Ok(bytes) = canonical_json_bytes(&Value::Array(canonical_records)) else {
        return false;
    };
    hash_reader(io::Cursor::new(bytes)).is_ok_and(|digest| digest.to_string() == expected)
}

fn wayland_protocol_has_schema_required_interfaces(value: &str) -> bool {
    let Some(serialized) = value.strip_prefix("wayland-") else {
        return false;
    };
    if serialized.is_empty() {
        return false;
    }
    let segments = serialized.split('-').collect::<Vec<_>>();
    let (pairs, remainder) = segments.as_chunks::<2>();
    if !remainder.is_empty() {
        return false;
    }
    let mut interfaces = Vec::with_capacity(pairs.len());
    for pair in pairs {
        let interface = pair[0];
        let version = pair[1];
        if interface.is_empty()
            || version.is_empty()
            || !version.bytes().all(|byte| byte.is_ascii_digit())
            || interfaces.iter().any(|(seen, _)| seen == &interface)
        {
            return false;
        }
        interfaces.push((interface, version));
    }
    SCHEMA_WAYLAND_REQUIRED_INTERFACES.iter().all(|required| {
        interfaces
            .iter()
            .any(|(interface, _)| interface == required)
    })
}

#[cfg(test)]
fn candidate_input_issues(
    root: &Path,
    lock: &Value,
    active_version: &str,
    registry: &SchemaRegistry,
) -> Result<Vec<String>, ReadinessError> {
    let mut issues = Vec::new();
    for (environment, _) in ordered_environments() {
        append_unique_issues(
            &mut issues,
            candidate_input_issues_scoped(root, lock, active_version, registry, environment)?,
        );
    }
    sort_and_deduplicate(&mut issues);
    Ok(issues)
}

// The per-environment scope exists for the workspace source-admission test. Production
// per-environment lock-status reporting belongs to OXY-N015 and reuses this scoping then.
#[cfg(test)]
pub(crate) fn candidate_input_issues_for_environment(
    root: &Path,
    lock: &Value,
    active_version: &str,
    registry: &SchemaRegistry,
    environment: &'static str,
) -> Result<Vec<String>, ReadinessError> {
    let key = oxyflut_qualification::readiness::qualification_lock_environment_key(environment)
        .ok_or_else(|| invariant("reference-environment"))?;
    validate_environment_inventory_binding(root, lock, environment, key)?;
    candidate_input_issues_scoped(root, lock, active_version, registry, environment)
}

fn candidate_input_issues_scoped(
    root: &Path,
    lock: &Value,
    active_version: &str,
    registry: &SchemaRegistry,
    scope: &'static str,
) -> Result<Vec<String>, ReadinessError> {
    let mut issues = string_array_field(lock, "preImplementationKnownUnknowns")?;
    issues.retain(|issue| {
        issue != SCORING_ANCHORS_AND_TWO_ASSESSORS_KNOWN_UNKNOWN
            && (matches!(scope, "macos" | "windows")
                || issue != "complete-ime-editing-geometry-and-accessibility-maps")
            && !ordered_environments().into_iter().any(|(other, _)| {
                other != scope
                    && (issue
                        .starts_with(&format!("{other}-minimum-platform-and-protocol-versions"))
                        || issue.starts_with(&format!(
                            "{other}-hardware-gpu-driver-and-system-package-locks"
                        )))
            })
    });
    let source_pins = object_field(lock, "sourcePins")?;
    let engine_commit = string_field(object_value(source_pins, "flutterEngine")?, "commit")?;
    let artifacts = object_field(lock, "candidateArtifacts")?;
    for artifact in ["darwin-arm64", "linux-x64", "windows-x64"] {
        let artifact = object_value(artifacts, artifact)?
            .as_object()
            .ok_or_else(|| invariant("candidate-artifact"))?;
        if !artifact
            .get("httpVerified")
            .and_then(Value::as_bool)
            .ok_or_else(|| invariant("candidate-artifact"))?
        {
            issues.push("candidate-artifact-http-verification".to_owned());
        }
        require_equal(
            string_from(artifact, "sourceRevision")?,
            engine_commit,
            "candidate-artifact-source-revision",
        )?;
        require_digest_or_issue(artifact, "sha256", "candidate-artifact-digest", &mut issues)?;
        require_positive_integer_or_issue(
            artifact,
            "sizeBytes",
            "candidate-artifact-size",
            &mut issues,
        )?;
    }

    let environments = object_field(lock, "referenceEnvironments")?;
    for (short, key) in ordered_environments() {
        if scope != short {
            continue;
        }
        let environment = object_value(environments, key)?
            .as_object()
            .ok_or_else(|| invariant("reference-environment"))?;
        for field in ["minimumVersion", "hardwareId", "gpuId", "driverVersion"] {
            require_nonempty_string_or_issue(
                environment,
                field,
                &format!("{short}-reference-environment-identity"),
                &mut issues,
            )?;
        }
        require_digest_or_issue(
            environment,
            "systemPackageLockDigest",
            &format!("{short}-reference-environment-package-lock"),
            &mut issues,
        )?;
    }

    let workload = object_field(lock, "workload")?;
    for field in [
        "referenceApplication",
        "scenes",
        "interactionScripts",
        "fonts",
        "assets",
        "windowMatrix",
        "cacheStates",
        "releaseFlags",
    ] {
        require_digest_or_issue(workload, field, "workload-input", &mut issues)?;
    }

    let policy = object_field(lock, "measurementPolicy")?;
    require_bound_digest_or_issue(
        root,
        policy,
        "rawMeasurementSchema",
        RAW_MEASUREMENT_SCHEMA_PATH,
        "raw-measurement-schema",
        &mut issues,
    )?;
    require_bound_digest_or_issue(
        root,
        policy,
        "platformContracts",
        PLATFORM_CONTRACTS_PATH,
        "platform-contracts",
        &mut issues,
    )?;
    validate_external_contract_lock(root, lock, policy, registry, &mut issues)?;
    for field in [
        "sampleValidityRules",
        "fuzzCorpora",
        "securityPatchRehearsal",
    ] {
        require_bound_digest_or_issue(
            root,
            policy,
            field,
            staged_policy_path(field)?,
            "measurement-policy-input",
            &mut issues,
        )?;
    }
    for (field, path, issue) in [
        (
            "layoutQualificationRecordSchema",
            "qualification/data-models/layout-qualification-record.schema.json",
            "layout-qualification-record-schema",
        ),
        (
            "layoutPrequalificationRunSchema",
            "qualification/data-models/layout-prequalification-run.schema.json",
            "layout-prequalification-run-schema",
        ),
        (
            "layoutPrequalificationSuiteSchema",
            "qualification/data-models/layout-prequalification-suite.schema.json",
            "layout-prequalification-suite-schema",
        ),
        (
            "layoutVisitCorpus",
            "qualification/staged/layout-visit-corpus.json",
            "layout-visit-corpus",
        ),
        (
            "layoutVisitCountingRules",
            "qualification/staged/layout-visit-counting-rules.json",
            "layout-visit-counting-rules",
        ),
    ] {
        require_bound_digest_or_issue(root, policy, field, path, issue, &mut issues)?;
    }
    require_positive_integer_or_issue(policy, "layoutVisitCap", "layout-visit-cap", &mut issues)?;
    require_layout_identities_or_issue(policy, &mut issues)?;
    validate_capability_baseline(root, policy, active_version, registry, &mut issues)?;
    validate_platform_contracts_scoped(
        root,
        policy,
        active_version,
        registry,
        &mut issues,
        scope,
        None,
    )?;

    let tools = array_field(lock, "resolvedTools")?;
    if tools.is_empty() {
        issues.push("resolved-tools".to_owned());
    }
    for tool in tools {
        let tool = tool.as_object().ok_or_else(|| invariant("resolved-tool"))?;
        for field in [
            "name",
            "version",
            "sourceIdentity",
            "hostTriple",
            "licenseId",
            "executablePath",
        ] {
            require_nonempty_string_or_issue(tool, field, "resolved-tool", &mut issues)?;
        }
        require_digest_or_issue(tool, "sha256", "resolved-tool-digests", &mut issues)?;
    }
    sort_and_deduplicate(&mut issues);
    Ok(issues)
}

fn require_layout_identities_or_issue(
    policy: &Map<String, Value>,
    issues: &mut Vec<String>,
) -> Result<(), ReadinessError> {
    let Some(value) = policy.get("layoutPrequalificationIdentities") else {
        return fail("layout-prequalification-identities");
    };
    if value.is_null() {
        issues.push("layout-prequalification-identities".to_owned());
        return Ok(());
    }
    if !layout_prequalification_identities_complete(policy) {
        issues.push("layout-prequalification-identities".to_owned());
    }
    Ok(())
}

fn validate_platform_contracts_scoped(
    root: &Path,
    policy: &Map<String, Value>,
    active_version: &str,
    registry: &SchemaRegistry,
    issues: &mut Vec<String>,
    scope: &str,
    measurement_candidates: Option<&[&str]>,
) -> Result<(), ReadinessError> {
    let Some(digest) = policy.get("platformContracts") else {
        return fail("platform-contracts");
    };
    if digest.is_null() {
        issues.push("platform-contracts".to_owned());
        return Ok(());
    }
    let digest = digest
        .as_str()
        .ok_or_else(|| invariant("platform-contracts"))?;
    let verified = digests::verify_reference(root, PLATFORM_CONTRACTS_PATH, digest)?;
    let value = read_json(&verified.resolved_path)?;
    validate_schema(registry, PLATFORM_SCHEMA, &value, "platform-contracts")?;
    if string_field(&value, "specificationVersion")? != active_version {
        return fail("platform-contracts-specification-version");
    }
    let environments = object_field(&value, "environments")?;
    let Some(mut selected) = environments.get(scope).cloned() else {
        return fail("platform-environment");
    };
    let selected_object = selected
        .as_object_mut()
        .ok_or_else(|| invariant("platform-environment"))?;
    selected_object.remove("status");
    selected_object.remove("openQuestions");
    if let Some(candidates) = measurement_candidates {
        for field in ["accessibilityMaps", "allocations"] {
            if let Some(rows) = selected_object
                .get_mut(field)
                .and_then(Value::as_object_mut)
            {
                rows.retain(|candidate, _| candidates.contains(&candidate.as_str()));
            }
        }
    } else {
        selected_object.remove("accessibilityMaps");
        selected_object.remove("allocations");
    }
    validate_platform_value(root, &selected, issues)?;
    Ok(())
}

fn verify_resolved_tools(root: &Path, tools: &[Value]) -> Result<(), ReadinessError> {
    let manifest_path = root.join(TOOLCHAIN_MANIFEST_PATH);
    let manifest = crate::toolchain::ToolchainManifest::from_json(
        &fs::read(&manifest_path).map_err(|source| ReadinessError::Io {
            path: manifest_path,
            source,
        })?,
    )
    .map_err(|_| invariant("resolved-tool-manifest"))?;
    crate::toolchain::lock::verify_lock_resolved_tools_classified(&manifest, tools)
        .map_err(|failure| invariant(failure.code()))
}

#[allow(clippy::too_many_arguments)]
fn measurement_input_issues(
    root: &Path,
    lock: &Value,
    active_version: &str,
    registry: &SchemaRegistry,
    environment: &'static str,
    candidate_claimed: bool,
    candidate_issues: &[String],
    entered_candidates: &[&'static str],
) -> Result<Vec<String>, ReadinessError> {
    let mut issues = Vec::new();
    if !candidate_claimed || !candidate_issues.is_empty() {
        issues.push(format!(
            "{environment}-measurement-before-candidate-implementation"
        ));
    }
    if entered_candidates.is_empty() {
        issues.push("entered-candidates".to_owned());
    }

    let source_pins = object_field(lock, "sourcePins")?;
    let integrated_complete = source_pin_complete(object_value(source_pins, "integratedFork")?)?;
    let adapter_complete = source_pin_complete(object_value(source_pins, "oxyflutAdapter")?)?;
    if !entered_candidates.is_empty() && (!integrated_complete || !adapter_complete) {
        issues.push("final-candidate-source-identity".to_owned());
    }

    let two_entered = entered_candidates.len() == 2;
    let policy = object_field(lock, "measurementPolicy")?;
    if two_entered {
        for (field, issue) in COMPARATIVE_INPUTS {
            require_digest_or_issue(policy, field, issue, &mut issues)?;
        }
    }

    let mut gating = string_array_field(lock, "gatingKnownUnknowns")?;
    gating.retain(|issue| {
        (two_entered || issue != SCORING_ANCHORS_AND_TWO_ASSESSORS_KNOWN_UNKNOWN)
            && !ordered_environments().into_iter().any(|(other, _)| {
                other != environment
                    && (issue
                        .starts_with(&format!("{other}-minimum-platform-and-protocol-versions"))
                        || issue.starts_with(&format!(
                            "{other}-hardware-gpu-driver-and-system-package-locks"
                        )))
            })
            && (matches!(environment, "macos" | "windows")
                || issue != "complete-ime-editing-geometry-and-accessibility-maps")
    });
    issues.extend(gating);

    let key = ordered_environments()
        .into_iter()
        .find_map(|(short, key)| (short == environment).then_some(key))
        .ok_or_else(|| invariant("reference-environment"))?;
    let environment_value = object_value(object_field(lock, "referenceEnvironments")?, key)?
        .as_object()
        .ok_or_else(|| invariant("reference-environment"))?;
    for binding_name in ["projection", "inventory"] {
        let binding = object_value(environment_value, binding_name)?;
        if binding
            .get("path")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
        {
            issues.push(format!("{environment}-environment-inventory"));
        }
    }

    validate_platform_contracts_scoped(
        root,
        policy,
        active_version,
        registry,
        &mut issues,
        environment,
        Some(entered_candidates),
    )?;

    sort_and_deduplicate(&mut issues);
    Ok(issues)
}

fn source_pin_complete(pin: &Value) -> Result<bool, ReadinessError> {
    let status = pin
        .get("status")
        .and_then(Value::as_str)
        .ok_or_else(|| invariant("source-pin"))?;
    let commit = pin.get("commit").ok_or_else(|| invariant("source-pin"))?;
    match (status, commit) {
        ("kk", Value::String(commit)) if is_sha40(commit) => Ok(true),
        ("ku-gating", Value::Null) => Ok(false),
        ("kk", Value::Null) | ("ku-gating", Value::String(_)) => fail("source-pin-status-commit"),
        _ => fail("source-pin"),
    }
}

fn validate_external_contract_lock(
    root: &Path,
    lock: &Value,
    policy: &Map<String, Value>,
    registry: &SchemaRegistry,
    issues: &mut Vec<String>,
) -> Result<(), ReadinessError> {
    let path = external_contract_lock_input_path(root, lock, registry)?;
    let Some(value) = policy.get("externalContractLock") else {
        return fail("external-contract-lock");
    };
    if value.is_null() {
        issues.push("external-contract-lock".to_owned());
        return Ok(());
    }
    let digest = value
        .as_str()
        .ok_or_else(|| invariant("external-contract-lock"))?;
    let verified = digests::verify_reference(root, path, digest)?;
    let external_lock = read_json(&verified.resolved_path)?;
    validate_schema(
        registry,
        EXTERNAL_LOCK_SCHEMA,
        &external_lock,
        "external-contract-lock",
    )?;
    let contracts = object_field(&external_lock, "contracts")?;
    for contract in contracts.values() {
        let contract = contract
            .as_object()
            .ok_or_else(|| invariant("external-contract"))?;
        match string_from(contract, "epistemicStatus")? {
            "ku-gating" => issues.push("external-contract-known-unknown".to_owned()),
            "kk-locked" => {
                let path = contract
                    .get("localPath")
                    .and_then(Value::as_str)
                    .filter(|path| !path.is_empty())
                    .ok_or_else(|| invariant("external-contract-snapshot"))?;
                let digest = contract
                    .get("sha256")
                    .and_then(Value::as_str)
                    .ok_or_else(|| invariant("external-contract-snapshot"))?;
                if contract
                    .get("verifier")
                    .and_then(Value::as_str)
                    .is_none_or(str::is_empty)
                {
                    return fail("external-contract-verifier");
                }
                let _ = digests::verify_reference(root, path, digest)?;
            }
            _ => return fail("external-contract-status"),
        }
    }
    Ok(())
}

fn external_contract_lock_input_path(
    root: &Path,
    lock: &Value,
    registry: &SchemaRegistry,
) -> Result<&'static str, ReadinessError> {
    let active = read_json(&root.join(EXTERNAL_CONTRACT_LOCK_PATH))?;
    validate_schema(
        registry,
        EXTERNAL_LOCK_SCHEMA,
        &active,
        "external-contract-lock",
    )?;
    // The external-lock schema records status per contract. A wholly KU active lock has no active
    // immutable snapshot to bind, so readiness uses the staged proposal until reconciliation.
    let referent = external_contract_lock_referent_for_readiness(lock, &active).map_err(
        |error| match error {
            ExternalContractLockReadinessError::Referent(_) => {
                invariant("external-contract-lock-referent")
            }
            ExternalContractLockReadinessError::ProposalWithoutKnownUnknown => {
                invariant("external-lock-proposal-without-ku")
            }
        },
    )?;
    Ok(referent.evidence_path())
}

fn validate_capability_baseline(
    root: &Path,
    policy: &Map<String, Value>,
    active_version: &str,
    registry: &SchemaRegistry,
    issues: &mut Vec<String>,
) -> Result<(), ReadinessError> {
    let reference = policy
        .get("capabilityBaseline")
        .ok_or_else(|| invariant("capability-baseline-reference"))?;
    if reference.is_null() {
        issues.push("capability-baseline".to_owned());
        return Ok(());
    }
    let reference = reference
        .as_object()
        .ok_or_else(|| invariant("capability-baseline-reference"))?;
    if string_from(reference, "schemaVersion")? != BASELINE_SCHEMA_VERSION
        || string_from(reference, "provenance")? != "approved"
    {
        return fail("capability-baseline-reference");
    }
    let verified = digests::verify_object_reference(root, reference)?;
    let bytes = read_bytes(&verified.resolved_path)?;
    let baseline = parse_json(&verified.resolved_path, &bytes)?;
    validate_schema(
        registry,
        CAPABILITY_BASELINE_SCHEMA,
        &baseline,
        "capability-baseline",
    )?;
    if string_field(&baseline, "schemaVersion")? != string_from(reference, "schemaVersion")?
        || string_field(&baseline, "specificationVersion")? != active_version
    {
        return fail("capability-baseline-version");
    }
    let provenance = object_field(&baseline, "provenance")?;
    if string_from(provenance, "kind")? != "approved" {
        return fail("capability-baseline-provenance");
    }
    let declared_approval = object_value(reference, "approvalEvidence")?;
    let actual_approval = object_value(provenance, "approvalEvidence")?;
    if !same_reference(declared_approval, actual_approval)? {
        return fail("capability-baseline-approval-reference");
    }
    let _ = digests::verify_value_reference(root, declared_approval)?;
    let active = SpecificationVersion::parse(active_version)
        .map_err(|_| invariant("capability-baseline-version"))?;
    let flows = load_flow_bindings(root).map_err(TraceabilityError::from)?;
    validate_baseline_structure(root, &bytes, active, &flows)?;
    Ok(())
}

fn validate_platform_value(
    root: &Path,
    value: &Value,
    issues: &mut Vec<String>,
) -> Result<(), ReadinessError> {
    match value {
        Value::Array(values) => {
            for value in values {
                validate_platform_value(root, value, issues)?;
            }
        }
        Value::Object(values) => {
            if let Some(status) = values.get("status") {
                match status.as_str() {
                    Some("ku-gating") => issues.push("platform-known-unknown".to_owned()),
                    Some("kk") if is_platform_environment_container(values) => {}
                    Some("kk") => validate_kk_platform_claim(root, values)?,
                    Some("absent-kk") => {}
                    Some(_) | None => return fail("platform-claim-status"),
                }
            }
            if values
                .get("openQuestions")
                .and_then(Value::as_array)
                .is_some_and(|questions| !questions.is_empty())
            {
                issues.push("platform-open-questions".to_owned());
            }
            for value in values.values() {
                validate_platform_value(root, value, issues)?;
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
    Ok(())
}

fn is_platform_environment_container(value: &Map<String, Value>) -> bool {
    [
        "reference",
        "minimumVersion",
        "protocols",
        "ime",
        "timing",
        "recoveryBaseline",
        "openQuestions",
    ]
    .iter()
    .all(|field| value.contains_key(*field))
}

fn validate_kk_platform_claim(
    root: &Path,
    claim: &Map<String, Value>,
) -> Result<(), ReadinessError> {
    if let Some(evidence) = claim.get("evidence") {
        let evidence = evidence
            .as_array()
            .ok_or_else(|| invariant("platform-claim-evidence"))?;
        if evidence.is_empty() {
            return fail("platform-claim-evidence");
        }
        for reference in evidence {
            let _ = digests::verify_value_reference(root, reference)?;
        }
        return Ok(());
    }
    if claim.contains_key("path") || claim.contains_key("sha256") {
        let _ = digests::verify_object_reference(root, claim)?;
        return Ok(());
    }
    fail("platform-claim-evidence")
}

fn validate_schema(
    registry: &SchemaRegistry,
    identity: &str,
    value: &Value,
    family: &'static str,
) -> Result<(), ReadinessError> {
    registry
        .validate(identity, value)
        .map_err(|source| ReadinessError::Schema { family, source })
}

fn staged_policy_path(field: &str) -> Result<&'static str, ReadinessError> {
    StagedInputRegistry::measurement_policy_path(field)
        .ok_or_else(|| invariant("staged-policy-path"))
}

fn require_bound_digest_or_issue(
    root: &Path,
    value: &Map<String, Value>,
    field: &str,
    path: &str,
    issue: &str,
    issues: &mut Vec<String>,
) -> Result<(), ReadinessError> {
    let Some(value) = value.get(field) else {
        return fail("required-digest");
    };
    if value.is_null() {
        issues.push(issue.to_owned());
        return Ok(());
    }
    let digest = value.as_str().ok_or_else(|| invariant("required-digest"))?;
    let _ = digests::verify_reference(root, path, digest)?;
    Ok(())
}

fn require_digest_or_issue(
    value: &Map<String, Value>,
    field: &str,
    issue: &str,
    issues: &mut Vec<String>,
) -> Result<(), ReadinessError> {
    let Some(value) = value.get(field) else {
        return fail("required-digest");
    };
    if value.is_null() {
        issues.push(issue.to_owned());
        return Ok(());
    }
    let digest = value.as_str().ok_or_else(|| invariant("required-digest"))?;
    let _: Sha256Digest = digest.parse().map_err(|_| invariant("required-digest"))?;
    Ok(())
}

fn require_nonempty_string_or_issue(
    value: &Map<String, Value>,
    field: &str,
    issue: &str,
    issues: &mut Vec<String>,
) -> Result<(), ReadinessError> {
    if nonempty_string(value, field)?.is_none() {
        issues.push(issue.to_owned());
    }
    Ok(())
}

fn nonempty_string<'value>(
    value: &'value Map<String, Value>,
    field: &str,
) -> Result<Option<&'value str>, ReadinessError> {
    let Some(value) = value.get(field) else {
        return fail("required-string");
    };
    if value.is_null() {
        return Ok(None);
    }
    value
        .as_str()
        .filter(|value| !value.is_empty())
        .map(Some)
        .ok_or_else(|| invariant("required-string"))
}

fn require_positive_integer_or_issue(
    value: &Map<String, Value>,
    field: &str,
    issue: &str,
    issues: &mut Vec<String>,
) -> Result<(), ReadinessError> {
    let Some(value) = value.get(field) else {
        return fail("required-integer");
    };
    if value.is_null() {
        issues.push(issue.to_owned());
        return Ok(());
    }
    if value.as_u64().is_none_or(|integer| integer == 0) {
        return fail("required-integer");
    }
    Ok(())
}

fn gate_status(claimed: bool, not_claimed: &str, mut issues: Vec<String>) -> GateStatus {
    if claimed {
        GateStatus::Ready
    } else {
        issues.push(not_claimed.to_owned());
        sort_and_deduplicate(&mut issues);
        GateStatus::Open(issues)
    }
}

fn append_unique_issues(target: &mut Vec<String>, issues: Vec<String>) {
    for issue in issues {
        if !target.contains(&issue) {
            target.push(issue);
        }
    }
}

fn sort_and_deduplicate(values: &mut Vec<String>) {
    values.sort_unstable();
    values.dedup();
}

fn same_reference(first: &Value, second: &Value) -> Result<bool, ReadinessError> {
    Ok(
        string_field(first, "path")? == string_field(second, "path")?
            && string_field(first, "sha256")? == string_field(second, "sha256")?,
    )
}

fn is_sha40(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

fn read_json(path: &Path) -> Result<Value, ReadinessError> {
    parse_json(path, &read_bytes(path)?)
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, ReadinessError> {
    fs::read(path).map_err(|source| ReadinessError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn parse_json(path: &Path, bytes: &[u8]) -> Result<Value, ReadinessError> {
    serde_json::from_slice(bytes).map_err(|source| ReadinessError::Json {
        path: path.to_path_buf(),
        source,
    })
}

fn object_field<'a>(
    value: &'a Value,
    field: &str,
) -> Result<&'a Map<String, Value>, ReadinessError> {
    value
        .get(field)
        .and_then(Value::as_object)
        .ok_or_else(|| invariant("required-object"))
}

fn object_value<'a>(
    value: &'a Map<String, Value>,
    field: &str,
) -> Result<&'a Value, ReadinessError> {
    value.get(field).ok_or_else(|| invariant("required-object"))
}

fn array_field<'a>(value: &'a Value, field: &str) -> Result<&'a Vec<Value>, ReadinessError> {
    value
        .get(field)
        .and_then(Value::as_array)
        .ok_or_else(|| invariant("required-array"))
}

fn string_array_field(value: &Value, field: &str) -> Result<Vec<String>, ReadinessError> {
    array_field(value, field)?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| invariant("required-string-array"))
        })
        .collect()
}

fn string_field<'a>(value: &'a Value, field: &str) -> Result<&'a str, ReadinessError> {
    value
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| invariant("required-string"))
}

fn string_from<'a>(value: &'a Map<String, Value>, field: &str) -> Result<&'a str, ReadinessError> {
    value
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| invariant("required-string"))
}

fn require_equal(actual: &str, expected: &str, code: &'static str) -> Result<(), ReadinessError> {
    if actual == expected {
        Ok(())
    } else {
        fail(code)
    }
}

fn fail<T>(code: &'static str) -> Result<T, ReadinessError> {
    Err(invariant(code))
}

const fn invariant(code: &'static str) -> ReadinessError {
    ReadinessError::Invariant { code }
}

#[cfg(test)]
#[path = "readiness_tests.rs"]
mod tests;
