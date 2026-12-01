//! Evidence, baseline, and platform traceability validation.

use oxyflut_qualification::hash::hash_file;

use super::edges::REQUIRED_ACCESSIBILITY_CATEGORIES;
use super::tokens::symbol_resolves;
use super::*;

const PRESERVED_FIXTURE_PREFIXES: &[&str] = &[
    "qualification/fixtures/external-contracts/macos/",
    "qualification/fixtures/external-contracts/wayland/",
    "qualification/fixtures/external-contracts/x11/",
];
const PRESERVED_SIDECAR_KEYS: &[&str] = &[
    "kind",
    "repository",
    "commit",
    "path",
    "retrievalUrl",
    "license",
    "licenseNote",
    "licenseUrl",
    "licenseSource",
    "version",
    "sha256",
];
const PRESERVED_LICENSE_SOURCE_KEYS: &[&str] = &["repository", "path", "commit"];

pub(crate) fn validate_baseline_structure(
    root: &Path,
    bytes: &[u8],
    active: SpecificationVersion,
    flows: &FlowBindings,
) -> Result<(), TraceabilityError> {
    let authority = BaselineAuthority::new(active, flows)?;
    CapabilityBaseline::parse_json(bytes)?.validate_structure(root, &authority)?;
    Ok(())
}

pub(crate) fn validate_baseline_provenance(
    root: &Path,
    baseline: &Value,
) -> Result<(), TraceabilityError> {
    let provenance = object_field(baseline, "provenance")?;
    match string_from(provenance, "kind")? {
        "synthetic"
            if provenance
                .get("approvalEvidence")
                .is_some_and(Value::is_null) =>
        {
            Ok(())
        }
        "approved" => resolve_evidence_object(
            root,
            provenance
                .get("approvalEvidence")
                .and_then(Value::as_object)
                .ok_or_else(|| error("baseline-approval-evidence"))?,
        ),
        "synthetic" => fail("baseline-approval-evidence"),
        _ => fail("baseline-provenance"),
    }
}

#[allow(
    dead_code,
    reason = "Later contract-validation families validate artifact manifests."
)]
/// Validates artifact paths and the declared link-content semantics without dereferencing links.
///
/// # Errors
///
/// Returns an error for duplicate or escaping paths, a regular-file target, or an inconsistent hardlink or symlink digest.
pub(crate) fn validate_artifact_manifest(manifest: &Value) -> Result<(), TraceabilityError> {
    let mut entries = BTreeMap::<RepositoryPath, &Value>::new();
    for entry in array_field(manifest, "files")? {
        let path = RepositoryPath::parse(string_field(entry, "path")?)
            .map_err(|_| error("artifact-path"))?;
        if entries.insert(path, entry).is_some() {
            return fail("artifact-path-duplicate");
        }
    }
    let mut link_targets = BTreeSet::new();
    for entry in entries.values() {
        match string_field(entry, "kind")? {
            "file" if entry.get("linkTarget").is_none() => {}
            "file" => return fail("artifact-file-link-target"),
            "hardlink" => {
                let target = link_target(entry)?;
                if !link_targets.insert(target.clone()) {
                    return fail("artifact-link-target-duplicate");
                }
                let target_entry = entries
                    .get(target.as_path())
                    .ok_or_else(|| error("artifact-hardlink-target"))?;
                if string_field(target_entry, "kind")? != "file"
                    || integer_field(target_entry, "size")? != integer_field(entry, "size")?
                    || string_field(target_entry, "sha256")? != string_field(entry, "sha256")?
                {
                    return fail("artifact-hardlink-content");
                }
            }
            "symlink" => {
                let target = link_target(entry)?;
                if !link_targets.insert(target.clone()) {
                    return fail("artifact-link-target-duplicate");
                }
                let bytes = target.as_path().as_str().as_bytes();
                let digest = hash_reader(bytes).map_err(|source| TraceabilityError::Hash {
                    path: PathBuf::from("artifact-link-target"),
                    source,
                })?;
                if digest != digest_field(entry, "sha256", "artifact-symlink-digest")?
                    || integer_field(entry, "size")?
                        != u64::try_from(bytes.len()).map_err(|_| error("artifact-symlink-size"))?
                {
                    return fail("artifact-symlink-content");
                }
            }
            _ => return fail("artifact-kind"),
        }
    }
    Ok(())
}

#[allow(
    dead_code,
    reason = "Later contract-validation families validate raw measurement records."
)]
/// Validates raw-measurement constraint identity and unique `(constraintId, launch, ordinal)` keys.
///
/// # Errors
///
/// Returns an error when a sample names an unknown constraint or duplicates its composite key.
pub(crate) fn validate_raw_measurement(
    measurement: &Value,
    constraints: &BTreeSet<ConstraintId>,
) -> Result<(), TraceabilityError> {
    let mut seen = BTreeSet::new();
    for sample in array_field(measurement, "samples")? {
        let constraint = ConstraintId::parse(string_field(sample, "constraintId")?)
            .map_err(|_| error("raw-sample-constraint"))?;
        if !constraints.contains(&constraint) {
            return fail("raw-sample-constraint");
        }
        if !seen.insert((
            constraint,
            integer_field(sample, "launch")?,
            integer_field(sample, "ordinal")?,
        )) {
            return fail("raw-sample-key-duplicate");
        }
    }
    Ok(())
}

/// Validates a promotion qualification-evidence record against the active fixture or workspace authority.
///
/// # Errors
///
/// Returns an error when the active specification, exact PRD gate sets, diagnostic registry, platform baseline, or typed absence proof is invalid.
pub(crate) fn validate_promotion_qualification_evidence(
    root: &Path,
    record: &Value,
    phase: &Value,
) -> Result<(), TraceabilityError> {
    let active = specification_field(phase)?;
    let capabilities = load_flow_bindings(root)?.into_keys().collect();
    let constraints = constraint_authority(root)?;
    let registry = read_json(&root.join(REGISTRY_PATH))?;
    let active_platform_path =
        RepositoryPath::parse(PLATFORM_PATH).map_err(|_| error("not-applicable-baseline-path"))?;
    validate_qualification_evidence(
        root,
        record,
        &active,
        &capabilities,
        &constraints,
        &registry,
        &active_platform_path,
    )
}

#[allow(
    dead_code,
    reason = "Later contract-validation families validate qualification evidence records."
)]
/// Validates a qualification evidence record's exact gate sets and typed absence proof.
///
/// # Errors
///
/// Returns an error when an eligible gate, evidence path or digest, candidate, environment, or absent-event binding is invalid.
pub(crate) fn validate_qualification_evidence(
    root: &Path,
    record: &Value,
    active: &SpecificationVersion,
    capabilities: &BTreeSet<CapabilityId>,
    constraints: &BTreeSet<ConstraintId>,
    registry: &Value,
    active_platform_path: &RepositoryPath,
) -> Result<(), TraceabilityError> {
    let candidate = string_field(record, "candidate")?
        .parse::<CandidateId>()
        .map_err(|_| error("candidate-identifier"))?;
    let eligible = string_field(record, "eligibility")? == "eligible";
    let environments = object_field(record, "environmentResults")?;
    let environment_ids = environment_keys(environments)?;
    if environment_ids.len() != 4
        || EnvironmentId::tier_one()
            .iter()
            .any(|item| !environment_ids.contains(item))
    {
        return fail("evidence-environment-set");
    }
    for (name, results) in environments {
        let environment = name
            .parse::<EnvironmentId>()
            .map_err(|_| error("environment-identifier"))?;
        let results = results
            .as_object()
            .ok_or_else(|| error("evidence-capability-set"))?;
        if &capability_keys(results, "evidence-capability-set")? != capabilities {
            return fail("evidence-capability-set");
        }
        for (id, result) in results {
            validate_gate(
                root,
                result,
                &GateId::parse(id).map_err(|_| error("evidence-gate"))?,
                candidate,
                Some(environment),
                eligible,
                active,
                registry,
                active_platform_path,
            )?;
        }
    }
    let aggregate = object_field(record, "constraintResults")?;
    if &constraint_keys(aggregate)? != constraints {
        return fail("evidence-constraint-set");
    }
    for (id, result) in aggregate {
        validate_gate(
            root,
            result,
            &GateId::parse(id).map_err(|_| error("evidence-gate"))?,
            candidate,
            None,
            eligible,
            active,
            registry,
            active_platform_path,
        )?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn validate_gate(
    root: &Path,
    result: &Value,
    gate: &GateId,
    candidate: CandidateId,
    environment: Option<EnvironmentId>,
    eligible: bool,
    active: &SpecificationVersion,
    registry: &Value,
    active_platform_path: &RepositoryPath,
) -> Result<(), TraceabilityError> {
    let status = string_field(result, "status")?;
    for evidence in array_field(result, "evidence")? {
        resolve_evidence(root, evidence)?;
    }
    if eligible && !matches!(status, "pass" | "not-applicable-kk") {
        return fail("eligible-gate-status");
    }
    match status {
        "pass" if result.get("notApplicable").is_some_and(Value::is_null) => Ok(()),
        "pass" => fail("pass-absence-binding"),
        "not-applicable-kk" => validate_absence_binding(
            root,
            result
                .get("notApplicable")
                .and_then(Value::as_object)
                .ok_or_else(|| error("not-applicable-binding"))?,
            gate,
            candidate,
            environment,
            active,
            registry,
            active_platform_path,
        ),
        "fail" | "gating-ku" => Ok(()),
        _ => fail("gate-status"),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn validate_absence_binding(
    root: &Path,
    binding: &serde_json::Map<String, Value>,
    gate: &GateId,
    candidate: CandidateId,
    environment: Option<EnvironmentId>,
    active: &SpecificationVersion,
    registry: &Value,
    active_platform_path: &RepositoryPath,
) -> Result<(), TraceabilityError> {
    let reference = binding
        .get("platformBaseline")
        .and_then(Value::as_object)
        .ok_or_else(|| error("not-applicable-binding"))?;
    let path = RepositoryPath::parse(string_from(reference, "path")?)
        .map_err(|_| error("not-applicable-baseline-path"))?;
    if &path != active_platform_path {
        return fail("not-applicable-baseline-path");
    }
    let baseline_path = root.join(path.as_str());
    if hash_file(&baseline_path).map_err(|source| TraceabilityError::Hash {
        path: baseline_path.clone(),
        source,
    })? != digest_from(
        string_from(reference, "sha256")?,
        "not-applicable-baseline-digest",
    )? {
        return fail("not-applicable-baseline-digest");
    }
    if string_from(reference, "schemaVersion")? != PLATFORM_SCHEMA_VERSION {
        return fail("not-applicable-baseline-schema-version");
    }
    if &SpecificationVersion::parse(string_from(reference, "specificationVersion")?)
        .map_err(|_| error("not-applicable-baseline-specification-version"))?
        != active
    {
        return fail("not-applicable-baseline-specification-version");
    }
    let baseline = read_json(&baseline_path)?;
    if &specification_field(&baseline)? != active {
        return fail("not-applicable-baseline-specification-version");
    }
    let absent_id = AbsentEventId::parse(string_from(binding, "absentEventId")?)
        .map_err(|_| error("absent-event-id"))?;
    let entry = array_field(&baseline, "absentEvents")?
        .iter()
        .find(|entry| entry.get("id").and_then(Value::as_str) == Some(absent_id.as_str()))
        .ok_or_else(|| error("absent-event-unknown"))?;
    validate_absent_event(root, entry, gate, candidate, environment, registry)
}

pub(crate) fn validate_absent_event(
    root: &Path,
    entry: &Value,
    gate: &GateId,
    candidate: CandidateId,
    environment: Option<EnvironmentId>,
    registry: &Value,
) -> Result<(), TraceabilityError> {
    if GateId::parse(string_field(entry, "gateId")?).map_err(|_| error("absent-event-gate"))?
        != *gate
    {
        return fail("absent-event-gate");
    }
    let event = EventName::parse(string_field(entry, "eventId")?)
        .map_err(|_| error("absent-event-event"))?;
    if !object_field(registry, "events")?.contains_key(event.as_str()) {
        return fail("absent-event-event");
    }
    if string_field(entry, "status")? != "absent-kk" {
        return fail("absent-event-status");
    }
    if !string_array(entry, "candidates")?.contains(&candidate.as_str()) {
        return fail("absent-event-candidate");
    }
    let environments = string_array(entry, "environments")?;
    match environment {
        None if EnvironmentId::tier_one()
            .iter()
            .any(|item| !environments.contains(&item.as_str())) =>
        {
            return fail("absent-event-aggregate-environments");
        }
        Some(environment) if !environments.contains(&environment.as_str()) => {
            return fail("absent-event-environment");
        }
        None | Some(_) => {}
    }
    let evidence = array_field(entry, "evidence")?;
    if evidence.is_empty() {
        return fail("absent-event-evidence");
    }
    for item in evidence {
        resolve_platform_evidence(root, item)?;
    }
    Ok(())
}

pub(crate) fn validate_platform_baseline(
    root: &Path,
    baseline: &Value,
    active: &SpecificationVersion,
    registry: &Value,
) -> Result<(), TraceabilityError> {
    let schema_registry = schema_registry(root)?;
    validate_platform_baseline_with_schema(root, baseline, active, registry, &schema_registry)
}

fn validate_platform_baseline_with_schema(
    root: &Path,
    baseline: &Value,
    active: &SpecificationVersion,
    registry: &Value,
    schema_registry: &SchemaRegistry,
) -> Result<(), TraceabilityError> {
    if &specification_field(baseline)? != active {
        return fail("platform-specification-version");
    }
    let environments = object_field(baseline, "environments")?;
    let keys = environment_keys(environments)?;
    if keys.len() != 4
        || EnvironmentId::tier_one()
            .iter()
            .any(|item| !keys.contains(item))
    {
        return fail("platform-environment-set");
    }
    for (name, environment) in environments {
        let environment_id = name
            .parse::<EnvironmentId>()
            .map_err(|_| error("environment-identifier"))?;
        validate_platform_environment(root, environment, environment_id, schema_registry)?;
    }
    let mut absent_ids = BTreeSet::new();
    for entry in array_field(baseline, "absentEvents")? {
        let id = AbsentEventId::parse(string_field(entry, "id")?)
            .map_err(|_| error("absent-event-id"))?;
        if !absent_ids.insert(id) {
            return fail("absent-event-duplicate");
        }
        GateId::parse(string_field(entry, "gateId")?).map_err(|_| error("absent-event-gate"))?;
        let event = EventName::parse(string_field(entry, "eventId")?)
            .map_err(|_| error("absent-event-event"))?;
        if !object_field(registry, "events")?.contains_key(event.as_str()) {
            return fail("absent-event-event");
        }
        if string_field(entry, "status")? != "absent-kk" {
            return fail("absent-event-status");
        }
        for candidate in string_array(entry, "candidates")? {
            let _ = candidate
                .parse::<CandidateId>()
                .map_err(|_| error("candidate-identifier"))?;
        }
        for environment in string_array(entry, "environments")? {
            let _ = environment
                .parse::<EnvironmentId>()
                .map_err(|_| error("environment-identifier"))?;
        }
        let evidence = array_field(entry, "evidence")?;
        if evidence.is_empty() {
            return fail("absent-event-evidence");
        }
        for item in evidence {
            resolve_platform_evidence(root, item)?;
        }
    }
    Ok(())
}

fn validate_platform_environment(
    root: &Path,
    environment: &Value,
    environment_id: EnvironmentId,
    schema_registry: &SchemaRegistry,
) -> Result<(), TraceabilityError> {
    validate_kk_claim(root, object_value(environment, "minimumVersion")?)?;
    for protocol in array_field(environment, "protocols")? {
        validate_kk_claim(root, protocol)?;
    }
    validate_kk_claim(root, object_value(environment, "ime")?)?;
    validate_kk_claim(root, object_value(environment, "timing")?)?;
    for candidate in CandidateId::all() {
        validate_kk_claim(
            root,
            object_value(
                object_value(environment, "allocations")?,
                candidate.as_str(),
            )?,
        )?;
        validate_accessibility_reference(
            root,
            object_value(
                object_value(environment, "accessibilityMaps")?,
                candidate.as_str(),
            )?,
            environment_id,
            candidate,
            schema_registry,
        )?;
    }
    validate_contract_reference(root, object_value(environment, "recoveryBaseline")?)
}

fn validate_kk_claim(root: &Path, claim: &Value) -> Result<(), TraceabilityError> {
    let evidence = array_field(claim, "evidence")?;
    match string_field(claim, "status")? {
        "ku-gating" => validate_platform_evidence_array(root, evidence),
        "kk" => {
            if evidence.is_empty() {
                return fail("kk-evidence-missing");
            }
            validate_platform_evidence_array(root, evidence)
        }
        _ => fail("platform-claim-status"),
    }
}

fn validate_platform_evidence_array(
    root: &Path,
    evidence: &[Value],
) -> Result<(), TraceabilityError> {
    for item in evidence {
        resolve_platform_evidence(root, item)?;
    }
    Ok(())
}

fn validate_contract_reference(root: &Path, reference: &Value) -> Result<(), TraceabilityError> {
    match string_field(reference, "status")? {
        "ku-gating" => Ok(()),
        "kk" => resolve_platform_evidence(root, reference),
        _ => fail("platform-claim-status"),
    }
}

fn resolve_platform_evidence(root: &Path, item: &Value) -> Result<(), TraceabilityError> {
    resolve_evidence(root, item)?;
    let path = string_field(item, "path")?;
    if is_preserved_fixture_path(path) {
        validate_preserved_fixture_sidecar(root, path, string_field(item, "sha256")?)?;
    }
    Ok(())
}

fn is_preserved_fixture_path(path: &str) -> bool {
    PRESERVED_FIXTURE_PREFIXES.iter().any(|prefix| {
        path.strip_prefix(prefix)
            .is_some_and(|fixture_name| !fixture_name.is_empty())
    })
}

fn validate_preserved_fixture_sidecar(
    root: &Path,
    fixture_path: &str,
    expected_digest: &str,
) -> Result<(), TraceabilityError> {
    let sidecar_reference = format!("{fixture_path}.source.json");
    let sidecar_path =
        confined_regular_file(root, &sidecar_reference, "preserved-fixture-sidecar")?;
    let sidecar = read_json(&sidecar_path)?;
    let object = sidecar
        .as_object()
        .ok_or_else(|| error("preserved-fixture-sidecar"))?;
    validate_preserved_sidecar_shape(object)?;
    let recorded = object
        .get("sha256")
        .and_then(Value::as_str)
        .ok_or_else(|| error("preserved-fixture-sidecar"))?;
    if recorded != expected_digest {
        return fail("preserved-fixture-digest");
    }
    let fixture_local_path = root.join(fixture_path);
    let actual = hash_file(&fixture_local_path).map_err(|source| TraceabilityError::Hash {
        path: fixture_local_path.clone(),
        source,
    })?;
    if actual != digest_from(expected_digest, "preserved-fixture-digest")? {
        return fail("preserved-fixture-digest");
    }
    Ok(())
}

fn confined_regular_file(
    root: &Path,
    repository_path: &str,
    code: &'static str,
) -> Result<PathBuf, TraceabilityError> {
    let unresolved = root.join(repository_path);
    let direct_metadata = fs::symlink_metadata(&unresolved).map_err(|source| {
        if source.kind() == io::ErrorKind::NotFound {
            error(code)
        } else {
            TraceabilityError::Io {
                path: unresolved.clone(),
                source,
            }
        }
    })?;
    if !direct_metadata.file_type().is_file() {
        return fail(code);
    }
    let canonical_root = fs::canonicalize(root).map_err(|source| TraceabilityError::Io {
        path: root.to_path_buf(),
        source,
    })?;
    let resolved = fs::canonicalize(&unresolved).map_err(|source| TraceabilityError::Io {
        path: unresolved.clone(),
        source,
    })?;
    if !resolved.starts_with(canonical_root) {
        return fail(code);
    }
    Ok(resolved)
}

fn validate_preserved_sidecar_shape(
    object: &serde_json::Map<String, Value>,
) -> Result<(), TraceabilityError> {
    if object
        .keys()
        .any(|key| !PRESERVED_SIDECAR_KEYS.contains(&key.as_str()))
    {
        return fail("preserved-fixture-sidecar");
    }
    for key in [
        "kind",
        "repository",
        "commit",
        "path",
        "retrievalUrl",
        "license",
        "licenseSource",
        "version",
        "sha256",
    ] {
        if !object.contains_key(key) {
            return fail("preserved-fixture-sidecar");
        }
    }
    if object.get("kind").and_then(Value::as_str) != Some("authoritative")
        || !nonempty_string_field(object, "repository")
        || !nullable_string_field(object, "commit")
        || !nullable_string_field(object, "version")
        || !optional_nullable_string_field(object, "licenseNote")
        || !optional_nullable_string_field(object, "licenseUrl")
    {
        return fail("preserved-fixture-sidecar");
    }
    let Some(path) = object.get("path").and_then(Value::as_str) else {
        return fail("preserved-fixture-sidecar");
    };
    if !is_upstream_relative_path(path)
        || object
            .get("retrievalUrl")
            .and_then(Value::as_str)
            .is_none_or(|url| !url.starts_with("https://"))
        || object
            .get("sha256")
            .and_then(Value::as_str)
            .is_none_or(|digest| digest.len() != 64)
    {
        return fail("preserved-fixture-sidecar");
    }
    let license = object
        .get("license")
        .and_then(Value::as_str)
        .ok_or_else(|| error("preserved-fixture-sidecar"))?;
    if license.is_empty() {
        return fail("preserved-fixture-sidecar");
    }
    let license_source = object
        .get("licenseSource")
        .and_then(Value::as_object)
        .ok_or_else(|| error("preserved-fixture-sidecar"))?;
    if license_source
        .keys()
        .any(|key| !PRESERVED_LICENSE_SOURCE_KEYS.contains(&key.as_str()))
        || !optional_nullable_string_field(license_source, "repository")
        || !optional_nullable_string_field(license_source, "path")
        || !optional_nullable_string_field(license_source, "commit")
    {
        return fail("preserved-fixture-sidecar");
    }
    if let Some(license_path) = license_source.get("path").and_then(Value::as_str)
        && !is_upstream_relative_path(license_path)
    {
        return fail("preserved-fixture-sidecar");
    }
    if license.starts_with("LicenseRef-")
        && object
            .get("licenseNote")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
    {
        return fail("preserved-fixture-sidecar");
    }
    if license == "LicenseRef-page-copyright-notice"
        && object
            .get("licenseUrl")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
    {
        return fail("preserved-fixture-sidecar");
    }
    if !license.starts_with("LicenseRef-")
        && license_source
            .get("path")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
    {
        return fail("preserved-fixture-sidecar");
    }
    Ok(())
}

fn nonempty_string_field(object: &serde_json::Map<String, Value>, key: &str) -> bool {
    object
        .get(key)
        .and_then(Value::as_str)
        .is_some_and(|value| !value.is_empty())
}

fn nullable_string_field(object: &serde_json::Map<String, Value>, key: &str) -> bool {
    object
        .get(key)
        .is_some_and(|value| value.is_null() || value.as_str().is_some())
}

fn optional_nullable_string_field(object: &serde_json::Map<String, Value>, key: &str) -> bool {
    object
        .get(key)
        .is_none_or(|value| value.is_null() || value.as_str().is_some())
}

fn is_upstream_relative_path(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.starts_with("qualification/") {
        return false;
    }
    let components = path.split('/').collect::<Vec<_>>();
    for (index, component) in components.iter().enumerate() {
        let trailing_empty = component.is_empty() && index + 1 == components.len();
        if component.is_empty() && !trailing_empty {
            return false;
        }
        if *component == "." || *component == ".." || component.contains('\\') {
            return false;
        }
    }
    true
}

fn validate_accessibility_reference(
    root: &Path,
    reference: &Value,
    environment: EnvironmentId,
    candidate: CandidateId,
    schema_registry: &SchemaRegistry,
) -> Result<(), TraceabilityError> {
    match string_field(reference, "status")? {
        "kk" => {}
        "ku-gating" => return Ok(()),
        _ => return fail("accessibility-reference-status"),
    }
    let path = RepositoryPath::parse(string_field(reference, "path")?)
        .map_err(|_| error("accessibility-path"))?;
    let map_path = root.join(path.as_str());
    if hash_file(&map_path).map_err(|source| TraceabilityError::Hash {
        path: map_path.clone(),
        source,
    })? != digest_field(reference, "sha256", "accessibility-digest")?
    {
        return fail("accessibility-digest");
    }
    let map = read_json(&map_path)?;
    validate_referenced_schema(
        schema_registry,
        ACCESSIBILITY_MAP_SCHEMA,
        &map_path,
        &map,
        "accessibility-schema",
    )?;
    if string_field(&map, "environment")? != environment.as_str()
        || string_field(&map, "candidate")? != candidate.as_str()
    {
        return fail("accessibility-identity");
    }
    if string_field(&map, "epistemicStatus")? != "kk-complete" {
        return fail("accessibility-status");
    }
    let forward = object_field(&map, "forward")?;
    for category in REQUIRED_ACCESSIBILITY_CATEGORIES {
        if string_field(
            forward
                .get(*category)
                .ok_or_else(|| error("accessibility-category"))?,
            "status",
        )? != "kk"
        {
            return fail("accessibility-ku");
        }
    }
    for action in array_field(&map, "reverseActions")? {
        if string_field(action, "status")? != "kk" {
            return fail("accessibility-ku");
        }
        if string_field(action, "textIndexUnit")? != "none" {
            let binding = string_field(action, "textLayoutBinding")?;
            if binding.is_empty()
                || !binding.contains("TextLayoutGeneration")
                || !text_layout_symbols_resolve(root)?
            {
                return fail("accessibility-text-layout-generation");
            }
        }
    }
    for item in array_field(&map, "evidence")? {
        resolve_platform_evidence(root, item)?;
    }
    Ok(())
}

fn text_layout_symbols_resolve(root: &Path) -> Result<bool, TraceabilityError> {
    let substrate_path = root
        .join(QUALIFICATION_DIRECTORY)
        .join("contracts/oxyflut-substrate.rs");
    let public_path = root
        .join(QUALIFICATION_DIRECTORY)
        .join("contracts/oxyflut-public.rs");
    let substrate = read_text(&substrate_path)?;
    let public = read_text(&public_path)?;
    Ok(
        symbol_resolves(&substrate_path, &substrate, "TextLayoutGeneration")?
            && symbol_resolves(&public_path, &public, "TextLayoutId")?,
    )
}
