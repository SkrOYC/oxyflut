//! Typed, content-free environment-sequenced readiness reporting.
//!
//! The v7 qualification lock scopes candidate-implementation readiness to one Tier 1
//! environment. This module evaluates each environment independently, applies the declared
//! environment order fail-closed, and lets the command layer aggregate the per-environment
//! reports without allowing a later open environment to block Wayland.

use serde_json::{Map, Value};
use thiserror::Error;

use crate::hash::Sha256Digest;
use crate::identifiers::RepositoryPath;

/// The exact Tier 1 environment sequence declared by lock schema v7.
pub const QUALIFICATION_ENVIRONMENT_ORDER: [&str; 4] = ["wayland", "x11", "macos", "windows"];
/// The exact candidate sequence declared by lock schema v7.
pub const QUALIFICATION_CANDIDATE_ORDER: [&str; 2] = ["integrated", "focused"];

const LAYOUT_VISIT_CAP_OWNER: &str = "OXY-Q001 (Wayland reference host thinkpadp14s)";

const ENVIRONMENT_FIELDS: &[&str] = &[
    "minimumVersion",
    "hardwareId",
    "gpuId",
    "driverVersion",
    "systemPackageLockDigest",
];
const WORKLOAD_FIELDS: &[&str] = &[
    "referenceApplication",
    "scenes",
    "interactionScripts",
    "fonts",
    "assets",
    "windowMatrix",
    "cacheStates",
    "releaseFlags",
];
/// The active Stage 3 external-contract lock path.
pub const EXTERNAL_CONTRACT_LOCK_PATH: &str = "qualification/contracts/external-contract-lock.json";
/// The staged external-contract lock proposal path.
pub const EXTERNAL_CONTRACT_LOCK_PROPOSAL_PATH: &str =
    "qualification/schemas/external/proposed-external-contract-lock.json";
/// The known unknown that independently gates use of the staged external-contract proposal.
pub const EXTERNAL_CONTRACT_LOCK_KNOWN_UNKNOWN: &str =
    "external-distribution-schema-snapshots-and-verifiers";
/// The scoring-input known unknown that applies only after both candidates have entered measurement.
pub const SCORING_ANCHORS_AND_TWO_ASSESSORS_KNOWN_UNKNOWN: &str =
    "scoring-anchors-and-two-assessors";
/// The five layout artifact digest fields repeated in the frozen null-substrate snapshot identity.
pub const LAYOUT_ARTIFACT_DIGEST_FIELDS: [&str; 5] = [
    "layoutVisitCorpus",
    "layoutQualificationRecordSchema",
    "layoutPrequalificationRunSchema",
    "layoutPrequalificationSuiteSchema",
    "layoutVisitCountingRules",
];

/// Returns whether the measurement policy contains a complete shared Wayland null-substrate snapshot.
///
/// The snapshot binds the layout and runner revisions, host-system closure, hardware/GPU/driver
/// identity, layout release flags, and the five layout artifact digests. Repeated artifact digests
/// must equal the digest declared by the containing measurement policy.
#[must_use]
pub fn layout_prequalification_identities_complete(policy: &Map<String, Value>) -> bool {
    let Some(identities) = policy
        .get("layoutPrequalificationIdentities")
        .and_then(Value::as_object)
    else {
        return false;
    };
    if identities.len() != 1 {
        return false;
    }
    let Some(snapshot) = identities
        .get("waylandNullSubstrateSnapshot")
        .and_then(Value::as_object)
    else {
        return false;
    };
    if snapshot.len() != 8 {
        return false;
    }
    for field in ["layoutRevision", "runnerRevision"] {
        if snapshot
            .get(field)
            .and_then(Value::as_str)
            .is_none_or(|value| !is_sha_hex(value, 40))
        {
            return false;
        }
    }
    for field in ["hostSystemClosureSha256", "layoutReleaseFlagsSha256"] {
        if snapshot
            .get(field)
            .and_then(Value::as_str)
            .is_none_or(|value| !is_sha_hex(value, 64))
        {
            return false;
        }
    }
    for field in ["hardwareId", "gpuId", "driverVersion"] {
        if snapshot
            .get(field)
            .and_then(Value::as_str)
            .is_none_or(|value| value.is_empty())
        {
            return false;
        }
    }
    let Some(artifact_digests) = snapshot
        .get("layoutArtifactDigests")
        .and_then(Value::as_object)
    else {
        return false;
    };
    if artifact_digests.len() != LAYOUT_ARTIFACT_DIGEST_FIELDS.len() {
        return false;
    }
    LAYOUT_ARTIFACT_DIGEST_FIELDS.iter().all(|field| {
        artifact_digests.get(*field).and_then(Value::as_str)
            == policy.get(*field).and_then(Value::as_str)
            && artifact_digests
                .get(*field)
                .and_then(Value::as_str)
                .is_some_and(|value| is_sha_hex(value, 64))
    })
}

fn is_sha_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

/// Returns the single canonical arch-qualified lock key for a short Tier 1 environment id.
#[must_use]
pub fn qualification_lock_environment_key(environment: &str) -> Option<&'static str> {
    match environment {
        "wayland" => Some("wayland-linux-x86_64"),
        "x11" => Some("x11-linux-x86_64"),
        "macos" => Some("macos-arm64"),
        "windows" => Some("windows-x86_64"),
        _ => None,
    }
}

/// Returns the single canonical short Tier 1 environment id for an arch-qualified lock key.
#[must_use]
pub fn tier1_environment_id(lock_key: &str) -> Option<&'static str> {
    match lock_key {
        "wayland-linux-x86_64" => Some("wayland"),
        "x11-linux-x86_64" => Some("x11"),
        "macos-arm64" => Some("macos"),
        "windows-x86_64" => Some("windows"),
        _ => None,
    }
}

const POLICY_FIELDS: &[PolicyField] = &[
    PolicyField {
        name: "rawMeasurementSchema",
        evidence_path: Some("qualification/data-models/raw-measurement.schema.json"),
        upstream_owner: "Stage 3",
        candidate_required: true,
    },
    PolicyField {
        name: "sampleValidityRules",
        evidence_path: Some("qualification/schemas/sample-validity.schema.json"),
        upstream_owner: "Stage 3",
        candidate_required: true,
    },
    PolicyField {
        name: "capabilityBaseline",
        evidence_path: None,
        upstream_owner: "Stage 3",
        candidate_required: true,
    },
    PolicyField {
        name: "platformContracts",
        evidence_path: Some("qualification/contracts/platform-contracts.json"),
        upstream_owner: "Stage 3",
        candidate_required: true,
    },
    PolicyField {
        name: "scoringAnchors",
        evidence_path: Some("qualification/staged/scoring-anchors.json"),
        upstream_owner: "next Stage 4 epic",
        candidate_required: false,
    },
    PolicyField {
        name: "assessors",
        evidence_path: Some("qualification/staged/assessors.json"),
        upstream_owner: "next Stage 4 epic",
        candidate_required: false,
    },
    PolicyField {
        name: "fuzzCorpora",
        evidence_path: Some("qualification/staged/fuzz-corpora.json"),
        upstream_owner: "Stage 3",
        candidate_required: true,
    },
    PolicyField {
        name: "securityPatchRehearsal",
        evidence_path: Some("qualification/staged/security-patch-rehearsal.json"),
        upstream_owner: "Stage 3",
        candidate_required: true,
    },
    PolicyField {
        name: "externalContractLock",
        evidence_path: None,
        upstream_owner: "Stage 3",
        candidate_required: true,
    },
    PolicyField {
        name: "layoutVisitCap",
        evidence_path: None,
        upstream_owner: LAYOUT_VISIT_CAP_OWNER,
        candidate_required: true,
    },
    PolicyField {
        name: "layoutVisitCorpus",
        evidence_path: Some("qualification/staged/layout-visit-corpus.json"),
        upstream_owner: "Stage 3",
        candidate_required: true,
    },
    PolicyField {
        name: "layoutQualificationRecordSchema",
        evidence_path: Some("qualification/data-models/layout-qualification-record.schema.json"),
        upstream_owner: "Stage 3",
        candidate_required: true,
    },
    PolicyField {
        name: "layoutPrequalificationRunSchema",
        evidence_path: Some("qualification/data-models/layout-prequalification-run.schema.json"),
        upstream_owner: "Stage 3",
        candidate_required: true,
    },
    PolicyField {
        name: "layoutPrequalificationSuiteSchema",
        evidence_path: Some("qualification/data-models/layout-prequalification-suite.schema.json"),
        upstream_owner: "Stage 3",
        candidate_required: true,
    },
    PolicyField {
        name: "layoutVisitCountingRules",
        evidence_path: Some("qualification/staged/layout-visit-counting-rules.json"),
        upstream_owner: "Stage 3",
        candidate_required: true,
    },
    PolicyField {
        name: "layoutPrequalificationIdentities",
        evidence_path: None,
        upstream_owner: "Stage 3",
        candidate_required: true,
    },
];

/// Looks up conventional repository paths for measurement-policy fields.
pub struct StagedInputRegistry;

impl StagedInputRegistry {
    /// Returns the repository-relative input path when one field has a conventional referent.
    #[must_use]
    pub fn measurement_policy_path(field: &str) -> Option<&'static str> {
        POLICY_FIELDS
            .iter()
            .find(|policy_field| policy_field.name == field)
            .and_then(|policy_field| policy_field.evidence_path)
    }

    /// Iterates every measurement-policy binding that names an immutable evidence path.
    pub fn measurement_policy_evidence_bindings()
    -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
        POLICY_FIELDS.iter().filter_map(|field| {
            field
                .evidence_path
                .map(|path| (field.name, path, field.upstream_owner))
        })
    }

    /// Iterates the candidate-implementation staged bindings that `lock status` verifies.
    ///
    /// Scoring anchors and assessors are deliberately excluded: ADR-0011 moves them to the
    /// two-entrant measurement gate and never makes them candidate-implementation inputs.
    pub fn candidate_status_input_bindings()
    -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
        POLICY_FIELDS.iter().filter_map(|field| {
            (field.candidate_required
                && !matches!(field.name, "rawMeasurementSchema" | "platformContracts"))
            .then_some(field)
            .and_then(|field| {
                field
                    .evidence_path
                    .map(|path| (field.name, path, field.upstream_owner))
            })
        })
    }
}

const SHARED_KNOWN_UNKNOWN_BINDINGS: &[KnownUnknownBinding] = &[
    KnownUnknownBinding {
        known_unknown: "reference-application-scenes-scripts-fonts-assets-windows-cache-and-flags",
        required_field: "workload",
        evidence_path: None,
        upstream_owner: "next Stage 4 epic",
    },
    KnownUnknownBinding {
        known_unknown: "raw-measurement-and-sample-validity-contracts",
        required_field: "measurementPolicy.sampleValidityRules",
        evidence_path: Some("qualification/schemas/sample-validity.schema.json"),
        upstream_owner: "Stage 3",
    },
    KnownUnknownBinding {
        known_unknown: "capability-and-platform-baselines",
        required_field: "measurementPolicy.capabilityBaseline",
        evidence_path: Some("qualification/contracts/platform-contracts.json"),
        upstream_owner: "Stage 3",
    },
    KnownUnknownBinding {
        known_unknown: "independent-presentation-opportunity-sources",
        required_field: "measurementPolicy.platformContracts",
        evidence_path: Some("qualification/contracts/platform-contracts.json"),
        upstream_owner: "Wayland x86-64 reference host",
    },
    KnownUnknownBinding {
        known_unknown: "complete-ime-editing-geometry-and-accessibility-maps",
        required_field: "measurementPolicy.platformContracts",
        evidence_path: Some("qualification/contracts/platform-contracts.json"),
        upstream_owner: "macOS arm64 and Windows x86-64 reference hosts",
    },
    KnownUnknownBinding {
        known_unknown: "scoring-anchors-and-two-assessors",
        required_field: "measurementPolicy.scoringAnchors",
        evidence_path: Some("qualification/staged/scoring-anchors.json"),
        upstream_owner: "Assessor 2",
    },
    KnownUnknownBinding {
        known_unknown: "fuzz-corpora",
        required_field: "measurementPolicy.fuzzCorpora",
        evidence_path: Some("qualification/staged/fuzz-corpora.json"),
        upstream_owner: "Stage 3",
    },
    KnownUnknownBinding {
        known_unknown: "security-patch-rehearsal",
        required_field: "measurementPolicy.securityPatchRehearsal",
        evidence_path: Some("qualification/staged/security-patch-rehearsal.json"),
        upstream_owner: "Stage 3",
    },
    KnownUnknownBinding {
        known_unknown: "layout-visit-cap",
        required_field: "measurementPolicy.layoutVisitCap",
        evidence_path: None,
        upstream_owner: LAYOUT_VISIT_CAP_OWNER,
    },
    KnownUnknownBinding {
        known_unknown: "layout-prequalification-identities",
        required_field: "measurementPolicy.layoutPrequalificationIdentities",
        evidence_path: None,
        upstream_owner: "Stage 3",
    },
    KnownUnknownBinding {
        known_unknown: EXTERNAL_CONTRACT_LOCK_KNOWN_UNKNOWN,
        required_field: "measurementPolicy.externalContractLock",
        evidence_path: None,
        upstream_owner: "Stage 3",
    },
    KnownUnknownBinding {
        known_unknown: "resolved-tool-digests",
        required_field: "resolvedTools",
        evidence_path: Some("qualification/tools/native-contract-toolchain.json"),
        upstream_owner: "Stage 3",
    },
];

fn known_unknown_binding(known_unknown: &str) -> Option<KnownUnknownBinding> {
    for environment in QUALIFICATION_ENVIRONMENT_ORDER {
        for (kind, required_field) in [
            (
                "minimum-platform-and-protocol-versions",
                "referenceEnvironments",
            ),
            (
                "hardware-gpu-driver-and-system-package-locks",
                "referenceEnvironments",
            ),
        ] {
            if known_unknown == format!("{environment}-{kind}") {
                return Some(KnownUnknownBinding {
                    known_unknown: match kind {
                        "minimum-platform-and-protocol-versions" => match environment {
                            "wayland" => "wayland-minimum-platform-and-protocol-versions",
                            "x11" => "x11-minimum-platform-and-protocol-versions",
                            "macos" => "macos-minimum-platform-and-protocol-versions",
                            _ => "windows-minimum-platform-and-protocol-versions",
                        },
                        _ => match environment {
                            "wayland" => "wayland-hardware-gpu-driver-and-system-package-locks",
                            "x11" => "x11-hardware-gpu-driver-and-system-package-locks",
                            "macos" => "macos-hardware-gpu-driver-and-system-package-locks",
                            _ => "windows-hardware-gpu-driver-and-system-package-locks",
                        },
                    },
                    required_field,
                    evidence_path: None,
                    upstream_owner: "macOS arm64 and Windows x86-64 reference hosts",
                });
            }
        }
    }
    SHARED_KNOWN_UNKNOWN_BINDINGS
        .iter()
        .find(|binding| binding.known_unknown == known_unknown)
        .copied()
}

fn known_unknown_environment(known_unknown: &str) -> Option<Option<&'static str>> {
    for environment in QUALIFICATION_ENVIRONMENT_ORDER {
        for kind in [
            "minimum-platform-and-protocol-versions",
            "hardware-gpu-driver-and-system-package-locks",
        ] {
            if known_unknown == format!("{environment}-{kind}") {
                return Some(Some(environment));
            }
        }
    }
    known_unknown_binding(known_unknown).map(|_| None)
}

/// Selects the immutable external-contract lock that readiness validates.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ExternalContractLockReferent {
    /// Every active contract remains a gating known unknown, so use the staged proposal.
    Proposal,
    /// At least one active contract is locked, so use the active lock.
    Active,
}

impl ExternalContractLockReferent {
    /// Returns the selected repository-relative lock path.
    #[must_use]
    pub const fn evidence_path(self) -> &'static str {
        match self {
            Self::Proposal => EXTERNAL_CONTRACT_LOCK_PROPOSAL_PATH,
            Self::Active => EXTERNAL_CONTRACT_LOCK_PATH,
        }
    }

    /// Returns the stable content-free selector name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Proposal => "proposal",
            Self::Active => "active",
        }
    }
}

/// Reports why an active external-contract lock cannot select a referent.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum ExternalContractLockReferentError {
    /// The active lock did not contain a contracts object.
    #[error("external-contract lock contracts map is invalid")]
    InvalidContracts,
    /// The active lock did not name any contracts.
    #[error("external-contract lock contracts map is empty")]
    EmptyContracts,
}

/// Reports why readiness could not select an external-contract lock referent.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum ExternalContractLockReadinessError {
    /// The active external-contract lock could not select a referent.
    #[error("external-contract lock referent is invalid")]
    Referent(#[from] ExternalContractLockReferentError),
    /// The staged proposal was selected without its independent gating known unknown.
    #[error("external-contract proposal lacks its gating known unknown")]
    ProposalWithoutKnownUnknown,
}

/// Selects the external-contract lock referent from the active per-contract statuses.
pub fn external_contract_lock_referent(
    active_external_lock: &Value,
) -> Result<ExternalContractLockReferent, ExternalContractLockReferentError> {
    let contracts = active_external_lock
        .get("contracts")
        .and_then(Value::as_object)
        .ok_or(ExternalContractLockReferentError::InvalidContracts)?;
    if contracts.is_empty() {
        return Err(ExternalContractLockReferentError::EmptyContracts);
    }
    let all_unresolved = contracts.values().all(|contract| {
        contract.get("epistemicStatus").and_then(Value::as_str) == Some("ku-gating")
    });
    Ok(if all_unresolved {
        ExternalContractLockReferent::Proposal
    } else {
        ExternalContractLockReferent::Active
    })
}

/// Selects the external-contract referent and validates its staged-proposal gate.
pub fn external_contract_lock_referent_for_readiness(
    qualification_lock: &Value,
    active_external_lock: &Value,
) -> Result<ExternalContractLockReferent, ExternalContractLockReadinessError> {
    let referent = external_contract_lock_referent(active_external_lock)?;
    let has_known_unknown = qualification_lock
        .get("preImplementationKnownUnknowns")
        .and_then(Value::as_array)
        .is_some_and(|known_unknowns| {
            known_unknowns.iter().any(|known_unknown| {
                known_unknown.as_str() == Some(EXTERNAL_CONTRACT_LOCK_KNOWN_UNKNOWN)
            })
        });
    if referent == ExternalContractLockReferent::Proposal && !has_known_unknown {
        return Err(ExternalContractLockReadinessError::ProposalWithoutKnownUnknown);
    }
    Ok(referent)
}

/// The readiness gate represented by a [`ReadinessReport`].
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ReadinessGate {
    /// The gate that permits candidate implementation against frozen inputs.
    CandidateImplementation,
}

impl ReadinessGate {
    /// Returns the stable command-line identifier for this gate.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CandidateImplementation => "candidate-implementation",
        }
    }
}

/// The state of one readiness gate after all blocking inputs are classified.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ReadinessStatus {
    /// Every required input is resolved and the lock already claims the gate.
    Ready,
    /// The lock is valid but one or more required inputs remain unresolved.
    Open,
}

impl ReadinessStatus {
    /// Returns the stable content-free status identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Open => "open",
        }
    }
}

/// The reason that a required readiness field blocks its gate.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum BlockingKind {
    /// A required field has no value.
    Missing,
    /// A required field explicitly contains JSON `null`.
    Null,
    /// A named known unknown remains in the lock.
    Ku,
    /// A referenced immutable input has a different digest.
    DigestMismatch,
    /// The staged native toolchain host cannot verify the resolved tool entries.
    ResolvedToolUnverifiableHost,
    /// A field has a syntactically present but unresolved value.
    Unresolved,
}

impl BlockingKind {
    /// Returns the stable content-free blocking-kind identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Null => "null",
            Self::Ku => "ku",
            Self::DigestMismatch => "digest-mismatch",
            Self::ResolvedToolUnverifiableHost => "resolved-tool-unverifiable-host",
            Self::Unresolved => "unresolved",
        }
    }
}

/// One content-free input that blocks a readiness gate.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ReadinessBlocking {
    /// The exact dot-separated qualification-lock field path.
    pub field_path: String,
    /// The classified reason that this field blocks the gate.
    pub kind: BlockingKind,
    /// The immutable evidence path when the lock schema declares one.
    pub evidence_path: Option<String>,
    /// The selector used when `evidence_path` identifies an external-contract lock.
    pub referent: Option<ExternalContractLockReferent>,
    /// The ticket or upstream decision that owns resolution of this field.
    pub upstream_owner: Option<String>,
}

/// A deterministic content-free report for one gate, either for one environment or aggregated.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReadinessReport {
    /// The gate whose state is reported.
    pub gate: ReadinessGate,
    /// The short environment id for a per-environment report, or `None` for an aggregate.
    pub environment: Option<String>,
    /// The resolved readiness state.
    pub status: ReadinessStatus,
    /// Every blocking field in deterministic order.
    pub blocking: Vec<ReadinessBlocking>,
}

/// Reports why a lock cannot be classified into a complete readiness report.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum ReadinessError {
    /// The caller supplied a lock that is not structurally safe to classify.
    #[error("qualification lock is invalid for readiness reporting: {code}")]
    InvalidLock {
        /// The stable content-free structural failure code.
        code: &'static str,
    },
    /// A named KU cannot be attributed to a required field or upstream owner.
    #[error("qualification lock contains an unowned pre-implementation KU")]
    UnmappedKnownUnknown,
    /// The active external-contract lock could not select an immutable referent.
    #[error("qualification lock external-contract referent is invalid")]
    ExternalContractReferent(#[from] ExternalContractLockReferentError),
}

/// Classifies candidate-implementation readiness for one short Tier 1 environment id.
///
/// This report checks the declared capture references. Callers with workspace access must also
/// verify the referenced files and their contents before admitting candidate implementation.
pub fn candidate_implementation_report_for_environment(
    lock: &Value,
    active_external_lock: &Value,
    environment: &str,
) -> Result<ReadinessReport, ReadinessError> {
    let lock_key =
        qualification_lock_environment_key(environment).ok_or(ReadinessError::InvalidLock {
            code: "environment",
        })?;
    validate_external_referent(lock, active_external_lock)?;
    validate_sequence(lock)?;
    validate_sequence_prefixes(lock, "candidateImplementationReady")?;
    let lock = lock.as_object().ok_or(ReadinessError::InvalidLock {
        code: "lock-object",
    })?;
    let mut blocking = Vec::new();

    let environments =
        object_member(lock, "referenceEnvironments").ok_or(ReadinessError::InvalidLock {
            code: "reference-environments",
        })?;
    let environment_value =
        object_member(environments, lock_key).ok_or(ReadinessError::InvalidLock {
            code: "reference-environment",
        })?;
    match environment_value.get("candidateImplementationReady") {
        Some(Value::Bool(true)) => {
            for field in ["projection", "inventory"] {
                let bound = object_member(environment_value, field).is_some_and(|binding| {
                    binding
                        .get("path")
                        .and_then(Value::as_str)
                        .is_some_and(|path| RepositoryPath::parse(path).is_ok())
                        && binding
                            .get("sha256")
                            .and_then(Value::as_str)
                            .is_some_and(|digest| digest.parse::<Sha256Digest>().is_ok())
                });
                if !bound {
                    return Err(ReadinessError::InvalidLock {
                        code: "candidate-environment-capture-binding",
                    });
                }
            }
        }
        Some(Value::Bool(false)) => push_block(
            &mut blocking,
            &format!("referenceEnvironments.{lock_key}.candidateImplementationReady"),
            BlockingKind::Unresolved,
            None,
            Some("Stage 3"),
        ),
        Some(_) | None => {
            return Err(ReadinessError::InvalidLock {
                code: "candidate-implementation-ready",
            });
        }
    }

    collect_known_unknowns(lock, active_external_lock, environment, &mut blocking)?;
    collect_candidate_artifacts(lock, &mut blocking);
    collect_reference_environment(lock, lock_key, &mut blocking);
    collect_workload(lock, &mut blocking);
    collect_measurement_policy(lock, active_external_lock, &mut blocking)?;
    collect_resolved_tools(lock, &mut blocking);

    finish_report(environment, blocking)
}

/// Aggregates every per-environment candidate-implementation report in declared sequence order.
///
/// Shared blocking inputs deduplicate. Environment-scoped inputs retain their arch-qualified lock
/// paths, so evaluating this aggregate never conflates Wayland with a later environment.
pub fn candidate_implementation_report(
    lock: &Value,
    active_external_lock: &Value,
) -> Result<ReadinessReport, ReadinessError> {
    let mut blocking = Vec::new();
    for environment in QUALIFICATION_ENVIRONMENT_ORDER {
        let report = candidate_implementation_report_for_environment(
            lock,
            active_external_lock,
            environment,
        )?;
        blocking.extend(report.blocking);
    }
    blocking.sort_unstable();
    blocking.dedup();
    let status = if blocking.is_empty() {
        ReadinessStatus::Ready
    } else {
        ReadinessStatus::Open
    };
    Ok(ReadinessReport {
        gate: ReadinessGate::CandidateImplementation,
        environment: None,
        status,
        blocking,
    })
}

fn finish_report(
    environment: &str,
    mut blocking: Vec<ReadinessBlocking>,
) -> Result<ReadinessReport, ReadinessError> {
    blocking.sort_unstable();
    blocking.dedup();
    let status = if blocking.is_empty() {
        ReadinessStatus::Ready
    } else {
        ReadinessStatus::Open
    };
    Ok(ReadinessReport {
        gate: ReadinessGate::CandidateImplementation,
        environment: Some(environment.to_owned()),
        status,
        blocking,
    })
}

fn validate_external_referent(
    lock: &Value,
    active_external_lock: &Value,
) -> Result<(), ReadinessError> {
    match external_contract_lock_referent_for_readiness(lock, active_external_lock) {
        Ok(_) => Ok(()),
        Err(ExternalContractLockReadinessError::Referent(error)) => {
            Err(ReadinessError::ExternalContractReferent(error))
        }
        Err(ExternalContractLockReadinessError::ProposalWithoutKnownUnknown) => {
            Err(ReadinessError::InvalidLock {
                code: "external-lock-proposal-without-ku",
            })
        }
    }
}

fn validate_sequence(lock: &Value) -> Result<(), ReadinessError> {
    let sequence = lock
        .get("qualificationSequence")
        .ok_or(ReadinessError::InvalidLock {
            code: "qualification-sequence",
        })?;
    let candidates = sequence
        .get("candidateOrder")
        .and_then(Value::as_array)
        .and_then(|values| values.iter().map(Value::as_str).collect::<Option<Vec<_>>>())
        .ok_or(ReadinessError::InvalidLock {
            code: "candidate-order",
        })?;
    let environments = sequence
        .get("environmentOrder")
        .and_then(Value::as_array)
        .and_then(|values| values.iter().map(Value::as_str).collect::<Option<Vec<_>>>())
        .ok_or(ReadinessError::InvalidLock {
            code: "environment-order",
        })?;
    if candidates != QUALIFICATION_CANDIDATE_ORDER {
        return Err(ReadinessError::InvalidLock {
            code: "candidate-order",
        });
    }
    if environments != QUALIFICATION_ENVIRONMENT_ORDER {
        return Err(ReadinessError::InvalidLock {
            code: "environment-order",
        });
    }
    let entered = sequence
        .get("enteredCandidates")
        .and_then(Value::as_array)
        .and_then(|values| values.iter().map(Value::as_str).collect::<Option<Vec<_>>>())
        .ok_or(ReadinessError::InvalidLock {
            code: "entered-candidates",
        })?;
    if entered.len() > QUALIFICATION_CANDIDATE_ORDER.len()
        || entered != QUALIFICATION_CANDIDATE_ORDER[..entered.len()]
    {
        return Err(ReadinessError::InvalidLock {
            code: "entered-candidates-prefix",
        });
    }
    Ok(())
}

fn validate_sequence_prefixes(lock: &Value, gate_field: &str) -> Result<(), ReadinessError> {
    let mut earlier_open = false;
    for environment in QUALIFICATION_ENVIRONMENT_ORDER {
        let key =
            qualification_lock_environment_key(environment).ok_or(ReadinessError::InvalidLock {
                code: "environment",
            })?;
        let claimed = lock
            .pointer(&format!("/referenceEnvironments/{key}/{gate_field}"))
            .and_then(Value::as_bool)
            .ok_or(ReadinessError::InvalidLock {
                code: "readiness-flag",
            })?;
        if claimed && earlier_open {
            return Err(ReadinessError::InvalidLock {
                code: "environment-sequence-prefix",
            });
        }
        earlier_open |= !claimed;
    }
    Ok(())
}

fn collect_known_unknowns(
    lock: &Map<String, Value>,
    active_external_lock: &Value,
    environment: &str,
    blocking: &mut Vec<ReadinessBlocking>,
) -> Result<(), ReadinessError> {
    let known_unknowns = lock
        .get("preImplementationKnownUnknowns")
        .and_then(Value::as_array)
        .ok_or(ReadinessError::InvalidLock {
            code: "pre-implementation-known-unknowns",
        })?;
    for known_unknown in known_unknowns {
        let known_unknown = known_unknown.as_str().ok_or(ReadinessError::InvalidLock {
            code: "pre-implementation-known-unknown",
        })?;
        if known_unknown == SCORING_ANCHORS_AND_TWO_ASSESSORS_KNOWN_UNKNOWN
            || (known_unknown == "complete-ime-editing-geometry-and-accessibility-maps"
                && !matches!(environment, "macos" | "windows"))
        {
            continue;
        }
        let binding =
            known_unknown_binding(known_unknown).ok_or(ReadinessError::UnmappedKnownUnknown)?;
        if !required_field_is_present(lock, binding.required_field) {
            return Err(ReadinessError::InvalidLock {
                code: "ku-required-field",
            });
        }
        let applicability =
            known_unknown_environment(known_unknown).ok_or(ReadinessError::UnmappedKnownUnknown)?;
        if applicability.is_some_and(|owner| owner != environment) {
            continue;
        }
        let field_path = format!("preImplementationKnownUnknowns.{known_unknown}");
        let referent = (known_unknown == EXTERNAL_CONTRACT_LOCK_KNOWN_UNKNOWN)
            .then(|| external_contract_lock_referent(active_external_lock))
            .transpose()?;
        let evidence_path = referent
            .map(ExternalContractLockReferent::evidence_path)
            .or(binding.evidence_path);
        push_block_with_referent(
            blocking,
            &field_path,
            BlockingKind::Ku,
            evidence_path,
            referent,
            Some(binding.upstream_owner),
        );
    }
    Ok(())
}

fn collect_candidate_artifacts(lock: &Map<String, Value>, blocking: &mut Vec<ReadinessBlocking>) {
    let Some(artifacts) = object_member(lock, "candidateArtifacts") else {
        push_block(
            blocking,
            "candidateArtifacts",
            BlockingKind::Missing,
            None,
            Some("Stage 3"),
        );
        return;
    };
    for artifact in ["darwin-arm64", "linux-x64", "windows-x64"] {
        let Some(artifact_value) = object_member(artifacts, artifact) else {
            push_block(
                blocking,
                &format!("candidateArtifacts.{artifact}"),
                BlockingKind::Missing,
                None,
                Some("Stage 3"),
            );
            continue;
        };
        let prefix = format!("candidateArtifacts.{artifact}");
        collect_nullable_member(
            blocking,
            artifact_value,
            "sha256",
            &format!("{prefix}.sha256"),
            None,
            "Stage 3",
        );
        collect_nullable_member(
            blocking,
            artifact_value,
            "sizeBytes",
            &format!("{prefix}.sizeBytes"),
            None,
            "Stage 3",
        );
        if artifact_value.get("httpVerified") == Some(&Value::Bool(false)) {
            push_block(
                blocking,
                &format!("{prefix}.httpVerified"),
                BlockingKind::Unresolved,
                None,
                Some("Stage 3"),
            );
        }
    }
}

fn collect_reference_environment(
    lock: &Map<String, Value>,
    lock_key: &str,
    blocking: &mut Vec<ReadinessBlocking>,
) {
    let Some(environments) = object_member(lock, "referenceEnvironments") else {
        push_block(
            blocking,
            "referenceEnvironments",
            BlockingKind::Missing,
            None,
            Some("macOS arm64 and Windows x86-64 reference hosts"),
        );
        return;
    };
    let Some(environment_value) = object_member(environments, lock_key) else {
        push_block(
            blocking,
            &format!("referenceEnvironments.{lock_key}"),
            BlockingKind::Missing,
            None,
            Some("macOS arm64 and Windows x86-64 reference hosts"),
        );
        return;
    };
    for field in ENVIRONMENT_FIELDS {
        collect_nullable_member(
            blocking,
            environment_value,
            field,
            &format!("referenceEnvironments.{lock_key}.{field}"),
            None,
            "macOS arm64 and Windows x86-64 reference hosts",
        );
    }
}

fn collect_workload(lock: &Map<String, Value>, blocking: &mut Vec<ReadinessBlocking>) {
    let Some(workload) = object_member(lock, "workload") else {
        push_block(
            blocking,
            "workload",
            BlockingKind::Missing,
            None,
            Some("next Stage 4 epic"),
        );
        return;
    };
    for field in WORKLOAD_FIELDS {
        collect_nullable_member(
            blocking,
            workload,
            field,
            &format!("workload.{field}"),
            None,
            "next Stage 4 epic",
        );
    }
}

fn collect_measurement_policy(
    lock: &Map<String, Value>,
    active_external_lock: &Value,
    blocking: &mut Vec<ReadinessBlocking>,
) -> Result<(), ReadinessError> {
    let Some(policy) = object_member(lock, "measurementPolicy") else {
        push_block(
            blocking,
            "measurementPolicy",
            BlockingKind::Missing,
            None,
            Some("Stage 3"),
        );
        return Ok(());
    };
    for field in POLICY_FIELDS
        .iter()
        .filter(|field| field.candidate_required)
    {
        let referent = (field.name == "externalContractLock")
            .then(|| external_contract_lock_referent(active_external_lock))
            .transpose()?;
        let evidence_path = referent
            .map(ExternalContractLockReferent::evidence_path)
            .or(field.evidence_path);
        collect_nullable_member_with_referent(
            blocking,
            policy,
            field.name,
            &format!("measurementPolicy.{}", field.name),
            evidence_path,
            referent,
            field.upstream_owner,
        );
    }
    if policy
        .get("layoutPrequalificationIdentities")
        .is_some_and(|value| !value.is_null())
        && !layout_prequalification_identities_complete(policy)
    {
        push_block(
            blocking,
            "measurementPolicy.layoutPrequalificationIdentities",
            BlockingKind::Unresolved,
            None,
            Some("Stage 3"),
        );
    }
    Ok(())
}

fn collect_resolved_tools(lock: &Map<String, Value>, blocking: &mut Vec<ReadinessBlocking>) {
    match lock.get("resolvedTools") {
        Some(Value::Array(tools)) if tools.is_empty() => push_block(
            blocking,
            "resolvedTools",
            BlockingKind::Missing,
            Some("qualification/tools/native-contract-toolchain.json"),
            Some("OXY-A008"),
        ),
        Some(Value::Array(_)) => {}
        Some(Value::Null) => push_block(
            blocking,
            "resolvedTools",
            BlockingKind::Null,
            Some("qualification/tools/native-contract-toolchain.json"),
            Some("OXY-A008"),
        ),
        Some(_) | None => push_block(
            blocking,
            "resolvedTools",
            BlockingKind::Missing,
            Some("qualification/tools/native-contract-toolchain.json"),
            Some("OXY-A008"),
        ),
    }
}

fn required_field_is_present(lock: &Map<String, Value>, field_path: &str) -> bool {
    let mut object = lock;
    let mut segments = field_path.split('.').peekable();
    while let Some(segment) = segments.next() {
        let Some(value) = object.get(segment) else {
            return false;
        };
        if segments.peek().is_none() {
            return true;
        }
        let Some(next_object) = value.as_object() else {
            return false;
        };
        object = next_object;
    }
    false
}

fn object_member<'value>(
    object: &'value Map<String, Value>,
    field: &str,
) -> Option<&'value Map<String, Value>> {
    object.get(field).and_then(Value::as_object)
}

fn collect_nullable_member(
    blocking: &mut Vec<ReadinessBlocking>,
    object: &Map<String, Value>,
    field: &str,
    field_path: &str,
    evidence_path: Option<&str>,
    upstream_owner: &str,
) {
    collect_nullable_member_with_referent(
        blocking,
        object,
        field,
        field_path,
        evidence_path,
        None,
        upstream_owner,
    );
}

fn collect_nullable_member_with_referent(
    blocking: &mut Vec<ReadinessBlocking>,
    object: &Map<String, Value>,
    field: &str,
    field_path: &str,
    evidence_path: Option<&str>,
    referent: Option<ExternalContractLockReferent>,
    upstream_owner: &str,
) {
    match object.get(field) {
        Some(Value::Null) => push_block_with_referent(
            blocking,
            field_path,
            BlockingKind::Null,
            evidence_path,
            referent,
            Some(upstream_owner),
        ),
        Some(Value::String(value)) if value.trim().is_empty() => push_block_with_referent(
            blocking,
            field_path,
            BlockingKind::Unresolved,
            evidence_path,
            referent,
            Some(upstream_owner),
        ),
        Some(_) => {}
        None => push_block_with_referent(
            blocking,
            field_path,
            BlockingKind::Missing,
            evidence_path,
            referent,
            Some(upstream_owner),
        ),
    }
}

fn push_block(
    blocking: &mut Vec<ReadinessBlocking>,
    field_path: &str,
    kind: BlockingKind,
    evidence_path: Option<&str>,
    upstream_owner: Option<&str>,
) {
    push_block_with_referent(
        blocking,
        field_path,
        kind,
        evidence_path,
        None,
        upstream_owner,
    );
}

fn push_block_with_referent(
    blocking: &mut Vec<ReadinessBlocking>,
    field_path: &str,
    kind: BlockingKind,
    evidence_path: Option<&str>,
    referent: Option<ExternalContractLockReferent>,
    upstream_owner: Option<&str>,
) {
    blocking.push(ReadinessBlocking {
        field_path: field_path.to_owned(),
        kind,
        evidence_path: evidence_path.map(str::to_owned),
        referent,
        upstream_owner: upstream_owner.map(str::to_owned),
    });
}

#[derive(Clone, Copy)]
struct PolicyField {
    name: &'static str,
    evidence_path: Option<&'static str>,
    upstream_owner: &'static str,
    candidate_required: bool,
}

#[derive(Clone, Copy)]
struct KnownUnknownBinding {
    known_unknown: &'static str,
    required_field: &'static str,
    evidence_path: Option<&'static str>,
    upstream_owner: &'static str,
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::{
        BlockingKind, ReadinessGate, ReadinessStatus, StagedInputRegistry,
        candidate_implementation_report, candidate_implementation_report_for_environment,
        qualification_lock_environment_key, tier1_environment_id,
    };

    const COMPLETE: &[u8] =
        include_bytes!("../../../qualification/fixtures/readiness/complete.synthetic.json");
    const CLEARED_WITHOUT_EVIDENCE: &[u8] =
        include_bytes!("../../../qualification/fixtures/readiness/cleared-without-evidence.json");
    const ACTIVE_EXTERNAL_CONTRACT_LOCK: &[u8] =
        include_bytes!("../../../qualification/contracts/external-contract-lock.json");

    #[test]
    fn canonical_environment_mapping_is_closed_and_ordered() {
        assert_eq!(
            qualification_lock_environment_key("wayland"),
            Some("wayland-linux-x86_64")
        );
        assert_eq!(
            qualification_lock_environment_key("x11"),
            Some("x11-linux-x86_64")
        );
        assert_eq!(
            qualification_lock_environment_key("macos"),
            Some("macos-arm64")
        );
        assert_eq!(
            qualification_lock_environment_key("windows"),
            Some("windows-x86_64")
        );
        assert_eq!(qualification_lock_environment_key("linux"), None);
        assert_eq!(
            tier1_environment_id("wayland-linux-x86_64"),
            Some("wayland")
        );
        assert_eq!(tier1_environment_id("linux-x86_64"), None);
        assert_eq!(
            super::QUALIFICATION_ENVIRONMENT_ORDER,
            ["wayland", "x11", "macos", "windows"]
        );
        assert_eq!(
            super::QUALIFICATION_CANDIDATE_ORDER,
            ["integrated", "focused"]
        );
    }

    #[test]
    fn staged_input_registry_binds_layout_inputs_and_excludes_measurement_only_scoring_inputs() {
        for (field, path) in [
            (
                "scoringAnchors",
                "qualification/staged/scoring-anchors.json",
            ),
            ("assessors", "qualification/staged/assessors.json"),
            ("fuzzCorpora", "qualification/staged/fuzz-corpora.json"),
            (
                "securityPatchRehearsal",
                "qualification/staged/security-patch-rehearsal.json",
            ),
            (
                "layoutVisitCorpus",
                "qualification/staged/layout-visit-corpus.json",
            ),
            (
                "layoutVisitCountingRules",
                "qualification/staged/layout-visit-counting-rules.json",
            ),
            (
                "layoutQualificationRecordSchema",
                "qualification/data-models/layout-qualification-record.schema.json",
            ),
            (
                "layoutPrequalificationRunSchema",
                "qualification/data-models/layout-prequalification-run.schema.json",
            ),
            (
                "layoutPrequalificationSuiteSchema",
                "qualification/data-models/layout-prequalification-suite.schema.json",
            ),
        ] {
            assert_eq!(
                StagedInputRegistry::measurement_policy_path(field),
                Some(path)
            );
        }
        assert_eq!(
            StagedInputRegistry::measurement_policy_path("layoutVisitCap"),
            None
        );
        assert_eq!(
            StagedInputRegistry::measurement_policy_path("layoutPrequalificationIdentities"),
            None
        );
        let bindings = StagedInputRegistry::candidate_status_input_bindings().collect::<Vec<_>>();
        assert!(
            bindings
                .iter()
                .any(|(field, _, _)| *field == "layoutVisitCorpus")
        );
        assert!(
            bindings
                .iter()
                .any(|(field, _, _)| *field == "layoutPrequalificationSuiteSchema")
        );
        assert!(
            !bindings
                .iter()
                .any(|(field, _, _)| *field == "scoringAnchors")
        );
        assert!(!bindings.iter().any(|(field, _, _)| *field == "assessors"));
    }

    #[test]
    fn complete_synthetic_lock_reports_ready_candidate_gates()
    -> Result<(), Box<dyn std::error::Error>> {
        let lock: Value = serde_json::from_slice(COMPLETE)?;
        let mut active_external_lock = active_external_contract_lock()?;
        *active_external_lock
            .pointer_mut("/contracts/spdx-3.0.1/epistemicStatus")
            .ok_or("active external lock must contain SPDX status")? =
            Value::String("kk-locked".to_owned());
        let report = candidate_implementation_report(&lock, &active_external_lock)?;
        assert_eq!(report.gate, ReadinessGate::CandidateImplementation);
        assert_eq!(report.environment, None);
        assert_eq!(report.status, ReadinessStatus::Ready);
        assert!(report.blocking.is_empty());
        let wayland = candidate_implementation_report_for_environment(
            &lock,
            &active_external_lock,
            "wayland",
        )?;
        assert_eq!(wayland.status, ReadinessStatus::Ready);
        Ok(())
    }

    #[test]
    fn a_verified_wayland_gate_does_not_wait_for_later_environments()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut lock: Value = serde_json::from_slice(COMPLETE)?;
        *lock
            .pointer_mut("/qualificationSequence/enteredCandidates")
            .ok_or("complete lock must contain entered candidates")? = Value::Array(Vec::new());
        for environment in ["x11-linux-x86_64", "macos-arm64", "windows-x86_64"] {
            let object = lock
                .pointer_mut(&format!("/referenceEnvironments/{environment}"))
                .and_then(Value::as_object_mut)
                .ok_or("complete lock must contain every environment")?;
            object.insert(
                "candidateImplementationReady".to_owned(),
                Value::Bool(false),
            );
            object.insert("measurementReady".to_owned(), Value::Bool(false));
            for field in super::ENVIRONMENT_FIELDS {
                object.insert((*field).to_owned(), Value::Null);
            }
        }
        let kus = lock
            .get_mut("preImplementationKnownUnknowns")
            .and_then(Value::as_array_mut)
            .ok_or("complete lock must contain KUs")?;
        *kus = [
            "complete-ime-editing-geometry-and-accessibility-maps",
            "x11-minimum-platform-and-protocol-versions",
            "macos-minimum-platform-and-protocol-versions",
            "windows-minimum-platform-and-protocol-versions",
        ]
        .iter()
        .map(|value| Value::String((*value).to_owned()))
        .collect();
        let mut active_external_lock = active_external_contract_lock()?;
        *active_external_lock
            .pointer_mut("/contracts/spdx-3.0.1/epistemicStatus")
            .ok_or("active external lock must contain SPDX status")? =
            Value::String("kk-locked".to_owned());
        let wayland = candidate_implementation_report_for_environment(
            &lock,
            &active_external_lock,
            "wayland",
        )?;
        assert_eq!(wayland.status, ReadinessStatus::Ready);
        let x11 =
            candidate_implementation_report_for_environment(&lock, &active_external_lock, "x11")?;
        assert_eq!(x11.status, ReadinessStatus::Open);
        let macos =
            candidate_implementation_report_for_environment(&lock, &active_external_lock, "macos")?;
        assert!(
            macos.blocking.iter().any(|blocking| {
                blocking.field_path
                    == "preImplementationKnownUnknowns.complete-ime-editing-geometry-and-accessibility-maps"
            }),
            "the macOS/Windows-scoped IME and accessibility KU must remain open in scope"
        );
        Ok(())
    }

    #[test]
    fn a_wayland_candidate_claim_requires_capture_references_before_measurement()
    -> Result<(), Box<dyn std::error::Error>> {
        let lock: Value = serde_json::from_str(include_str!(
            "../../../qualification/fixtures/contracts/qualification-lock/valid/candidate-implementation-wayland-unentered.json"
        ))?;
        let mut active_external_lock = active_external_contract_lock()?;
        *active_external_lock
            .pointer_mut("/contracts/spdx-3.0.1/epistemicStatus")
            .ok_or("active external lock must contain SPDX status")? =
            Value::String("kk-locked".to_owned());
        let report = candidate_implementation_report_for_environment(
            &lock,
            &active_external_lock,
            "wayland",
        )?;
        assert_eq!(report.status, ReadinessStatus::Ready);

        for binding in ["projection", "inventory"] {
            let mut unbound = lock.clone();
            *unbound
                .pointer_mut(&format!(
                    "/referenceEnvironments/wayland-linux-x86_64/{binding}"
                ))
                .ok_or("ready Wayland environment must contain capture bindings")? =
                serde_json::json!({"path": null, "sha256": null});
            assert!(matches!(
                candidate_implementation_report_for_environment(
                    &unbound,
                    &active_external_lock,
                    "wayland",
                ),
                Err(super::ReadinessError::InvalidLock {
                    code: "candidate-environment-capture-binding"
                })
            ));
        }
        Ok(())
    }

    #[test]
    fn out_of_order_environment_closure_is_rejected_fail_closed()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut lock: Value = serde_json::from_slice(COMPLETE)?;
        *lock
            .pointer_mut("/referenceEnvironments/wayland-linux-x86_64/candidateImplementationReady")
            .ok_or("complete lock must contain Wayland readiness")? = Value::Bool(false);
        let mut active_external_lock = active_external_contract_lock()?;
        *active_external_lock
            .pointer_mut("/contracts/spdx-3.0.1/epistemicStatus")
            .ok_or("active external lock must contain SPDX status")? =
            Value::String("kk-locked".to_owned());
        let result =
            candidate_implementation_report_for_environment(&lock, &active_external_lock, "x11");
        assert!(matches!(
            result,
            Err(super::ReadinessError::InvalidLock {
                code: "environment-sequence-prefix"
            })
        ));
        Ok(())
    }

    #[test]
    fn clearing_a_ku_string_without_its_evidence_keeps_the_gate_open()
    -> Result<(), Box<dyn std::error::Error>> {
        let lock: Value = serde_json::from_slice(CLEARED_WITHOUT_EVIDENCE)?;
        let report = candidate_implementation_report(&lock, &active_external_contract_lock()?)?;
        assert_eq!(report.status, ReadinessStatus::Open);
        assert!(
            report
                .blocking
                .iter()
                .any(|blocking| blocking.kind == BlockingKind::Ku
                    && blocking.field_path
                        == "preImplementationKnownUnknowns.layout-prequalification-identities")
        );
        assert!(
            report
                .blocking
                .iter()
                .any(|blocking| blocking.field_path == "resolvedTools"
                    && blocking.kind == BlockingKind::Missing)
        );
        assert!(
            !report
                .blocking
                .iter()
                .any(|blocking| blocking.field_path == "measurementPolicy.scoringAnchors")
        );
        assert!(
            !report
                .blocking
                .iter()
                .any(|blocking| blocking.field_path == "measurementPolicy.assessors")
        );
        Ok(())
    }

    #[test]
    fn external_contract_referent_requires_contracts_and_uses_the_staged_proposal_when_open()
    -> Result<(), Box<dyn std::error::Error>> {
        let active = active_external_contract_lock()?;
        assert_eq!(
            super::external_contract_lock_referent(&active)?,
            super::ExternalContractLockReferent::Proposal
        );
        let mut partially_resolved = active.clone();
        *partially_resolved
            .pointer_mut("/contracts/spdx-3.0.1/epistemicStatus")
            .ok_or("active external lock must contain SPDX status")? =
            Value::String("kk-locked".to_owned());
        assert_eq!(
            super::external_contract_lock_referent(&partially_resolved)?,
            super::ExternalContractLockReferent::Active
        );
        let empty = serde_json::json!({"contracts": {}});
        assert!(matches!(
            super::external_contract_lock_referent(&empty),
            Err(super::ExternalContractLockReferentError::EmptyContracts)
        ));
        Ok(())
    }

    fn active_external_contract_lock() -> Result<Value, serde_json::Error> {
        serde_json::from_slice(ACTIVE_EXTERNAL_CONTRACT_LOCK)
    }
}
