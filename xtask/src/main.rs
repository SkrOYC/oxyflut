//! Command dispatcher for qualification-only repository tooling.

use std::ffi::OsString;
use std::process::ExitCode;

mod commands;
mod contracts;
mod evidence;
mod toolchain;

/// Runs one qualification command.
fn main() -> ExitCode {
    let outcome = match command_arguments() {
        Ok(arguments) => match dispatch(&arguments) {
            Ok(invocation) => execute(invocation),
            Err(error) => CommandOutcome::failed(error),
        },
        Err(error) => CommandOutcome::failed(error),
    };

    if let Some(diagnostic) = outcome.diagnostic() {
        eprintln!("{diagnostic}");
    }

    outcome.exit_code()
}

fn command_arguments() -> Result<Vec<String>, CommandError> {
    command_arguments_from(std::env::args_os().skip(1))
}

fn command_arguments_from(
    arguments: impl IntoIterator<Item = OsString>,
) -> Result<Vec<String>, CommandError> {
    arguments
        .into_iter()
        .map(|argument| {
            argument
                .into_string()
                .map_err(|_| CommandError::InvalidCommand)
        })
        .collect()
}

/// Selects a registered qualification command placeholder.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CommandRoute {
    /// The contracts-validation command.
    Contracts,
    /// The evidence-verification command.
    Evidence,
    /// The external-contract validation command.
    ExternalContracts,
    /// The baseline-validation command.
    Baseline,
    /// The raw-measurement validation command.
    Measurement,
    /// The reference-environment inspection command.
    Environment,
    /// The qualification-lock status command.
    Lock,
    /// The candidate-build command.
    Candidate,
    /// The candidate-probe command.
    Probe,
    /// The candidate-qualification command.
    Qualify,
}

/// Couples a recognized command route with the arguments owned by its command module.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CommandInvocation<'arguments> {
    route: CommandRoute,
    arguments: &'arguments [String],
}

/// Classifies a command invocation and preserves its command-specific arguments.
fn dispatch(arguments: &[String]) -> Result<CommandInvocation<'_>, CommandError> {
    match arguments {
        [command, action, remaining @ ..] if command == "contracts" && action == "validate" => {
            Ok(CommandInvocation {
                route: CommandRoute::Contracts,
                arguments: remaining,
            })
        }
        [command, action, remaining @ ..] if command == "evidence" && action == "verify" => {
            Ok(CommandInvocation {
                route: CommandRoute::Evidence,
                arguments: remaining,
            })
        }
        [command, action, remaining @ ..]
            if command == "external-contracts" && action == "verify" =>
        {
            Ok(CommandInvocation {
                route: CommandRoute::ExternalContracts,
                arguments: remaining,
            })
        }
        [command, action, remaining @ ..] if command == "baseline" && action == "validate" => {
            Ok(CommandInvocation {
                route: CommandRoute::Baseline,
                arguments: remaining,
            })
        }
        [command, action, remaining @ ..] if command == "measurement" && action == "validate" => {
            Ok(CommandInvocation {
                route: CommandRoute::Measurement,
                arguments: remaining,
            })
        }
        [command, action, remaining @ ..] if command == "environment" && action == "inspect" => {
            Ok(CommandInvocation {
                route: CommandRoute::Environment,
                arguments: remaining,
            })
        }
        [command, action, remaining @ ..] if command == "lock" && action == "status" => {
            Ok(CommandInvocation {
                route: CommandRoute::Lock,
                arguments: remaining,
            })
        }
        [command, action, remaining @ ..] if command == "candidate" && action == "build" => {
            Ok(CommandInvocation {
                route: CommandRoute::Candidate,
                arguments: remaining,
            })
        }
        [command, remaining @ ..] if command == "probe" => Ok(CommandInvocation {
            route: CommandRoute::Probe,
            arguments: remaining,
        }),
        [command, remaining @ ..] if command == "qualify" => Ok(CommandInvocation {
            route: CommandRoute::Qualify,
            arguments: remaining,
        }),
        _ => Err(CommandError::InvalidCommand),
    }
}

/// Routes a recognized command and its arguments to the owning command module.
fn execute(invocation: CommandInvocation<'_>) -> CommandOutcome {
    match invocation.route {
        CommandRoute::Contracts => commands::contracts::run(invocation.arguments),
        CommandRoute::Evidence => commands::evidence::run(invocation.arguments),
        CommandRoute::ExternalContracts => commands::external_contracts::run(invocation.arguments),
        CommandRoute::Baseline => commands::baseline::run(invocation.arguments),
        CommandRoute::Measurement => commands::measurement::run(invocation.arguments),
        CommandRoute::Environment => commands::environment::run(invocation.arguments),
        CommandRoute::Lock => commands::lock::run(invocation.arguments),
        CommandRoute::Candidate => commands::candidate::run(invocation.arguments),
        CommandRoute::Probe => commands::probe::run(invocation.arguments),
        CommandRoute::Qualify => commands::qualify::run(invocation.arguments),
    }
}

/// Describes an exit outcome returned by a qualification command.
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum CommandOutcome {
    /// The command completed successfully.
    Success,
    /// The command failed validation or execution.
    Failed(CommandError),
    /// The lock was valid but the requested readiness gate remains open.
    ValidButOpen,
}

impl CommandOutcome {
    /// Creates a failed outcome from a command error.
    pub(crate) const fn failed(error: CommandError) -> Self {
        Self::Failed(error)
    }

    /// Creates a named unimplemented-command failure.
    pub(crate) const fn not_implemented(command: &'static str) -> Self {
        Self::failed(CommandError::NotImplemented { command })
    }

    /// Returns the process exit code required by the qualification command contract.
    fn exit_code(&self) -> ExitCode {
        match self {
            Self::Success => ExitCode::SUCCESS,
            Self::Failed(error) => error.exit_code(),
            Self::ValidButOpen => ExitCode::from(2),
        }
    }

    /// Returns a content-free failure diagnostic when one is available.
    const fn diagnostic(&self) -> Option<&CommandError> {
        match self {
            Self::Success => None,
            Self::Failed(error) => Some(error),
            Self::ValidButOpen => None,
        }
    }
}

/// Classifies invalid, validation, and execution failures from qualification commands.
#[derive(Debug, thiserror::Error, Eq, PartialEq)]
pub(crate) enum CommandError {
    /// The command name doesn't match the qualification command contract.
    #[error("invalid command")]
    InvalidCommand,
    /// The command has a registered placeholder but no implementation yet.
    #[error("not implemented: {command}")]
    NotImplemented {
        /// The content-free command name.
        command: &'static str,
    },
    /// Command arguments or their referenced input were invalid.
    #[error("invalid input: {code}")]
    InvalidInput {
        /// Stable content-free input failure code.
        code: &'static str,
    },
    /// Command validation completed but its inputs didn't meet the required contract.
    #[error("validation failed: {code}; {hint}")]
    ValidationFailed {
        /// Stable content-free validation failure code.
        code: &'static str,
        /// Stable command reproduction hint.
        hint: &'static str,
    },
    /// The command couldn't complete its local execution.
    #[error("execution failed: {code}; {hint}")]
    Execution {
        /// Stable content-free execution failure code.
        code: &'static str,
        /// Stable command reproduction hint.
        hint: &'static str,
    },
}

impl CommandError {
    /// Returns the failure exit code required by the qualification command contract.
    fn exit_code(&self) -> ExitCode {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::ffi::OsString;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::{Command, ExitCode};

    use serde::Deserialize;

    use super::{CommandError, CommandOutcome, CommandRoute, command_arguments_from, dispatch};
    use crate::contracts::readiness::{
        candidate_input_issues_for_environment, validate_documents, validate_workspace,
    };

    const WORKSPACE_MEMBERS: &[&str] = &[
        "crates/oxyflut",
        "crates/oxyflut-runtime",
        "crates/oxyflut-layout",
        "crates/oxyflut-scene",
        "crates/oxyflut-assets",
        "crates/oxyflut-view",
        "crates/oxyflut-input",
        "crates/oxyflut-text",
        "crates/oxyflut-semantics",
        "crates/oxyflut-platform",
        "crates/oxyflut-diagnostics",
        "crates/oxyflut-qualification",
        "crates/oxyflut-substrate",
        "crates/oxyflut-substrate-impeller",
        "crates/oxyflut-substrate-engine",
        "xtask",
    ];

    const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

    const STACK_ALLOWED_DEPENDENCIES: &[(&str, &str)] = &[
        ("thiserror", "2.0.20"),
        ("slotmap", "1.1.1"),
        ("smallvec", "1.15.1"),
        ("crossbeam-channel", "0.5.16"),
        ("bitflags", "2.13.1"),
        ("unicode-segmentation", "1.13.3"),
        ("image", "0.25.10"),
        ("serde", "1.0.229"),
        ("serde_json", "1.0.151"),
        ("yaml_serde", "0.10.7"),
        ("sha2", "0.11.0"),
        ("jsonschema", "0.51.0"),
        ("proptest", "1.11.0"),
        ("criterion", "0.8.2"),
        ("bindgen", "0.72.1"),
        ("cbindgen", "0.29.4"),
        ("objc2", "0.6.4"),
        ("objc2-app-kit", "0.3.2"),
        ("windows", "0.62.2"),
        ("gtk4", "0.11.4"),
        ("glib", "0.22.8"),
        ("wayland-client", "0.31.15"),
        ("wayland-protocols", "0.32.13"),
        ("x11rb", "0.14.0"),
    ];

    #[test]
    fn cargo_metadata_lists_each_stage_three_workspace_member_once() -> Result<(), Box<dyn Error>> {
        let root = workspace_root()?;
        let metadata = workspace_metadata(&root)?;
        for member in WORKSPACE_MEMBERS {
            let manifest_path = root.join(member).join("Cargo.toml");
            assert_eq!(
                metadata
                    .packages
                    .iter()
                    .filter(|package| package.manifest_path == manifest_path)
                    .count(),
                1,
                "metadata must contain {member} exactly once"
            );
        }
        assert_eq!(metadata.packages.len(), WORKSPACE_MEMBERS.len());

        Ok(())
    }

    #[test]
    fn packages_inherit_the_workspace_edition_rust_version_and_lints() -> Result<(), Box<dyn Error>>
    {
        let root = workspace_root()?;
        let workspace_manifest = read_file(&root.join("Cargo.toml"))?;
        assert!(workspace_manifest.contains("edition = \"2024\""));
        assert!(workspace_manifest.contains("rust-version = \"1.98.0\""));
        assert!(workspace_manifest.contains("[workspace.lints.rust]"));
        assert!(workspace_manifest.contains("[workspace.lints.clippy]"));

        for member in WORKSPACE_MEMBERS {
            let package_manifest = read_file(&root.join(member).join("Cargo.toml"))?;
            assert!(package_manifest.contains("edition.workspace = true"));
            assert!(package_manifest.contains("rust-version.workspace = true"));
            assert!(package_manifest.contains("[lints]\nworkspace = true"));
        }

        Ok(())
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    struct SourceAdmission {
        integrated_wayland_adapter: bool,
        common_engine_bridge: bool,
        focused_adapter: bool,
        wayland_host: bool,
        x11_host: bool,
        shared_linux: bool,
        macos_host: bool,
        windows_host: bool,
        shared_runtime: bool,
    }

    fn source_admission(
        root: &Path,
        lock: &serde_json::Value,
        phase: &serde_json::Value,
        registry: &oxyflut_qualification::schema::SchemaRegistry,
    ) -> Result<SourceAdmission, Box<dyn Error>> {
        let active_version = phase
            .get("specificationVersion")
            .and_then(serde_json::Value::as_str)
            .ok_or("specification phase must declare an active version")?;
        let wayland = environment_admission(
            root,
            lock,
            active_version,
            registry,
            "wayland",
            "wayland-linux-x86_64",
        )?;
        let x11 = environment_admission(
            root,
            lock,
            active_version,
            registry,
            "x11",
            "x11-linux-x86_64",
        )?;
        let macos =
            environment_admission(root, lock, active_version, registry, "macos", "macos-arm64")?;
        let windows = environment_admission(
            root,
            lock,
            active_version,
            registry,
            "windows",
            "windows-x86_64",
        )?;
        Ok(SourceAdmission {
            integrated_wayland_adapter: wayland,
            common_engine_bridge: wayland,
            focused_adapter: false,
            wayland_host: wayland,
            x11_host: x11,
            shared_linux: wayland && x11,
            macos_host: macos,
            windows_host: windows,
            shared_runtime: phase
                .get("permittedStage4Scopes")
                .and_then(serde_json::Value::as_array)
                .is_some_and(|scopes| {
                    scopes
                        .iter()
                        .any(|scope| scope.as_str() == Some("shared-runtime"))
                }),
        })
    }

    fn environment_admission(
        root: &Path,
        lock: &serde_json::Value,
        active_version: &str,
        registry: &oxyflut_qualification::schema::SchemaRegistry,
        environment: &'static str,
        key: &str,
    ) -> Result<bool, Box<dyn Error>> {
        let claimed = lock
            .pointer(&format!(
                "/referenceEnvironments/{key}/candidateImplementationReady"
            ))
            .and_then(serde_json::Value::as_bool)
            .ok_or("reference environment must declare candidate-implementation readiness")?;
        let inputs_open = !candidate_input_issues_for_environment(
            root,
            lock,
            active_version,
            registry,
            environment,
        )?
        .is_empty();
        Ok(claimed && !inputs_open)
    }

    #[test]
    fn candidate_and_host_implementations_follow_qualification_admission()
    -> Result<(), Box<dyn Error>> {
        let root = workspace_root()?;
        let _readiness = validate_workspace(&root)?;
        let lock: serde_json::Value = serde_json::from_slice(&fs::read(
            root.join("qualification/contracts/qualification-lock.json"),
        )?)?;
        let phase: serde_json::Value = serde_json::from_slice(&fs::read(
            root.join("qualification/contracts/specification-phase.json"),
        )?)?;
        let registry = crate::contracts::schema::compile_workspace(&root)?;
        let real_admission = source_admission(&root, &lock, &phase, &registry)?;

        if crate::toolchain::is_staged_host()? {
            let fixture_root = root.join("qualification/fixtures/contracts/readiness/ready");
            let mut partial_wayland = read_readiness_fixture_json(
                &fixture_root.join("qualification/contracts/qualification-lock.json"),
            )?;
            partial_wayland
                .get_mut("preImplementationKnownUnknowns")
                .and_then(serde_json::Value::as_array_mut)
                .ok_or("ready fixture must contain pre-implementation KUs")?
                .push(serde_json::json!(
                    "complete-ime-editing-geometry-and-accessibility-maps"
                ));
            for key in ["x11-linux-x86_64", "macos-arm64", "windows-x86_64"] {
                let environment = partial_wayland
                    .pointer_mut(&format!("/referenceEnvironments/{key}"))
                    .and_then(serde_json::Value::as_object_mut)
                    .ok_or("ready fixture must contain every environment")?;
                environment.insert(
                    "candidateImplementationReady".to_owned(),
                    serde_json::json!(false),
                );
                environment.insert("measurementReady".to_owned(), serde_json::json!(false));
                for field in [
                    "minimumVersion",
                    "hardwareId",
                    "gpuId",
                    "driverVersion",
                    "systemPackageLockDigest",
                ] {
                    environment.insert(field.to_owned(), serde_json::Value::Null);
                }
                for binding in ["projection", "inventory"] {
                    environment.insert(
                        binding.to_owned(),
                        serde_json::json!({"path": null, "sha256": null}),
                    );
                }
            }
            *partial_wayland
                .pointer_mut("/referenceEnvironments/wayland-linux-x86_64/measurementReady")
                .ok_or("ready fixture must contain Wayland measurement readiness")? =
                serde_json::json!(false);
            *partial_wayland
                .pointer_mut("/qualificationSequence/enteredCandidates")
                .ok_or("ready fixture must contain entered candidates")? = serde_json::json!([]);
            for pin in ["integratedFork", "oxyflutAdapter"] {
                let pin = partial_wayland
                    .pointer_mut(&format!("/sourcePins/{pin}"))
                    .and_then(serde_json::Value::as_object_mut)
                    .ok_or("ready fixture must contain candidate source pins")?;
                pin.insert("commit".to_owned(), serde_json::Value::Null);
                pin.insert("status".to_owned(), serde_json::json!("ku-gating"));
            }
            *partial_wayland
                .pointer_mut("/measurementPolicy/scoringAnchors")
                .ok_or("ready fixture must contain scoring anchors")? = serde_json::Value::Null;
            *partial_wayland
                .pointer_mut("/measurementPolicy/assessors")
                .ok_or("ready fixture must contain assessors")? = serde_json::Value::Null;
            let fixture_phase: serde_json::Value = serde_json::from_slice(&fs::read(
                fixture_root.join("qualification/contracts/specification-phase.json"),
            )?)?;
            let fixture_active_version = fixture_phase
                .get("specificationVersion")
                .and_then(serde_json::Value::as_str)
                .ok_or("ready fixture phase must declare an active version")?;
            registry.validate("urn:oxyflut:schema:qualification-lock:7", &partial_wayland)?;
            for environment in ["wayland", "x11"] {
                let issues = candidate_input_issues_for_environment(
                    &fixture_root,
                    &partial_wayland,
                    fixture_active_version,
                    &registry,
                    environment,
                )?;
                assert!(
                    !issues.iter().any(
                        |issue| issue == "complete-ime-editing-geometry-and-accessibility-maps"
                    ),
                    "{environment} must ignore the macOS/Windows-only KU: {issues:?}"
                );
            }
            for environment in ["macos", "windows"] {
                let issues = candidate_input_issues_for_environment(
                    &fixture_root,
                    &partial_wayland,
                    fixture_active_version,
                    &registry,
                    environment,
                )?;
                assert!(
                    issues.iter().any(
                        |issue| issue == "complete-ime-editing-geometry-and-accessibility-maps"
                    ),
                    "{environment} must retain the in-scope KU"
                );
            }
            let partial_report =
                validate_documents(&fixture_root, &partial_wayland, &fixture_phase, &registry)?;
            let crate::contracts::readiness::GateStatus::Open(candidate_issues) =
                &partial_report.candidate_implementation
            else {
                return Err(
                    "the valid partial Wayland fixture must leave candidate implementation open"
                        .into(),
                );
            };
            assert!(
                !candidate_issues
                    .iter()
                    .any(|issue| issue.starts_with("wayland-")),
                "the valid partial Wayland fixture must not report Wayland candidate issues: {candidate_issues:?}"
            );
            for environment in ["x11", "macos", "windows"] {
                assert!(
                    candidate_issues
                        .iter()
                        .any(|issue| issue
                            == &format!("{environment}-reference-environment-identity")),
                    "the partial Wayland fixture must retain the {environment} candidate input opening"
                );
            }
            let crate::contracts::readiness::GateStatus::Open(measurement_issues) =
                &partial_report.measurement
            else {
                return Err("the unentered candidate must leave measurement open".into());
            };
            assert!(
                measurement_issues
                    .iter()
                    .any(|issue| issue == "entered-candidates"),
                "the unentered candidate must leave measurement open for entry: {measurement_issues:?}"
            );
            let partial_admission =
                source_admission(&fixture_root, &partial_wayland, &fixture_phase, &registry)?;
            assert_eq!(
                partial_admission,
                SourceAdmission {
                    integrated_wayland_adapter: true,
                    common_engine_bridge: true,
                    focused_adapter: false,
                    wayland_host: true,
                    x11_host: false,
                    shared_linux: false,
                    macos_host: false,
                    windows_host: false,
                    shared_runtime: true,
                },
                "the synthetic Wayland decision must admit only integrated Wayland work"
            );

            let mut unbound_wayland = partial_wayland;
            for binding in ["projection", "inventory"] {
                *unbound_wayland
                    .pointer_mut(&format!(
                        "/referenceEnvironments/wayland-linux-x86_64/{binding}"
                    ))
                    .ok_or("ready Wayland environment must contain capture bindings")? =
                    serde_json::json!({"path": null, "sha256": null});
            }
            let result =
                source_admission(&fixture_root, &unbound_wayland, &fixture_phase, &registry);
            assert!(
                matches!(
                    result.as_ref().err().and_then(|error| {
                        error.downcast_ref::<crate::contracts::readiness::ReadinessError>()
                    }),
                    Some(crate::contracts::readiness::ReadinessError::Invariant {
                        code: "candidate-environment-capture-binding"
                    })
                ),
                "{result:?}"
            );
        }

        // Focused entry and individual host implementations remain closed until their own
        // sequenced admission evidence exists. A verified Wayland gate independently admits the
        // integrated engine and common bridge; it does not admit the focused scaffold or other hosts.
        assert!(real_admission.shared_runtime);
        assert_documentation_only(&root, "crates/oxyflut-assets")?;
        if !real_admission.focused_adapter {
            assert_documentation_only(&root, "crates/oxyflut-substrate-impeller")?;
        }
        if !real_admission.integrated_wayland_adapter {
            assert_documentation_only(&root, "crates/oxyflut-substrate-engine")?;
        }
        if !real_admission.common_engine_bridge {
            assert_directory_contains_only_readme(&root.join("native/engine-bridge"))?;
        }
        if !real_admission.shared_linux {
            assert_directory_contains_only_readme(&root.join("platform/linux"))?;
        }
        if !real_admission.macos_host {
            assert_directory_contains_only_readme(&root.join("platform/macos"))?;
        }
        if !real_admission.windows_host {
            assert_directory_contains_only_readme(&root.join("platform/windows"))?;
        }

        Ok(())
    }

    #[test]
    fn dispatcher_recognizes_every_qualification_command_and_preserves_its_arguments() {
        let cases = [
            (&["contracts", "validate"][..], CommandRoute::Contracts, 2),
            (
                &["evidence", "verify", "PATH"][..],
                CommandRoute::Evidence,
                2,
            ),
            (
                &["external-contracts", "verify"][..],
                CommandRoute::ExternalContracts,
                2,
            ),
            (
                &["baseline", "validate", "--input", "PATH"][..],
                CommandRoute::Baseline,
                2,
            ),
            (
                &["measurement", "validate", "--input", "PATH"][..],
                CommandRoute::Measurement,
                2,
            ),
            (
                &[
                    "environment",
                    "inspect",
                    "--environment",
                    "ENVIRONMENT",
                    "--output",
                    "PATH",
                ][..],
                CommandRoute::Environment,
                2,
            ),
            (
                &["lock", "status", "--gate", "candidate-implementation"][..],
                CommandRoute::Lock,
                2,
            ),
            (
                &["candidate", "build", "--candidate", "focused", "--locked"][..],
                CommandRoute::Candidate,
                2,
            ),
            (
                &[
                    "candidate",
                    "build",
                    "--candidate",
                    "integrated",
                    "--locked",
                    "--dart-disabled",
                ][..],
                CommandRoute::Candidate,
                2,
            ),
            (
                &[
                    "probe",
                    "--candidate",
                    "CANDIDATE",
                    "--environment",
                    "ENVIRONMENT",
                ][..],
                CommandRoute::Probe,
                1,
            ),
            (
                &["qualify", "--all-candidates", "--locked"][..],
                CommandRoute::Qualify,
                1,
            ),
        ];

        for (arguments, route, argument_start) in cases {
            let arguments = arguments
                .iter()
                .map(|value| (*value).to_owned())
                .collect::<Vec<_>>();
            assert_eq!(
                dispatch(&arguments).map(|invocation| invocation.route),
                Ok(route)
            );
            assert_eq!(
                dispatch(&arguments).map(|invocation| invocation.arguments),
                Ok(&arguments[argument_start..])
            );
        }

        assert_eq!(dispatch(&[]), Err(CommandError::InvalidCommand));
        assert_eq!(
            dispatch(&["unknown".to_owned()]),
            Err(CommandError::InvalidCommand)
        );
    }

    #[test]
    fn command_outcomes_follow_the_qualification_exit_code_contract() {
        assert_eq!(CommandOutcome::Success.exit_code(), ExitCode::SUCCESS);
        assert_eq!(CommandOutcome::ValidButOpen.exit_code(), ExitCode::from(2));
        assert_eq!(
            CommandOutcome::not_implemented("placeholder").exit_code(),
            ExitCode::FAILURE
        );
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_arguments_are_invalid_commands_instead_of_panicking() {
        use std::os::unix::ffi::OsStringExt;

        assert_eq!(
            command_arguments_from([OsString::from_vec(vec![0xFF])]),
            Err(CommandError::InvalidCommand)
        );
    }

    #[test]
    fn runtime_errors_have_content_free_diagnostics_and_failure_exit_codes() {
        let cases = [
            (
                CommandError::InvalidInput { code: "input-code" },
                "invalid input: input-code",
            ),
            (
                CommandError::ValidationFailed {
                    code: "validation-code",
                    hint: "rerun: command",
                },
                "validation failed: validation-code; rerun: command",
            ),
            (
                CommandError::Execution {
                    code: "execution-code",
                    hint: "rerun: command",
                },
                "execution failed: execution-code; rerun: command",
            ),
        ];

        for (error, diagnostic) in cases {
            assert_eq!(error.exit_code(), ExitCode::FAILURE);
            assert_eq!(error.to_string(), diagnostic);
        }
    }

    #[test]
    fn workspace_direct_dependencies_use_allowed_stack_pins() -> Result<(), Box<dyn Error>> {
        let metadata = workspace_metadata(&workspace_root()?)?;
        for package in &metadata.packages {
            for dependency in &package.dependencies {
                assert!(
                    metadata.approves(dependency),
                    "{} must use an approved direct pin or workspace package for {}",
                    package.manifest_path.display(),
                    dependency.name
                );
            }
        }
        Ok(())
    }

    #[derive(Deserialize)]
    struct WorkspaceMetadata {
        packages: Vec<WorkspacePackage>,
    }

    impl WorkspaceMetadata {
        fn approves(&self, dependency: &DirectDependency) -> bool {
            if let Some(path) = &dependency.path {
                return dependency.source.is_none()
                    && self.packages.iter().any(|member| {
                        member.name == dependency.name
                            && member.manifest_path.parent() == Some(path)
                    });
            }
            dependency.source.as_deref() == Some(CRATES_IO)
                && STACK_ALLOWED_DEPENDENCIES.iter().any(|(name, version)| {
                    dependency.name == *name && dependency.req.strip_prefix('=') == Some(*version)
                })
        }
    }

    #[derive(Deserialize)]
    struct WorkspacePackage {
        name: String,
        manifest_path: PathBuf,
        dependencies: Vec<DirectDependency>,
    }

    #[derive(Deserialize)]
    struct DirectDependency {
        name: String,
        path: Option<PathBuf>,
        source: Option<String>,
        req: String,
    }

    fn workspace_metadata(root: &Path) -> Result<WorkspaceMetadata, Box<dyn Error>> {
        let output = Command::new(env!("CARGO"))
            .current_dir(root)
            .args([
                "metadata",
                "--format-version",
                "1",
                "--no-deps",
                "--locked",
                "--offline",
            ])
            .output()?;
        if !output.status.success() {
            return Err(format!(
                "cargo metadata failed: {}",
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }
        Ok(serde_json::from_slice(&output.stdout)?)
    }

    #[test]
    fn direct_dependency_policy_checks_package_origin_and_exact_pins() {
        let member = PathBuf::from("crates/oxyflut-runtime");
        let metadata = WorkspaceMetadata {
            packages: vec![WorkspacePackage {
                name: "oxyflut-runtime".to_owned(),
                manifest_path: member.join("Cargo.toml"),
                dependencies: Vec::new(),
            }],
        };
        let local = DirectDependency {
            name: "oxyflut-runtime".to_owned(),
            path: Some(member),
            source: None,
            req: "*".to_owned(),
        };
        assert!(metadata.approves(&local));
        assert!(!metadata.approves(&DirectDependency {
            path: Some(PathBuf::from("outside/oxyflut-runtime")),
            ..local
        }));

        let registry = DirectDependency {
            name: "smallvec".to_owned(),
            path: None,
            source: Some(CRATES_IO.to_owned()),
            req: "=1.15.1".to_owned(),
        };
        assert!(metadata.approves(&registry));
        assert!(!metadata.approves(&DirectDependency {
            req: "=1.15.2".to_owned(),
            ..registry
        }));
    }

    fn workspace_root() -> Result<PathBuf, Box<dyn Error>> {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| "xtask must remain directly below the workspace root".into())
    }

    fn read_readiness_fixture_json(path: &Path) -> Result<serde_json::Value, Box<dyn Error>> {
        let mut value: serde_json::Value = serde_json::from_slice(&fs::read(path)?)?;
        let Some(tools) = value
            .get_mut("resolvedTools")
            .and_then(serde_json::Value::as_array_mut)
        else {
            return Ok(value);
        };
        let root = path
            .ancestors()
            .find(|ancestor| {
                ancestor
                    .join("qualification/tools/native-contract-toolchain.json")
                    .is_file()
            })
            .ok_or("readiness fixture must include the staged toolchain manifest")?;
        let manifest = crate::toolchain::ToolchainManifest::from_json(&fs::read(
            root.join("qualification/tools/native-contract-toolchain.json"),
        )?)?;
        *tools = crate::toolchain::lock::resolve_fixture_rustup_paths(&manifest, tools)?;
        Ok(value)
    }

    fn read_file(path: &Path) -> Result<String, Box<dyn Error>> {
        Ok(fs::read_to_string(path)?)
    }

    fn assert_documentation_only(root: &Path, crate_path: &str) -> Result<(), Box<dyn Error>> {
        let source = read_file(&root.join(crate_path).join("src/lib.rs"))?;
        assert!(
            source
                .lines()
                .all(|line| line.is_empty() || line.starts_with("//!")),
            "{crate_path} must remain a scaffold until its implementation is authorized"
        );
        Ok(())
    }

    fn assert_directory_contains_only_readme(directory: &Path) -> Result<(), Box<dyn Error>> {
        let entries = fs::read_dir(directory)?.collect::<Result<Vec<_>, std::io::Error>>()?;
        assert_eq!(entries.len(), 1);
        let file_name = entries[0].file_name();
        assert_eq!(file_name, "README.md");
        Ok(())
    }
}
