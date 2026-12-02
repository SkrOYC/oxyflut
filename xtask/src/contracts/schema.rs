//! Local schema compilation, committed-instance discovery, and fixture-corpus validation.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use oxyflut_qualification::hash::{Sha256Digest, hash_file};
use oxyflut_qualification::schema::{SchemaError, SchemaRegistry, ValidationIssue};
use serde_json::{Value, json};
use thiserror::Error;

const DATA_MODELS_DIRECTORY: &str = "qualification/data-models";
const CONTRACTS_DIRECTORY: &str = "qualification/contracts";
const SCHEMA_SNAPSHOTS_DIRECTORY: &str = "qualification/schemas";
const FIXTURES_DIRECTORY: &str = "qualification/fixtures/contracts";
const SCHEMA_FILE_SUFFIX: &str = ".schema.json";
const INSTANCE_FILE_SUFFIX: &str = ".json";
const EXPECTED_FILE_SUFFIX: &str = ".expected.json";
const SEMANTIC_ROLE_REGISTRY_SCHEMA_IDENTITY: &str = "urn:oxyflut:schema:semantic-role-registry:1";
const SEMANTIC_ROLE_REGISTRY_SNAPSHOT_SCHEMA_IDENTITY: &str =
    "urn:oxyflut:schema:semantic-role-registry-snapshot:1";

/// Counts the offline schema work completed by one validation run.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct SchemaRunReport {
    pub(crate) schema_count: usize,
    pub(crate) instance_count: usize,
    pub(crate) fixture_count: usize,
}

/// Errors from the schema validation family.
#[derive(Debug, Error)]
pub(crate) enum ContractSchemaError {
    #[error("local schema registry failed")]
    Registry(#[source] SchemaError),
    #[error("committed contract instance failed schema processing")]
    Instance {
        path: PathBuf,
        #[source]
        source: SchemaError,
    },
    #[error("fixture schema failed schema processing")]
    FixtureSchema {
        path: PathBuf,
        #[source]
        source: SchemaError,
    },
    #[error("could not read local contract input")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("could not parse local contract input")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("contract instance does not declare a local schema")]
    MissingSchema { path: PathBuf },
    #[error("contract instance declares a remote schema")]
    RemoteSchema { path: PathBuf },
    #[error("fixture corpus does not meet its declared result")]
    Fixture { path: PathBuf },
    #[error("semantic-role registry violates role ordering or uniqueness")]
    SemanticRoleCrossItem { path: PathBuf },
    #[error("migration fixture does not preserve its source binding")]
    MigrationFixture,
}

/// The validation family and path that should appear in a content-free command summary.
pub(crate) enum ContractSchemaFailure {
    /// The local schema registry did not compile.
    Compilation,
    /// A committed contract instance did not validate.
    Instances(PathBuf),
    /// A fixture or migration fixture did not validate.
    Fixtures(PathBuf),
}

impl ContractSchemaError {
    /// Returns the command-summary family for this schema error.
    #[must_use]
    pub(crate) fn failure_family(&self, root: &Path) -> ContractSchemaFailure {
        let fixture_root = root.join(FIXTURES_DIRECTORY);
        match self {
            Self::Registry(_) => ContractSchemaFailure::Compilation,
            Self::Instance { path, .. }
            | Self::MissingSchema { path }
            | Self::RemoteSchema { path } => ContractSchemaFailure::Instances(path.clone()),
            Self::FixtureSchema { path, .. } | Self::Fixture { path } => {
                ContractSchemaFailure::Fixtures(path.clone())
            }
            Self::SemanticRoleCrossItem { path } if path.starts_with(&fixture_root) => {
                ContractSchemaFailure::Fixtures(path.clone())
            }
            Self::SemanticRoleCrossItem { path } => ContractSchemaFailure::Instances(path.clone()),
            Self::MigrationFixture => {
                ContractSchemaFailure::Fixtures(fixture_root.join("migration"))
            }
            Self::Io { path, .. } | Self::Json { path, .. } if path.starts_with(&fixture_root) => {
                ContractSchemaFailure::Fixtures(path.clone())
            }
            Self::Io { path, .. } | Self::Json { path, .. } => {
                ContractSchemaFailure::Instances(path.clone())
            }
        }
    }
}

/// Compiles all local schemas, validates every committed instance, and runs the fixture corpus.
///
/// # Errors
///
/// Returns an error for invalid local inputs, schema violations, or fixture expectation drift.
#[cfg(test)]
pub(crate) fn validate_workspace(root: &Path) -> Result<SchemaRunReport, ContractSchemaError> {
    let registry = compile_workspace(root)?;
    validate_compiled_workspace(root, &registry)
}

/// Compiles the local schema registry before validating any instance or fixture.
///
/// # Errors
///
/// Returns an error only when the local schema registry cannot be compiled.
pub(crate) fn compile_workspace(root: &Path) -> Result<SchemaRegistry, ContractSchemaError> {
    SchemaRegistry::from_directories(&[
        root.join(DATA_MODELS_DIRECTORY),
        root.join(SCHEMA_SNAPSHOTS_DIRECTORY),
    ])
    .map_err(ContractSchemaError::Registry)
}

/// Validates committed instances and fixtures against a compiled local registry.
///
/// # Errors
///
/// Returns an error when a committed instance, fixture, or migration fixture fails validation.
pub(crate) fn validate_compiled_workspace(
    root: &Path,
    registry: &SchemaRegistry,
) -> Result<SchemaRunReport, ContractSchemaError> {
    let instances = discover_contract_instances(root, registry)?;
    for instance in &instances {
        registry
            .validate(&instance.schema_identity, &instance.value)
            .map_err(|source| ContractSchemaError::Instance {
                path: instance.path.clone(),
                source,
            })?;
        validate_semantic_role_cross_item_rules(
            &instance.schema_identity,
            &instance.value,
            &instance.path,
        )?;
    }
    let fixture_count = run_fixture_corpus(root, registry)?;
    validate_migration_fixture(root)?;

    Ok(SchemaRunReport {
        schema_count: registry.identities().len(),
        instance_count: instances.len(),
        fixture_count,
    })
}

fn discover_contract_instances(
    root: &Path,
    registry: &SchemaRegistry,
) -> Result<Vec<ContractInstance>, ContractSchemaError> {
    let directory = root.join(CONTRACTS_DIRECTORY);
    let entries = sorted_files(&directory, INSTANCE_FILE_SUFFIX)?;
    let mut instances = Vec::with_capacity(entries.len());

    for path in entries {
        let value = read_json(&path)?;
        let schema_reference = value
            .get("$schema")
            .and_then(Value::as_str)
            .ok_or_else(|| ContractSchemaError::MissingSchema { path: path.clone() })?;
        let schema_identity = resolve_schema_reference(root, &path, schema_reference, registry)?;
        instances.push(ContractInstance {
            path,
            schema_identity,
            value,
        });
    }

    Ok(instances)
}

fn resolve_schema_reference(
    root: &Path,
    instance_path: &Path,
    reference: &str,
    registry: &SchemaRegistry,
) -> Result<String, ContractSchemaError> {
    if is_remote_reference(reference) {
        return Err(ContractSchemaError::RemoteSchema {
            path: instance_path.to_path_buf(),
        });
    }
    if reference.starts_with("urn:") {
        return registry
            .require_current_identity(reference)
            .map(str::to_owned)
            .map_err(|source| ContractSchemaError::Instance {
                path: instance_path.to_path_buf(),
                source,
            });
    }

    let Some(parent) = instance_path.parent() else {
        return Err(ContractSchemaError::MissingSchema {
            path: instance_path.to_path_buf(),
        });
    };
    let declared_path = parent.join(reference);
    let schema_path =
        fs::canonicalize(&declared_path).map_err(|source| ContractSchemaError::Io {
            path: declared_path,
            source,
        })?;
    let root_schemas = [
        root.join(DATA_MODELS_DIRECTORY),
        root.join(SCHEMA_SNAPSHOTS_DIRECTORY),
    ]
    .into_iter()
    .map(fs::canonicalize)
    .collect::<Result<Vec<_>, _>>()
    .map_err(|source| ContractSchemaError::Io {
        path: root.to_path_buf(),
        source,
    })?;
    if !root_schemas
        .iter()
        .any(|directory| schema_path.starts_with(directory))
    {
        return Err(ContractSchemaError::RemoteSchema {
            path: instance_path.to_path_buf(),
        });
    }

    registry
        .identity_for_path(&schema_path)
        .map(str::to_owned)
        .map_err(|source| ContractSchemaError::Instance {
            path: instance_path.to_path_buf(),
            source,
        })
}

fn run_fixture_corpus(
    root: &Path,
    registry: &SchemaRegistry,
) -> Result<usize, ContractSchemaError> {
    let fixture_root = root.join(FIXTURES_DIRECTORY);
    let entries = fs::read_dir(&fixture_root).map_err(|source| ContractSchemaError::Io {
        path: fixture_root.clone(),
        source,
    })?;
    let mut directories = entries
        .collect::<Result<Vec<_>, io::Error>>()
        .map_err(|source| ContractSchemaError::Io {
            path: fixture_root.clone(),
            source,
        })?
        .into_iter()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .collect::<Vec<_>>();
    directories.sort_by_key(|entry| entry.file_name());

    let schema_directories = directories
        .iter()
        .filter_map(|directory| {
            let name = directory.file_name().to_string_lossy().into_owned();
            (!is_non_schema_fixture_directory(&name)).then_some(name)
        })
        .collect::<BTreeSet<_>>();
    let expected_directories = fixture_schema_directories(root)?;
    if schema_directories != expected_directories {
        return Err(ContractSchemaError::FixtureSchema {
            path: fixture_root,
            source: SchemaError::Compilation,
        });
    }

    let mut fixture_count = 0;
    for directory in directories {
        let schema_name = directory.file_name().to_string_lossy().into_owned();
        if is_non_schema_fixture_directory(&schema_name) {
            continue;
        }
        let schema_identity = fixture_schema_identity(root, registry, &schema_name)?;
        fixture_count += validate_fixture_directory(&directory.path(), &schema_identity, registry)?;
    }

    validate_supersession_fixture(&fixture_root, registry)?;
    Ok(fixture_count)
}

fn is_non_schema_fixture_directory(name: &str) -> bool {
    matches!(name, "migration" | "readiness" | "traceability")
}

fn fixture_schema_directories(root: &Path) -> Result<BTreeSet<String>, ContractSchemaError> {
    let mut directories = sorted_files(&root.join(DATA_MODELS_DIRECTORY), SCHEMA_FILE_SUFFIX)?
        .into_iter()
        .filter_map(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_suffix(SCHEMA_FILE_SUFFIX))
                .map(str::to_owned)
        })
        .collect::<BTreeSet<_>>();
    directories.insert("validation-keywords".to_owned());
    Ok(directories)
}

fn fixture_schema_identity(
    root: &Path,
    registry: &SchemaRegistry,
    schema_name: &str,
) -> Result<String, ContractSchemaError> {
    let schema_path = if schema_name == "validation-keywords" {
        root.join(SCHEMA_SNAPSHOTS_DIRECTORY)
            .join(format!("{schema_name}{SCHEMA_FILE_SUFFIX}"))
    } else {
        root.join(DATA_MODELS_DIRECTORY)
            .join(format!("{schema_name}{SCHEMA_FILE_SUFFIX}"))
    };
    registry
        .identity_for_path(&schema_path)
        .map(str::to_owned)
        .map_err(|source| ContractSchemaError::FixtureSchema {
            path: schema_path,
            source,
        })
}

fn validate_fixture_directory(
    directory: &Path,
    schema_identity: &str,
    registry: &SchemaRegistry,
) -> Result<usize, ContractSchemaError> {
    let mut fixture_count = 0;
    for kind in ["valid", "invalid"] {
        let kind_directory = directory.join(kind);
        let files = sorted_files(&kind_directory, INSTANCE_FILE_SUFFIX)?;
        for path in files {
            if path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(EXPECTED_FILE_SUFFIX))
            {
                continue;
            }
            let value = read_json(&path)?;
            if kind == "valid" {
                registry
                    .validate(schema_identity, &value)
                    .map_err(|_| ContractSchemaError::Fixture { path: path.clone() })?;
                validate_semantic_role_cross_item_rules(schema_identity, &value, &path)?;
            } else {
                validate_invalid_fixture(&path, schema_identity, &value, registry)?;
            }
            fixture_count += 1;
        }
    }
    Ok(fixture_count)
}

fn validate_invalid_fixture(
    path: &Path,
    schema_identity: &str,
    value: &Value,
    registry: &SchemaRegistry,
) -> Result<(), ContractSchemaError> {
    let expected_path = expected_sidecar_path(path)?;
    let expected = read_json(&expected_path)?;
    let expected_kind = expected
        .get("kind")
        .and_then(Value::as_str)
        .ok_or_else(|| ContractSchemaError::Fixture {
            path: expected_path.clone(),
        })?;

    if expected_kind == "superseded-identity" {
        let identity = value
            .get("$schema")
            .and_then(Value::as_str)
            .ok_or_else(|| ContractSchemaError::Fixture {
                path: path.to_path_buf(),
            })?;
        let current = expected
            .get("supersededBy")
            .and_then(Value::as_str)
            .ok_or_else(|| ContractSchemaError::Fixture {
                path: expected_path.clone(),
            })?;
        match registry.require_current_identity(identity) {
            Err(SchemaError::SupersededIdentity { superseded_by, .. })
                if superseded_by == current =>
            {
                return Ok(());
            }
            _ => {
                return Err(ContractSchemaError::Fixture {
                    path: path.to_path_buf(),
                });
            }
        }
    }

    let expected_errors = expected_errors(&expected, &expected_path)?;
    match registry.validate(schema_identity, value) {
        Err(SchemaError::Validation { issues, .. })
            if error_locations_match(&expected_errors, &issues) =>
        {
            Ok(())
        }
        _ => Err(ContractSchemaError::Fixture {
            path: path.to_path_buf(),
        }),
    }
}

fn expected_sidecar_path(path: &Path) -> Result<PathBuf, ContractSchemaError> {
    let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
        return Err(ContractSchemaError::Fixture {
            path: path.to_path_buf(),
        });
    };
    Ok(path.with_file_name(format!("{stem}{EXPECTED_FILE_SUFFIX}")))
}

fn expected_errors(
    expected: &Value,
    path: &Path,
) -> Result<Vec<FixtureErrorLocation>, ContractSchemaError> {
    let Some(errors) = expected.get("errorPaths").and_then(Value::as_array) else {
        return Err(ContractSchemaError::Fixture {
            path: path.to_path_buf(),
        });
    };

    let mut locations = errors
        .iter()
        .map(|error| {
            let instance_path = error
                .get("instancePath")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| ContractSchemaError::Fixture {
                    path: path.to_path_buf(),
                })?;
            let keyword = error
                .get("keyword")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| ContractSchemaError::Fixture {
                    path: path.to_path_buf(),
                })?;
            Ok(FixtureErrorLocation {
                instance_path,
                keyword,
            })
        })
        .collect::<Result<Vec<_>, ContractSchemaError>>()?;
    locations.sort_unstable();
    Ok(locations)
}

fn error_locations_match(expected: &[FixtureErrorLocation], actual: &[ValidationIssue]) -> bool {
    let mut actual_locations = actual
        .iter()
        .map(|issue| FixtureErrorLocation {
            instance_path: issue.instance_path.clone(),
            keyword: issue.keyword.clone(),
        })
        .collect::<Vec<_>>();
    actual_locations.sort_unstable();
    expected == actual_locations
}

fn validate_semantic_role_cross_item_rules(
    schema_identity: &str,
    value: &Value,
    path: &Path,
) -> Result<(), ContractSchemaError> {
    if is_semantic_role_schema(schema_identity) && !semantic_role_cross_item_rules_hold(value) {
        return Err(ContractSchemaError::SemanticRoleCrossItem {
            path: path.to_path_buf(),
        });
    }
    Ok(())
}

fn is_semantic_role_schema(identity: &str) -> bool {
    identity == SEMANTIC_ROLE_REGISTRY_SCHEMA_IDENTITY
        || identity == SEMANTIC_ROLE_REGISTRY_SNAPSHOT_SCHEMA_IDENTITY
}

fn semantic_role_cross_item_rules_hold(value: &Value) -> bool {
    let Some(roles) = value.get("roles").and_then(Value::as_array) else {
        return false;
    };
    let mut previous_name: Option<&str> = None;
    let mut codes = BTreeSet::new();
    for role in roles {
        let Some(name) = role.get("name").and_then(Value::as_str) else {
            return false;
        };
        let Some(code) = role.get("code").and_then(Value::as_u64) else {
            return false;
        };
        if previous_name.is_some_and(|previous| previous >= name) || !codes.insert(code) {
            return false;
        }
        previous_name = Some(name);
    }
    true
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
struct FixtureErrorLocation {
    instance_path: String,
    keyword: String,
}

fn validate_supersession_fixture(
    fixture_root: &Path,
    registry: &SchemaRegistry,
) -> Result<(), ContractSchemaError> {
    let path = fixture_root.join("supersession.json");
    let fixture = read_json(&path)?;
    let Some(schemas) = fixture.get("schemas").and_then(Value::as_array) else {
        return Err(ContractSchemaError::Fixture { path });
    };
    for schema in schemas {
        let Some(old_identity) = schema.get("superseded").and_then(Value::as_str) else {
            return Err(ContractSchemaError::Fixture { path: path.clone() });
        };
        let Some(current_identity) = schema.get("current").and_then(Value::as_str) else {
            return Err(ContractSchemaError::Fixture { path: path.clone() });
        };
        match registry.require_current_identity(old_identity) {
            Err(SchemaError::SupersededIdentity { superseded_by, .. })
                if superseded_by == current_identity => {}
            _ => return Err(ContractSchemaError::Fixture { path: path.clone() }),
        }
    }
    Ok(())
}

fn validate_migration_fixture(root: &Path) -> Result<(), ContractSchemaError> {
    let directory = root.join(FIXTURES_DIRECTORY).join("migration");
    let source_path = directory.join("source.json");
    let expected_digest =
        fs::read_to_string(directory.join("source.sha256")).map_err(|source| {
            ContractSchemaError::Io {
                path: directory.join("source.sha256"),
                source,
            }
        })?;
    let expected_digest: Sha256Digest = expected_digest
        .trim()
        .parse()
        .map_err(|_| ContractSchemaError::MigrationFixture)?;
    let before = hash_file(&source_path).map_err(|source| ContractSchemaError::Io {
        path: source_path.clone(),
        source,
    })?;
    let derived_path = directory.join("derived.json");
    let derived = read_json(&derived_path)?;
    let declared_digest: Sha256Digest = derived
        .pointer("/derivedFrom/sha256")
        .and_then(Value::as_str)
        .ok_or(ContractSchemaError::MigrationFixture)?
        .parse()
        .map_err(|_| ContractSchemaError::MigrationFixture)?;
    let after = hash_file(&source_path).map_err(|source| ContractSchemaError::Io {
        path: source_path,
        source,
    })?;
    if before == expected_digest && after == expected_digest && declared_digest == expected_digest {
        validate_qualification_lock_v6_to_v7_migration_fixture(root)?;
        Ok(())
    } else {
        Err(ContractSchemaError::MigrationFixture)
    }
}

fn validate_qualification_lock_v6_to_v7_migration_fixture(
    root: &Path,
) -> Result<(), ContractSchemaError> {
    let directory = root.join(FIXTURES_DIRECTORY).join("migration");
    let input_path = directory.join("qualification-lock-v6-to-v7.input.json");
    let expected_path = directory.join("qualification-lock-v6-to-v7.expected.json");
    let digest_path = directory.join("qualification-lock-v6-to-v7.input.sha256");
    let recorded = fs::read_to_string(&digest_path).map_err(|source| ContractSchemaError::Io {
        path: digest_path.clone(),
        source,
    })?;
    let recorded: Sha256Digest = recorded
        .trim()
        .parse()
        .map_err(|_| ContractSchemaError::MigrationFixture)?;
    let input_bytes = fs::read(&input_path).map_err(|source| ContractSchemaError::Io {
        path: input_path.clone(),
        source,
    })?;
    let input_digest =
        oxyflut_qualification::hash::hash_reader(input_bytes.as_slice()).map_err(|source| {
            ContractSchemaError::Io {
                path: input_path.clone(),
                source,
            }
        })?;
    if input_digest != recorded {
        return Err(ContractSchemaError::MigrationFixture);
    }
    let input: Value =
        serde_json::from_slice(&input_bytes).map_err(|source| ContractSchemaError::Json {
            path: input_path.clone(),
            source,
        })?;
    let derived =
        migrate_qualification_lock_v6_to_v7(&input).ok_or(ContractSchemaError::MigrationFixture)?;
    let derived_bytes = format!(
        "{}\n",
        serde_json::to_string_pretty(&derived).map_err(|source| {
            ContractSchemaError::Json {
                path: expected_path.clone(),
                source,
            }
        })?
    )
    .into_bytes();
    let expected_bytes = fs::read(&expected_path).map_err(|source| ContractSchemaError::Io {
        path: expected_path.clone(),
        source,
    })?;
    if derived_bytes != expected_bytes {
        return Err(ContractSchemaError::MigrationFixture);
    }
    let registry = compile_workspace(root)?;
    registry
        .validate("urn:oxyflut:schema:qualification-lock:7", &derived)
        .map_err(|_| ContractSchemaError::MigrationFixture)
}

fn migrate_qualification_lock_v6_to_v7(input: &Value) -> Option<Value> {
    let mut output = input.clone();
    let root = output.as_object_mut()?;
    if root.get("schemaVersion")?.as_str()? != "6.0.0" {
        return None;
    }
    root.remove("candidateImplementationReady")?;
    root.remove("measurementReady")?;
    root.insert("schemaVersion".to_owned(), json!("7.0.0"));
    root.insert(
        "qualificationSequence".to_owned(),
        json!({
            "candidateOrder": ["integrated", "focused"],
            "enteredCandidates": [],
            "environmentOrder": ["wayland", "x11", "macos", "windows"]
        }),
    );
    let environments = root.get_mut("referenceEnvironments")?.as_object_mut()?;
    for environment in environments.values_mut() {
        let environment = environment.as_object_mut()?;
        environment.insert("candidateImplementationReady".to_owned(), json!(false));
        environment.insert("measurementReady".to_owned(), json!(false));
        environment.insert(
            "projection".to_owned(),
            json!({"path": null, "sha256": null}),
        );
        environment.insert(
            "inventory".to_owned(),
            json!({"path": null, "sha256": null}),
        );
    }
    let policy = root.get_mut("measurementPolicy")?.as_object_mut()?;
    for field in [
        "layoutVisitCorpus",
        "layoutQualificationRecordSchema",
        "layoutPrequalificationRunSchema",
        "layoutPrequalificationSuiteSchema",
        "layoutVisitCountingRules",
        "layoutPrequalificationIdentities",
    ] {
        policy.insert(field.to_owned(), Value::Null);
    }
    for field in ["preImplementationKnownUnknowns", "gatingKnownUnknowns"] {
        let values = root.get_mut(field)?.as_array_mut()?;
        let has_versions = values
            .iter()
            .any(|value| value.as_str() == Some("minimum-platform-and-protocol-versions"));
        let has_hardware = values
            .iter()
            .any(|value| value.as_str() == Some("hardware-gpu-driver-and-system-package-locks"));
        values.retain(|value| {
            !matches!(
                value.as_str(),
                Some("minimum-platform-and-protocol-versions")
                    | Some("hardware-gpu-driver-and-system-package-locks")
            )
        });
        if has_versions {
            append_environment_known_unknowns(values, "minimum-platform-and-protocol-versions");
        }
        if has_hardware {
            append_environment_known_unknowns(
                values,
                "hardware-gpu-driver-and-system-package-locks",
            );
        }
        values.push(json!("layout-prequalification-identities"));
        let mut strings = values
            .iter()
            .map(|value| value.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()?;
        strings.sort_unstable();
        strings.dedup();
        *values = strings.into_iter().map(|value| json!(value)).collect();
    }
    Some(output)
}

fn append_environment_known_unknowns(values: &mut Vec<Value>, suffix: &str) {
    for environment in ["wayland", "x11", "macos", "windows"] {
        values.push(json!(format!("{environment}-{suffix}")));
    }
}

fn sorted_files(directory: &Path, suffix: &str) -> Result<Vec<PathBuf>, ContractSchemaError> {
    let entries = fs::read_dir(directory).map_err(|source| ContractSchemaError::Io {
        path: directory.to_path_buf(),
        source,
    })?;
    let entries = entries
        .collect::<Result<Vec<_>, io::Error>>()
        .map_err(|source| ContractSchemaError::Io {
            path: directory.to_path_buf(),
            source,
        })?;
    let mut paths = Vec::new();
    for entry in entries {
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|source| ContractSchemaError::Io {
                path: path.clone(),
                source,
            })?;
        let file_name = path.file_name().and_then(|name| name.to_str());
        if file_type.is_file() && file_name.is_some_and(|name| name.ends_with(suffix)) {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

fn read_json(path: &Path) -> Result<Value, ContractSchemaError> {
    let bytes = fs::read(path).map_err(|source| ContractSchemaError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|source| ContractSchemaError::Json {
        path: path.to_path_buf(),
        source,
    })
}

fn is_remote_reference(reference: &str) -> bool {
    reference.starts_with('/')
        || reference.starts_with("http:")
        || reference.starts_with("https:")
        || reference.starts_with("file:")
        || reference.contains('\\')
}

struct ContractInstance {
    #[allow(dead_code, reason = "Instance paths become diagnostics in OXY-A003.")]
    path: PathBuf,
    schema_identity: String,
    value: Value,
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::fs;
    use std::path::{Path, PathBuf};

    use oxyflut_qualification::hash::{Sha256Digest, hash_file};
    use oxyflut_qualification::schema::{SchemaError, SchemaRegistry, ValidationIssue};
    use serde_json::{Value, json};

    use super::{
        FIXTURES_DIRECTORY, FixtureErrorLocation, compile_workspace, discover_contract_instances,
        error_locations_match, read_json, semantic_role_cross_item_rules_hold,
        validate_semantic_role_cross_item_rules, validate_workspace,
    };

    const PHASE_V1_SCHEMA: &str = "urn:oxyflut:schema:specification-phase:1";
    const PHASE_V2_SCHEMA: &str = "urn:oxyflut:schema:specification-phase:2";

    #[test]
    fn schema_compiles_committed_contract_instances_and_fixture_corpus()
    -> Result<(), Box<dyn Error>> {
        let report = validate_workspace(&workspace_root()?)?;
        assert_eq!(report.schema_count, 20);
        assert_eq!(report.instance_count, 6);
        assert!(report.fixture_count >= 80);
        Ok(())
    }

    #[test]
    fn discover_contract_instances_resolves_self_declared_raw_measurement_urn()
    -> Result<(), Box<dyn Error>> {
        let workspace = workspace_root()?;
        let registry = compile_workspace(&workspace)?;
        let temporary_root = std::env::temp_dir().join(format!(
            "oxyflut-schema-discovery-test-{}",
            std::process::id()
        ));
        let contracts = temporary_root.join("qualification/contracts");
        fs::create_dir_all(&contracts)?;
        let instance_path = contracts.join("raw-measurement.json");
        let measurement = read_json(
            &workspace.join("qualification/fixtures/contracts/raw-measurement/valid/minimal.json"),
        )?;
        fs::write(&instance_path, serde_json::to_vec_pretty(&measurement)?)?;

        let instances = discover_contract_instances(&temporary_root, &registry)?;
        assert_eq!(instances.len(), 1);
        assert_eq!(
            instances[0].schema_identity.as_str(),
            "urn:oxyflut:schema:raw-measurement:2"
        );
        registry.validate(&instances[0].schema_identity, &instances[0].value)?;

        fs::remove_file(&instance_path)?;
        fs::remove_dir(&contracts)?;
        fs::remove_dir(temporary_root.join("qualification"))?;
        fs::remove_dir(&temporary_root)?;
        Ok(())
    }

    #[test]
    fn specification_phase_v1_migrates_to_v2() -> Result<(), Box<dyn Error>> {
        let root = workspace_root()?;
        let migration = root
            .join(FIXTURES_DIRECTORY)
            .join("specification-phase/migration");
        let source_path = migration.join("source.json");
        let source_digest: Sha256Digest = fs::read_to_string(migration.join("source.sha256"))?
            .trim()
            .parse()?;
        assert_eq!(hash_file(&source_path)?, source_digest);

        let source = read_json(&source_path)?;
        let historical = SchemaRegistry::from_directories(std::slice::from_ref(&migration))?;
        let current = compile_workspace(&root)?;
        historical.validate(PHASE_V1_SCHEMA, &source)?;
        assert!(matches!(
            current.validate(PHASE_V1_SCHEMA, &source),
            Err(SchemaError::SupersededIdentity { superseded_by, .. })
                if superseded_by == PHASE_V2_SCHEMA
        ));

        let mut derived = source.clone();
        derived["schemaVersion"] = json!("2.0.0");
        assert!(matches!(
            current.validate(PHASE_V2_SCHEMA, &derived),
            Err(SchemaError::Validation { issues, .. })
                if error_locations_match(
                    &[FixtureErrorLocation {
                        instance_path: "/permittedStage4Scopes".to_owned(),
                        keyword: "const".to_owned(),
                    }],
                    &issues,
                )
        ));

        derived["permittedStage4Scopes"] = json!(["qualification", "shared-runtime"]);
        current.validate(PHASE_V2_SCHEMA, &derived)?;
        assert!(matches!(
            historical.validate(PHASE_V1_SCHEMA, &derived),
            Err(SchemaError::Validation { .. })
        ));
        Ok(())
    }

    #[test]
    fn specification_phase_v2_validates_typed_promotion_evidence_identities()
    -> Result<(), Box<dyn Error>> {
        let root = workspace_root()?;
        let phase = read_json(
            &root
                .join(FIXTURES_DIRECTORY)
                .join("specification-phase/valid/typed-promotion-evidence.json"),
        )?;
        let current = compile_workspace(&root)?;
        assert_eq!(
            phase.get("schemaVersion").and_then(Value::as_str),
            Some("2.1.0")
        );
        current.validate(PHASE_V2_SCHEMA, &phase)?;

        // Forward-typed: a well-formed but unknown artifact schema URN is intentionally accepted.
        let mut unknown_identity = phase.clone();
        *unknown_identity
            .pointer_mut("/promotionEvidence/finalContractSet/schema")
            .ok_or("typed promotion schema field must exist")? =
            json!("urn:oxyflut:schema:unknown-promotion-artifact:1");
        current.validate(PHASE_V2_SCHEMA, &unknown_identity)?;

        for field in [
            "layoutQualification",
            "finalContractSet",
            "targetMatrix",
            "losingCandidateRemoval",
            "billOfMaterials",
        ] {
            // A generic {path, sha256} reference alone must fail under minor version 2.1.0.
            let mut generic = phase.clone();
            let entry = generic
                .pointer_mut(&format!("/promotionEvidence/{field}"))
                .and_then(Value::as_object_mut)
                .ok_or("typed promotion evidence entry must be an object")?;
            entry.remove("schema");
            entry.remove("schemaVersion");
            assert!(
                matches!(
                    current.validate(PHASE_V2_SCHEMA, &generic),
                    Err(SchemaError::Validation { .. })
                ),
                "generic reference must fail for {field} under 2.1.0"
            );
        }

        for (pointer, replacement, mode) in [
            (
                "/promotionEvidence/finalContractSet/schema",
                json!("https://example.com/final-contract-set.schema.json"),
                "malformed schema URI",
            ),
            (
                "/promotionEvidence/finalContractSet/schema",
                json!("urn:oxyflut:schema:Final-Contract-Set:1"),
                "wrong-shaped schema URI",
            ),
            (
                "/promotionEvidence/finalContractSet/schemaVersion",
                json!("1.0"),
                "malformed schemaVersion",
            ),
        ] {
            let mut incorrect = phase.clone();
            *incorrect
                .pointer_mut(pointer)
                .ok_or("typed promotion evidence field must exist")? = replacement;
            assert!(
                matches!(
                    current.validate(PHASE_V2_SCHEMA, &incorrect),
                    Err(SchemaError::Validation { .. })
                ),
                "{mode} must fail validation"
            );
        }

        for removed in ["schema", "schemaVersion"] {
            let mut missing = phase.clone();
            missing
                .pointer_mut("/promotionEvidence/targetMatrix")
                .and_then(Value::as_object_mut)
                .ok_or("typed promotion evidence entry must be an object")?
                .remove(removed);
            assert!(
                matches!(
                    current.validate(PHASE_V2_SCHEMA, &missing),
                    Err(SchemaError::Validation { .. })
                ),
                "missing {removed} must fail validation"
            );
        }

        let mut extra = phase.clone();
        extra
            .pointer_mut("/promotionEvidence/billOfMaterials")
            .and_then(Value::as_object_mut)
            .ok_or("typed promotion evidence entry must be an object")?
            .insert("unexpected".to_owned(), json!(true));
        assert!(matches!(
            current.validate(PHASE_V2_SCHEMA, &extra),
            Err(SchemaError::Validation { .. })
        ));

        // Legacy 2.0.0 production-3b records retain generic references for compatibility.
        let mut legacy = phase.clone();
        *legacy
            .pointer_mut("/schemaVersion")
            .ok_or("phase record must declare schemaVersion")? = json!("2.0.0");
        for field in [
            "layoutQualification",
            "finalContractSet",
            "targetMatrix",
            "losingCandidateRemoval",
            "billOfMaterials",
        ] {
            let entry = legacy
                .pointer_mut(&format!("/promotionEvidence/{field}"))
                .and_then(Value::as_object_mut)
                .ok_or("typed promotion evidence entry must be an object")?;
            entry.remove("schema");
            entry.remove("schemaVersion");
        }
        current.validate(PHASE_V2_SCHEMA, &legacy)?;
        Ok(())
    }

    #[test]
    fn specification_phase_v2_retains_production_scopes() -> Result<(), Box<dyn Error>> {
        let root = workspace_root()?;
        let mut phase = read_json(
            &root
                .join(FIXTURES_DIRECTORY)
                .join("readiness/production-3b/production-3b-phase.json"),
        )?;
        let current = compile_workspace(&root)?;
        current.validate(PHASE_V2_SCHEMA, &phase)?;

        phase["permittedStage4Scopes"] = json!(["qualification", "production", "shared-runtime"]);
        assert!(matches!(
            current.validate(PHASE_V2_SCHEMA, &phase),
            Err(SchemaError::Validation { issues, .. })
                if error_locations_match(
                    &[FixtureErrorLocation {
                        instance_path: "/permittedStage4Scopes/2".to_owned(),
                        keyword: "enum".to_owned(),
                    }],
                    &issues,
                )
        ));
        Ok(())
    }

    #[test]
    fn semantic_role_cross_item_rules_require_sorted_unique_names_and_codes() {
        assert!(semantic_role_cross_item_rules_hold(&json!({
            "roles": [
                { "name": "alpha", "code": 0 },
                { "name": "beta", "code": 1 }
            ]
        })));
        let unsorted = json!({
            "roles": [
                { "name": "beta", "code": 0 },
                { "name": "alpha", "code": 1 }
            ]
        });
        assert!(!semantic_role_cross_item_rules_hold(&unsorted));
        for identity in [
            super::SEMANTIC_ROLE_REGISTRY_SCHEMA_IDENTITY,
            super::SEMANTIC_ROLE_REGISTRY_SNAPSHOT_SCHEMA_IDENTITY,
        ] {
            assert!(matches!(
                validate_semantic_role_cross_item_rules(
                    identity,
                    &unsorted,
                    Path::new("semantic-role-registry.json"),
                ),
                Err(super::ContractSchemaError::SemanticRoleCrossItem { .. })
            ));
        }
        assert!(
            validate_semantic_role_cross_item_rules(
                "urn:oxyflut:schema:raw-measurement:2",
                &unsorted,
                Path::new("raw-measurement.json"),
            )
            .is_ok()
        );
        assert!(!semantic_role_cross_item_rules_hold(&json!({
            "roles": [
                { "name": "alpha", "code": 0 },
                { "name": "alpha", "code": 1 }
            ]
        })));
        assert!(!semantic_role_cross_item_rules_hold(&json!({
            "roles": [
                { "name": "alpha", "code": 0 },
                { "name": "beta", "code": 0 }
            ]
        })));
    }

    #[test]
    fn fixture_errors_require_an_exact_path_and_keyword_multiset() {
        let expected = vec![FixtureErrorLocation {
            instance_path: "/gate/status".to_owned(),
            keyword: "enum".to_owned(),
        }];
        let matching = vec![ValidationIssue {
            instance_path: "/gate/status".to_owned(),
            schema_path: "/$defs/gate/status/enum".to_owned(),
            keyword: "enum".to_owned(),
        }];
        assert!(error_locations_match(&expected, &matching));

        let extra = vec![
            matching[0].clone(),
            ValidationIssue {
                instance_path: "".to_owned(),
                schema_path: "/required".to_owned(),
                keyword: "required".to_owned(),
            },
        ];
        assert!(!error_locations_match(&expected, &extra));

        let different_keyword = vec![ValidationIssue {
            instance_path: "/gate/status".to_owned(),
            schema_path: "/$defs/gate/status/const".to_owned(),
            keyword: "const".to_owned(),
        }];
        assert!(!error_locations_match(&expected, &different_keyword));
    }

    fn workspace_root() -> Result<PathBuf, Box<dyn Error>> {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| "xtask must remain directly below the workspace root".into())
    }
}
