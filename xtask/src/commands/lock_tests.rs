use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

use oxyflut_qualification::hash::hash_file;
use oxyflut_qualification::readiness::StagedInputRegistry;
use serde_json::Value;

use super::{
    StagedCandidateInputError, candidate_report_at, candidate_report_error_lines,
    candidate_report_from_values, candidate_report_lines, emit_candidate_report,
    invalid_status_line, run, run_at_root, workspace_root,
};
use crate::{CommandOutcome, toolchain};

const COMPLETE_SYNTHETIC: &str = "qualification/fixtures/readiness/complete.synthetic.json";
const INVALID: &str = "qualification/fixtures/readiness/invalid.json";
const CLEARED_WITHOUT_EVIDENCE: &str =
    "qualification/fixtures/readiness/cleared-without-evidence.json";
const COMPLETE_STAGED_INPUTS: &str = "qualification/fixtures/readiness/staged";
const READY_FIXTURE: &str = "qualification/fixtures/contracts/readiness/ready";
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[test]
fn committed_candidate_gate_is_valid_but_open_with_the_exact_ku_set() -> Result<(), Box<dyn Error>>
{
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = source_root()?;
    let report = candidate_report_at(&root).map_err(|_| "committed report must parse")?;
    let known_unknowns = report
        .blocking
        .iter()
        .filter(|blocking| blocking.kind == oxyflut_qualification::readiness::BlockingKind::Ku)
        .map(|blocking| {
            blocking
                .field_path
                .strip_prefix("preImplementationKnownUnknowns.")
                .ok_or("KU paths must name the lock array member")
        })
        .collect::<Result<Vec<_>, _>>()?;

    assert_eq!(
        run(&["--gate".to_owned(), "candidate-implementation".to_owned()]),
        CommandOutcome::ValidButOpen
    );
    assert_eq!(
        known_unknowns,
        vec![
            "capability-and-platform-baselines",
            "complete-ime-editing-geometry-and-accessibility-maps",
            "external-distribution-schema-snapshots-and-verifiers",
            "fuzz-corpora",
            "independent-presentation-opportunity-sources",
            "layout-prequalification-identities",
            "layout-visit-cap",
            "macos-hardware-gpu-driver-and-system-package-locks",
            "macos-minimum-platform-and-protocol-versions",
            "raw-measurement-and-sample-validity-contracts",
            "reference-application-scenes-scripts-fonts-assets-windows-cache-and-flags",
            "resolved-tool-digests",
            "security-patch-rehearsal",
            "wayland-hardware-gpu-driver-and-system-package-locks",
            "wayland-minimum-platform-and-protocol-versions",
            "windows-hardware-gpu-driver-and-system-package-locks",
            "windows-minimum-platform-and-protocol-versions",
            "x11-hardware-gpu-driver-and-system-package-locks",
            "x11-minimum-platform-and-protocol-versions",
        ]
    );
    Ok(())
}

#[test]
fn complete_synthetic_workspace_returns_exit_zero_through_the_command_path()
-> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = complete_fixture_root()?;
    let outcome = run_at_root(&root, "candidate-implementation");
    fs::remove_dir_all(&root)?;

    assert_eq!(outcome, CommandOutcome::Success);
    assert_eq!(outcome.exit_code(), ExitCode::SUCCESS);
    Ok(())
}

#[test]
fn candidate_status_requires_verified_capture_contents_before_measurement()
-> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = complete_fixture_root()?;
    let lock_path = root.join(super::LOCK_PATH);
    let mut lock = read_json(&lock_path)?;
    for key in [
        "wayland-linux-x86_64",
        "x11-linux-x86_64",
        "macos-arm64",
        "windows-x86_64",
    ] {
        *lock
            .pointer_mut(&format!("/referenceEnvironments/{key}/measurementReady"))
            .ok_or("reference environment must declare measurement readiness")? =
            Value::Bool(false);
    }
    write_json(&lock_path, &lock)?;
    assert_eq!(
        run_at_root(&root, "candidate-implementation"),
        CommandOutcome::Success
    );

    let inventory_path = root.join("evidence/wayland.inventory.json");
    let mut inventory = read_json(&inventory_path)?;
    *inventory
        .pointer_mut("/driverVersion/value")
        .ok_or("inventory must observe a driver version")? =
        serde_json::json!("conflicting-driver");
    write_json(&inventory_path, &inventory)?;
    let binding = lock
        .pointer_mut("/referenceEnvironments/wayland-linux-x86_64/inventory")
        .ok_or("Wayland must bind the inventory")?;
    *binding
        .get_mut("sha256")
        .ok_or("inventory must declare a digest")? =
        serde_json::json!(hash_file(&inventory_path)?.to_string());
    write_json(&lock_path, &lock)?;
    assert!(super::super::contracts::first_pre_implementation_input_failure(&root).is_none());
    assert!(matches!(
        run_at_root(&root, "candidate-implementation"),
        CommandOutcome::Failed(_)
    ));

    for binding in ["projection", "inventory"] {
        *lock
            .pointer_mut(&format!(
                "/referenceEnvironments/wayland-linux-x86_64/{binding}"
            ))
            .ok_or("Wayland must declare both capture bindings")? =
            serde_json::json!({"path": null, "sha256": null});
    }
    write_json(&lock_path, &lock)?;
    assert!(matches!(
        run_at_root(&root, "candidate-implementation"),
        CommandOutcome::Failed(_)
    ));
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn comparative_input_bytes_are_required_only_for_two_entrant_measurement()
-> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = complete_fixture_root()?;
    let lock_path = root.join(super::LOCK_PATH);
    let one_entrant = read_json(&lock_path)?;
    let mut two_entrants = one_entrant.clone();
    *two_entrants
        .pointer_mut("/qualificationSequence/enteredCandidates")
        .ok_or("complete lock must declare entered candidates")? =
        serde_json::json!(["integrated", "focused"]);
    write_json(&lock_path, &two_entrants)?;
    assert_eq!(run_at_root(&root, "measurement"), CommandOutcome::Success);

    let mut measurement_unclaimed = two_entrants.clone();
    let environments = measurement_unclaimed
        .get_mut("referenceEnvironments")
        .and_then(Value::as_object_mut)
        .ok_or("complete lock must declare reference environments")?;
    for environment in environments.values_mut() {
        *environment
            .get_mut("measurementReady")
            .ok_or("reference environment must declare measurement readiness")? =
            Value::Bool(false);
    }
    let mut wayland_measurement_claimed = measurement_unclaimed.clone();
    *wayland_measurement_claimed
        .pointer_mut("/referenceEnvironments/wayland-linux-x86_64/measurementReady")
        .ok_or("Wayland must declare measurement readiness")? = Value::Bool(true);
    write_json(&lock_path, &wayland_measurement_claimed)?;
    assert_eq!(
        run_at_root(&root, "measurement"),
        CommandOutcome::ValidButOpen
    );

    for field in ["scoringAnchors", "assessors"] {
        write_json(&lock_path, &wayland_measurement_claimed)?;
        let path = StagedInputRegistry::measurement_policy_path(field)
            .ok_or("comparative input must register its canonical path")?;
        let path = root.join(path);
        let bytes = fs::read(&path)?;
        fs::write(&path, b"changed comparative input")?;
        for gate in ["candidate-implementation", "measurement"] {
            assert_eq!(
                run_at_root(&root, gate).exit_code(),
                ExitCode::FAILURE,
                "{gate} with a mismatched {field} binding"
            );
        }
        fs::remove_file(&path)?;
        for gate in ["candidate-implementation", "measurement"] {
            assert_eq!(
                run_at_root(&root, gate).exit_code(),
                ExitCode::FAILURE,
                "{gate} with a missing {field} file"
            );
        }
        write_json(&lock_path, &measurement_unclaimed)?;
        assert_eq!(
            run_at_root(&root, "candidate-implementation"),
            CommandOutcome::Success
        );
        write_json(&lock_path, &one_entrant)?;
        assert_eq!(run_at_root(&root, "measurement"), CommandOutcome::Success);
        fs::write(path, bytes)?;
    }
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn mismatched_staged_input_digest_returns_exit_one() -> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = complete_fixture_root()?;
    let mut lock = read_json(&root.join(super::LOCK_PATH))?;
    *lock
        .pointer_mut("/measurementPolicy/sampleValidityRules")
        .ok_or("complete lock must bind sample-validity rules")? = Value::String("0".repeat(64));
    write_json(&root.join(super::LOCK_PATH), &lock)?;

    let error = candidate_report_at(&root)
        .err()
        .ok_or("digest mismatch must fail")?;
    assert_eq!(
        candidate_report_error_lines(&error),
        vec![
            "lock status: invalid (staged-input-digest-mismatch)",
            "blocking: field-path=measurementPolicy.sampleValidityRules kind=digest-mismatch evidence-path=qualification/schemas/sample-validity.schema.json upstream-owner=Stage 3",
        ]
    );
    let outcome = run_at_root(&root, "candidate-implementation");
    fs::remove_dir_all(&root)?;

    assert!(matches!(outcome, CommandOutcome::Failed(_)));
    assert_eq!(outcome.exit_code(), ExitCode::FAILURE);
    Ok(())
}

#[test]
fn missing_conventional_staged_input_returns_exit_one() -> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = complete_fixture_root()?;
    fs::remove_file(root.join("qualification/staged/fuzz-corpora.json"))?;

    let error = candidate_report_at(&root)
        .err()
        .ok_or("missing staged input must fail")?;
    assert_eq!(
        candidate_report_error_lines(&error),
        vec!["lock status: invalid (staged-input-missing)"]
    );
    let outcome = run_at_root(&root, "candidate-implementation");
    fs::remove_dir_all(&root)?;

    assert!(matches!(outcome, CommandOutcome::Failed(_)));
    assert_eq!(outcome.exit_code(), ExitCode::FAILURE);
    Ok(())
}

#[test]
fn committed_complete_synthetic_resolved_tools_match_the_staged_manifest()
-> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let source = source_root()?;
    let lock = read_json(&source.join(COMPLETE_SYNTHETIC))?;
    let manifest = toolchain::ToolchainManifest::from_json(&fs::read(
        source.join("qualification/tools/native-contract-toolchain.json"),
    )?)?;
    let fixture_tools = lock
        .get("resolvedTools")
        .and_then(Value::as_array)
        .ok_or("complete fixture must contain resolved tools")?;
    let expected = toolchain::lock::lock_resolved_tools(&manifest)?;

    // This checks name, version, sha256, sourceIdentity, licenseId, hostTriple, and every Nix
    // path byte-for-byte. Only the Rustup prefix is host-resolved through manifest `pathRoot`.
    assert_eq!(
        toolchain::lock::normalize_rustup_paths(&manifest, fixture_tools)?,
        toolchain::lock::normalize_rustup_paths(&manifest, &expected)?,
    );
    Ok(())
}

#[test]
fn resolved_tools_require_the_exact_staged_manifest_set() -> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    for mutation in ["missing", "extra", "substituted"] {
        let root = complete_fixture_root()?;
        let mut lock = read_json(&root.join(super::LOCK_PATH))?;
        let tools = lock
            .pointer_mut("/resolvedTools")
            .and_then(Value::as_array_mut)
            .ok_or("complete lock must contain resolved tools")?;
        match mutation {
            "missing" => {
                let _ = tools.pop().ok_or("complete lock must contain a tool")?;
            }
            "extra" => {
                let mut extra = tools
                    .first()
                    .cloned()
                    .ok_or("complete lock must contain a tool")?;
                let extra_name = extra
                    .get_mut("name")
                    .and_then(|name| name.as_str())
                    .map(|name| format!("extra-{name}"))
                    .ok_or("complete tool must have a name")?;
                *extra
                    .get_mut("name")
                    .ok_or("complete tool must have a name field")? = Value::String(extra_name);
                tools.push(extra);
            }
            "substituted" => {
                let tool = tools
                    .first_mut()
                    .and_then(Value::as_object_mut)
                    .ok_or("complete lock must contain a tool object")?;
                *tool
                    .get_mut("sourceIdentity")
                    .ok_or("complete tool must have a source identity")? =
                    Value::String("substituted-source".to_owned());
            }
            _ => return Err("tool mutation must be declared".into()),
        }
        write_json(&root.join(super::LOCK_PATH), &lock)?;

        if mutation == "substituted" {
            let error = candidate_report_at(&root)
                .err()
                .ok_or("substituted resolved tool must fail")?;
            assert_eq!(
                candidate_report_error_lines(&error),
                vec!["lock status: invalid (resolved-tool-mismatch)"]
            );
        }
        let outcome = run_at_root(&root, "candidate-implementation");
        fs::remove_dir_all(&root)?;
        assert!(matches!(outcome, CommandOutcome::Failed(_)), "{mutation}");
        assert_eq!(outcome.exit_code(), ExitCode::FAILURE, "{mutation}");
    }
    Ok(())
}

#[test]
fn invalid_referenced_input_fixture_returns_exit_one() -> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = open_fixture_root("invalid")?;
    fs::copy(source_root()?.join(INVALID), root.join(super::LOCK_PATH))?;
    assert!(super::super::contracts::first_pre_implementation_input_failure(&root).is_none());
    let outcome = run_at_root(&root, "candidate-implementation");
    fs::remove_dir_all(&root)?;

    assert!(matches!(outcome, CommandOutcome::Failed(_)));
    assert_eq!(outcome.exit_code(), ExitCode::FAILURE);
    Ok(())
}

#[test]
fn cleared_ku_without_evidence_remains_open_with_the_exact_remaining_ku_set()
-> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = open_fixture_root("cleared")?;
    let report = candidate_report_at(&root).map_err(|_| "candidate readiness report must parse")?;
    let known_unknowns = report
        .blocking
        .iter()
        .filter(|blocking| blocking.kind == oxyflut_qualification::readiness::BlockingKind::Ku)
        .map(|blocking| {
            blocking
                .field_path
                .strip_prefix("preImplementationKnownUnknowns.")
                .ok_or("KU paths must name the lock array member")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let outcome = run_at_root(&root, "candidate-implementation");
    fs::remove_dir_all(&root)?;

    assert_eq!(outcome, CommandOutcome::ValidButOpen);
    assert_eq!(outcome.exit_code(), ExitCode::from(2));
    assert_eq!(
        known_unknowns,
        vec![
            "capability-and-platform-baselines",
            "complete-ime-editing-geometry-and-accessibility-maps",
            "external-distribution-schema-snapshots-and-verifiers",
            "fuzz-corpora",
            "independent-presentation-opportunity-sources",
            "layout-prequalification-identities",
            "layout-visit-cap",
            "macos-hardware-gpu-driver-and-system-package-locks",
            "macos-minimum-platform-and-protocol-versions",
            "raw-measurement-and-sample-validity-contracts",
            "reference-application-scenes-scripts-fonts-assets-windows-cache-and-flags",
            "security-patch-rehearsal",
            "wayland-hardware-gpu-driver-and-system-package-locks",
            "wayland-minimum-platform-and-protocol-versions",
            "windows-hardware-gpu-driver-and-system-package-locks",
            "windows-minimum-platform-and-protocol-versions",
            "x11-hardware-gpu-driver-and-system-package-locks",
            "x11-minimum-platform-and-protocol-versions",
        ]
    );
    Ok(())
}

#[test]
fn candidate_report_lines_are_stable_and_content_free() -> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = open_fixture_root("report-lines")?;
    let report = candidate_report_at(&root).map_err(|_| "candidate readiness report must parse")?;
    let lines = candidate_report_lines(&report);
    fs::remove_dir_all(&root)?;

    assert_eq!(
        lines.first().map(String::as_str),
        Some("lock status: open (candidate-implementation)")
    );
    assert!(lines.iter().all(|line| {
        !line.contains("macOS with Xcode") && !line.contains("https://") && !line.contains("Apple")
    }));
    assert!(lines.iter().any(|line| {
        line == "blocking: field-path=resolvedTools kind=missing evidence-path=qualification/tools/native-contract-toolchain.json upstream-owner=OXY-A008"
    }));
    assert!(lines.iter().any(|line| {
        line == "blocking: field-path=measurementPolicy.externalContractLock kind=null evidence-path=qualification/schemas/external/proposed-external-contract-lock.json referent=proposal upstream-owner=Stage 3"
    }));
    for line in [
        "blocking: field-path=preImplementationKnownUnknowns.capability-and-platform-baselines kind=ku evidence-path=qualification/contracts/platform-contracts.json upstream-owner=Stage 3",
        "blocking: field-path=preImplementationKnownUnknowns.fuzz-corpora kind=ku evidence-path=qualification/staged/fuzz-corpora.json upstream-owner=Stage 3",
        "blocking: field-path=preImplementationKnownUnknowns.layout-visit-cap kind=ku upstream-owner=OXY-Q001 (Wayland reference host thinkpadp14s)",
        "blocking: field-path=measurementPolicy.layoutVisitCap kind=null upstream-owner=OXY-Q001 (Wayland reference host thinkpadp14s)",
        "blocking: field-path=preImplementationKnownUnknowns.security-patch-rehearsal kind=ku evidence-path=qualification/staged/security-patch-rehearsal.json upstream-owner=Stage 3",
    ] {
        assert!(lines.iter().any(|actual| actual == line), "{line}");
    }
    Ok(())
}

#[test]
fn resolved_tools_on_an_unverifiable_host_keep_the_candidate_gate_open()
-> Result<(), Box<dyn Error>> {
    let source = source_root()?;
    let lock = read_json(&source.join(COMPLETE_SYNTHETIC))?;
    let external_lock = read_json(
        &source.join("qualification/schemas/external/proposed-external-contract-lock.json"),
    )?;
    let report = candidate_report_from_values(
        &lock,
        &external_lock,
        Err(StagedCandidateInputError::ResolvedToolUnverifiableHost),
    )
    .map_err(|_| "unverifiable host must produce a candidate report")?;

    assert_eq!(emit_candidate_report(&report), CommandOutcome::ValidButOpen);
    assert!(candidate_report_lines(&report).iter().any(|line| {
        line == "blocking: field-path=resolvedTools kind=resolved-tool-unverifiable-host evidence-path=qualification/tools/native-contract-toolchain.json upstream-owner=OXY-A008"
    }));
    Ok(())
}

#[test]
fn candidate_status_verifies_every_nonvalidator_policy_evidence_path() -> Result<(), Box<dyn Error>>
{
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let expected = StagedInputRegistry::measurement_policy_evidence_bindings()
        .filter(|(field, _, _)| {
            !matches!(
                *field,
                "rawMeasurementSchema" | "platformContracts" | "scoringAnchors" | "assessors"
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        StagedInputRegistry::candidate_status_input_bindings().collect::<Vec<_>>(),
        expected
    );

    for (field, path, _) in expected {
        let root = complete_fixture_root()?;
        fs::remove_file(root.join(path))?;
        let error = candidate_report_at(&root)
            .err()
            .ok_or("each staged policy path must be verified")?;
        assert_eq!(
            candidate_report_error_lines(&error),
            vec!["lock status: invalid (staged-input-missing)"],
            "{field}"
        );
        fs::remove_dir_all(&root)?;
    }
    Ok(())
}

#[test]
fn candidate_report_uses_distinct_codes_for_lock_and_ku_failures() -> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let unreadable = complete_fixture_root()?;
    fs::remove_file(unreadable.join(super::LOCK_PATH))?;
    let unreadable_error = candidate_report_at(&unreadable)
        .err()
        .ok_or("unreadable lock must fail")?;
    assert_eq!(
        candidate_report_error_lines(&unreadable_error),
        vec!["lock status: invalid (lock-read)"]
    );
    fs::remove_dir_all(&unreadable)?;

    let malformed = complete_fixture_root()?;
    fs::write(malformed.join(super::LOCK_PATH), b"{")?;
    let malformed_error = candidate_report_at(&malformed)
        .err()
        .ok_or("malformed lock must fail")?;
    assert_eq!(
        candidate_report_error_lines(&malformed_error),
        vec!["lock status: invalid (lock-json)"]
    );
    fs::remove_dir_all(&malformed)?;

    let unmapped = complete_fixture_root()?;
    let mut lock = read_json(&unmapped.join(super::LOCK_PATH))?;
    lock.get_mut("preImplementationKnownUnknowns")
        .and_then(Value::as_array_mut)
        .ok_or("complete lock must contain known unknowns")?
        .push(Value::String("unmapped-known-unknown".to_owned()));
    write_json(&unmapped.join(super::LOCK_PATH), &lock)?;
    let unmapped_error = candidate_report_at(&unmapped)
        .err()
        .ok_or("unmapped known unknown must fail")?;
    assert_eq!(
        candidate_report_error_lines(&unmapped_error),
        vec!["lock status: invalid (unmapped-known-unknown)"]
    );
    let outcome = run_at_root(&unmapped, "candidate-implementation");
    fs::remove_dir_all(&unmapped)?;
    assert!(matches!(outcome, CommandOutcome::Failed(_)));
    Ok(())
}

#[test]
fn staged_external_proposal_without_its_ku_returns_exit_one() -> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = open_fixture_root("external-proposal-without-ku")?;
    let mut lock = read_json(&root.join(super::LOCK_PATH))?;
    lock.get_mut("preImplementationKnownUnknowns")
        .and_then(Value::as_array_mut)
        .ok_or("open lock must contain pre-implementation known unknowns")?
        .retain(|known_unknown| {
            known_unknown.as_str()
                != Some(oxyflut_qualification::readiness::EXTERNAL_CONTRACT_LOCK_KNOWN_UNKNOWN)
        });
    write_json(&root.join(super::LOCK_PATH), &lock)?;

    let error = candidate_report_at(&root)
        .err()
        .ok_or("staged external proposal without its KU must fail")?;
    assert_eq!(
        candidate_report_error_lines(&error),
        vec!["lock status: invalid (external-lock-proposal-without-ku)"]
    );
    let outcome = run_at_root(&root, "candidate-implementation");
    fs::remove_dir_all(&root)?;

    assert!(matches!(outcome, CommandOutcome::Failed(_)));
    assert_eq!(outcome.exit_code(), ExitCode::FAILURE);
    Ok(())
}

#[test]
fn lock_status_never_mutates_qualification_inputs() -> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = source_root()?;
    let before = qualification_input_digests(&root)?;
    let outcome = run_at_root(&root, "candidate-implementation");
    let after = qualification_input_digests(&root)?;

    assert_eq!(outcome, CommandOutcome::ValidButOpen);
    assert_eq!(before, after);
    Ok(())
}

#[test]
fn corrupt_platform_baseline_fails_before_reporting_an_open_gate() -> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let source = workspace_root().map_err(|_| "xtask must remain below the workspace root")?;
    let root = temporary_directory("corrupt-platform-baseline");
    copy_directory(&source.join(".constitution"), &root.join(".constitution"))?;
    copy_directory(&source.join("qualification"), &root.join("qualification"))?;

    let platform_path = root.join("qualification/contracts/platform-contracts.json");
    let original = fs::read_to_string(&platform_path)?;
    let corrupted = original.replacen(
        "\"specificationVersion\": \"0.15.0\"",
        "\"specificationVersion\": \"0.15.1\"",
        1,
    );
    assert_ne!(corrupted, original);
    fs::write(platform_path, corrupted)?;

    let outcome = run_at_root(&root, "candidate-implementation");
    assert!(matches!(&outcome, CommandOutcome::Failed(_)));
    assert_eq!(outcome.exit_code(), ExitCode::FAILURE);
    let failure = super::super::contracts::first_pre_implementation_input_failure(&root)
        .ok_or("the corrupt platform baseline must fail a pre-implementation family")?;
    assert_eq!(
        invalid_status_line(&failure),
        "lock status: invalid (exact-set; qualification/contracts/capability-traceability.json)"
    );
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn reports_measurement_gate_and_rejects_invalid_arguments() -> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    assert_eq!(
        run(&["--gate".to_owned(), "measurement".to_owned()]),
        CommandOutcome::ValidButOpen
    );
    assert!(matches!(run(&[]), CommandOutcome::Failed(_)));
    assert!(matches!(
        run(&["--gate".to_owned(), "production".to_owned()]),
        CommandOutcome::Failed(_)
    ));
    Ok(())
}

fn complete_fixture_root() -> Result<PathBuf, Box<dyn Error>> {
    let source = source_root()?;
    let root = temporary_directory("complete");
    if root.exists() {
        fs::remove_dir_all(&root)?;
    }
    copy_directory(&source.join(".constitution"), &root.join(".constitution"))?;
    copy_directory(&source.join("qualification"), &root.join("qualification"))?;

    let ready = source.join(READY_FIXTURE);
    copy_directory(&ready.join("baselines"), &root.join("baselines"))?;
    copy_directory(&ready.join("evidence"), &root.join("evidence"))?;
    copy_directory(
        &source.join(COMPLETE_STAGED_INPUTS),
        &root.join("qualification/staged"),
    )?;
    fs::copy(
        source.join("qualification/schemas/external/proposed-external-contract-lock.json"),
        root.join("qualification/contracts/external-contract-lock.json"),
    )?;

    let platform_path = root.join("qualification/contracts/platform-contracts.json");
    let mut platform = read_json(&ready.join("qualification/contracts/platform-contracts.json"))?;
    platform
        .as_object_mut()
        .ok_or("complete platform contract must be an object")?
        .insert(
            "$schema".to_owned(),
            Value::String("../data-models/platform-contracts.schema.json".to_owned()),
        );
    complete_accessibility_maps(&root, &source, &mut platform)?;
    write_json(&platform_path, &platform)?;

    for (schema_name, identity) in [
        (
            "layout-qualification-record.schema.json",
            "urn:oxyflut:schema:layout-qualification-record:1",
        ),
        (
            "layout-prequalification-run.schema.json",
            "urn:oxyflut:schema:layout-prequalification-run:1",
        ),
        (
            "layout-prequalification-suite.schema.json",
            "urn:oxyflut:schema:layout-prequalification-suite:1",
        ),
    ] {
        fs::write(
            root.join("qualification/data-models").join(schema_name),
            format!(
                "{{\"$id\":\"{identity}\",\"$schema\":\"https://json-schema.org/draft/2020-12/schema\",\"type\":\"object\"}}\n"
            ),
        )?;
        let fixture_schema = root
            .join("qualification/fixtures/contracts")
            .join(schema_name.trim_end_matches(".schema.json"));
        fs::create_dir_all(fixture_schema.join("valid"))?;
        fs::create_dir_all(fixture_schema.join("invalid"))?;
    }

    let mut lock = read_readiness_fixture(&source, &source.join(COMPLETE_SYNTHETIC))?;
    let policy = lock
        .get_mut("measurementPolicy")
        .and_then(Value::as_object_mut)
        .ok_or("complete lock must have a measurement policy")?;
    for (field, path) in [
        (
            "rawMeasurementSchema",
            "qualification/data-models/raw-measurement.schema.json",
        ),
        (
            "sampleValidityRules",
            "qualification/schemas/sample-validity.schema.json",
        ),
        (
            "platformContracts",
            "qualification/contracts/platform-contracts.json",
        ),
        (
            "externalContractLock",
            "qualification/schemas/external/proposed-external-contract-lock.json",
        ),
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
        let digest = hash_file(&root.join(path))?.to_string();
        *policy
            .get_mut(field)
            .ok_or("complete policy must contain every staged input")? =
            Value::String(digest.clone());
        if let Some(digests) = policy
            .get_mut("layoutPrequalificationIdentities")
            .and_then(Value::as_object_mut)
            .and_then(|identities| identities.get_mut("waylandNullSubstrateSnapshot"))
            .and_then(Value::as_object_mut)
            .and_then(|snapshot| snapshot.get_mut("layoutArtifactDigests"))
            .and_then(Value::as_object_mut)
            .and_then(|digests| digests.get_mut(field))
        {
            *digests = Value::String(digest);
        }
    }
    write_json(&root.join(super::LOCK_PATH), &lock)?;
    Ok(root)
}

fn complete_accessibility_maps(
    root: &Path,
    source: &Path,
    platform: &mut Value,
) -> Result<(), Box<dyn Error>> {
    let proof_path = "evidence/platform.txt";
    let proof_digest = hash_file(&root.join(proof_path))?.to_string();
    for environment in ["macos", "windows", "wayland", "x11"] {
        for candidate in ["focused", "integrated"] {
            let mut map = read_json(
                &source
                    .join("qualification/fixtures/contracts/accessibility-map/valid/minimal.json"),
            )?;
            let map_object = map
                .as_object_mut()
                .ok_or("accessibility fixture must be an object")?;
            *map_object
                .get_mut("environment")
                .ok_or("accessibility fixture must contain environment")? =
                Value::String(environment.to_owned());
            *map_object
                .get_mut("candidate")
                .ok_or("accessibility fixture must contain candidate")? =
                Value::String(candidate.to_owned());
            *map_object
                .get_mut("epistemicStatus")
                .ok_or("accessibility fixture must contain status")? =
                Value::String("kk-complete".to_owned());
            let forward = map_object
                .get_mut("forward")
                .and_then(Value::as_object_mut)
                .ok_or("accessibility fixture must contain forward mappings")?;
            for mapping in forward.values_mut() {
                *mapping
                    .get_mut("status")
                    .ok_or("forward mapping must contain status")? = Value::String("kk".to_owned());
            }
            let actions = map_object
                .get_mut("reverseActions")
                .and_then(Value::as_array_mut)
                .ok_or("accessibility fixture must contain reverse actions")?;
            for action in actions {
                *action
                    .get_mut("status")
                    .ok_or("reverse action must contain status")? = Value::String("kk".to_owned());
            }
            *map_object
                .get_mut("evidence")
                .ok_or("accessibility fixture must contain evidence")? =
                Value::Array(vec![Value::Object(
                    [
                        ("path".to_owned(), Value::String(proof_path.to_owned())),
                        ("sha256".to_owned(), Value::String(proof_digest.clone())),
                    ]
                    .into_iter()
                    .collect(),
                )]);

            let relative_path = format!("evidence/accessibility-{environment}-{candidate}.json");
            let map_path = root.join(&relative_path);
            write_json(&map_path, &map)?;
            let reference = platform
                .pointer_mut(&format!(
                    "/environments/{environment}/accessibilityMaps/{candidate}"
                ))
                .and_then(Value::as_object_mut)
                .ok_or("complete platform contract must contain accessibility reference")?;
            *reference
                .get_mut("path")
                .ok_or("accessibility reference must contain path")? = Value::String(relative_path);
            *reference
                .get_mut("sha256")
                .ok_or("accessibility reference must contain digest")? =
                Value::String(hash_file(&map_path)?.to_string());
        }
    }
    Ok(())
}

fn open_fixture_root(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let source = source_root()?;
    let root = temporary_directory(name);
    copy_directory(&source.join(".constitution"), &root.join(".constitution"))?;
    copy_directory(&source.join("qualification"), &root.join("qualification"))?;
    fs::copy(
        source.join(CLEARED_WITHOUT_EVIDENCE),
        root.join(super::LOCK_PATH),
    )?;
    Ok(root)
}

fn source_root() -> Result<PathBuf, Box<dyn Error>> {
    workspace_root().map_err(|_| "xtask must remain directly below the workspace root".into())
}

fn skip_on_unsupported_host() -> Result<bool, Box<dyn Error>> {
    if crate::toolchain::is_staged_host()? {
        Ok(false)
    } else {
        eprintln!("skipped: staged toolchain host is x86_64-unknown-linux-gnu");
        Ok(true)
    }
}

fn read_json(path: &Path) -> Result<Value, Box<dyn Error>> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn read_readiness_fixture(root: &Path, path: &Path) -> Result<Value, Box<dyn Error>> {
    let mut lock = read_json(path)?;
    let manifest = toolchain::ToolchainManifest::from_json(&fs::read(
        root.join("qualification/tools/native-contract-toolchain.json"),
    )?)?;
    let tools = lock
        .get_mut("resolvedTools")
        .and_then(Value::as_array_mut)
        .ok_or("readiness fixture must contain resolved tools")?;
    *tools = toolchain::lock::resolve_fixture_rustup_paths(&manifest, tools)?;
    Ok(lock)
}

fn write_json(path: &Path, value: &Value) -> Result<(), Box<dyn Error>> {
    fs::write(path, format!("{}\n", serde_json::to_string_pretty(value)?))?;
    Ok(())
}

fn qualification_input_digests(root: &Path) -> Result<BTreeMap<PathBuf, String>, Box<dyn Error>> {
    let mut digests = BTreeMap::new();
    for directory in [
        ".constitution",
        "qualification/contracts",
        "qualification/data-models",
    ] {
        collect_file_digests(&root.join(directory), &mut digests)?;
    }
    Ok(digests)
}

fn collect_file_digests(
    directory: &Path,
    digests: &mut BTreeMap<PathBuf, String>,
) -> Result<(), Box<dyn Error>> {
    let mut entries = fs::read_dir(directory)?.collect::<Result<Vec<_>, std::io::Error>>()?;
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            collect_file_digests(&path, digests)?;
        } else {
            let digest = hash_file(&path)?.to_string();
            digests.insert(path, digest);
        }
    }
    Ok(())
}

fn temporary_directory(name: &str) -> PathBuf {
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "oxyflut-c005-{name}-{}-{sequence}",
        std::process::id()
    ))
}

fn copy_directory(source: &Path, destination: &Path) -> Result<(), std::io::Error> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let destination_path = destination.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_directory(&entry.path(), &destination_path)?;
        } else {
            fs::copy(entry.path(), destination_path)?;
        }
    }
    Ok(())
}
