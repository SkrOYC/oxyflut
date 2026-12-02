use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use oxyflut_qualification::baseline::BaselineError;
use oxyflut_qualification::constitution::accepted_adr_body;
use oxyflut_qualification::environment::{
    EnvironmentFields, EnvironmentInventory, InventoryValue, MissingReason, SystemPackage,
    SystemPackageLock,
};
use oxyflut_qualification::hash::{Sha256Digest, hash_file};
use oxyflut_qualification::identifiers::{EnvironmentId, RepositoryPath};
use serde_json::{Value, json};

use super::super::{digests::DigestError, schema, traceability};
use super::{
    GateStatus, PromotionStatus, ReadinessError, validate_documents, validate_platform_value,
};

#[test]
fn committed_phase_three_a_lock_is_valid_but_both_gates_remain_open() -> Result<(), Box<dyn Error>>
{
    let root = workspace_root()?;
    let registry = schema::compile_workspace(&root)?;
    let report = validate_documents(
        &root,
        &read_json(&root.join(super::LOCK_PATH))?,
        &read_json(&root.join(super::PHASE_PATH))?,
        &registry,
    )?;
    assert!(matches!(
        report.candidate_implementation,
        GateStatus::Open(_)
    ));
    assert!(matches!(report.measurement, GateStatus::Open(_)));
    assert_eq!(report.promotion, PromotionStatus::NotClaimed);
    Ok(())
}

#[test]
fn readiness_fixtures_fail_closed_for_unresolved_inputs_and_baseline_bindings()
-> Result<(), Box<dyn Error>> {
    let root = ready_fixture_root()?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let phase = read_json(&root.join(super::PHASE_PATH))?;
    let unresolved = validate_documents(
        &root,
        &read_json(&root.join("negative/unresolved-readiness-lock.json"))?,
        &phase,
        &registry,
    );
    assert!(matches!(
        unresolved,
        Err(ReadinessError::InvalidClaim {
            gate: "candidate-implementation"
        })
    ));
    let synthetic = validate_documents(
        &root,
        &read_json(&root.join("negative/synthetic-baseline-lock.json"))?,
        &phase,
        &registry,
    );
    assert!(matches!(
        synthetic,
        Err(ReadinessError::Invariant {
            code: "capability-baseline-provenance"
        })
    ));
    let mismatched = validate_documents(
        &root,
        &read_json(&root.join("negative/mismatched-typed-reference-lock.json"))?,
        &phase,
        &registry,
    );
    assert!(matches!(
        mismatched,
        Err(ReadinessError::Invariant {
            code: "capability-baseline-approval-reference"
        })
    ));
    Ok(())
}

#[test]
fn readiness_rejects_an_approved_baseline_bound_to_an_unrelated_existing_flow()
-> Result<(), Box<dyn Error>> {
    let workspace = workspace_root()?;
    let root = temporary_fixture_root("baseline-wrong-job");
    fs::create_dir(&root)?;
    copy_directory(&production_fixture_root()?, &root)?;
    let registry = schema::compile_workspace(&workspace)?;
    let phase = super::read_json(&root.join("production-3b-phase.json"))?;
    let mut lock = super::read_json(&root.join(super::LOCK_PATH))?;
    let reference = lock
        .pointer_mut("/measurementPolicy/capabilityBaseline")
        .and_then(Value::as_object_mut)
        .ok_or("production lock must reference an approved baseline")?;
    let path = root.join(
        reference
            .get("path")
            .and_then(Value::as_str)
            .ok_or("baseline reference must have a path")?,
    );
    let mut baseline = super::read_json(&path)?;
    let flow = ".constitution/architecture/flows/create-custom-controls.md";
    assert!(root.join(flow).is_file());
    *baseline
        .pointer_mut("/capabilities/CAP-CMP-001/flow")
        .ok_or("baseline must contain a composition flow")? = json!(flow);
    fs::write(&path, serde_json::to_vec(&baseline)?)?;
    reference.insert("sha256".to_owned(), json!(hash_file(&path)?.to_string()));

    let result = super::validate_capability_baseline(
        &root,
        super::object_field(&lock, "measurementPolicy")?,
        super::string_field(&phase, "specificationVersion")?,
        &registry,
        &mut Vec::new(),
    );
    fs::remove_dir_all(&root)?;
    assert!(
        matches!(
            result,
            Err(ReadinessError::Traceability(
                traceability::TraceabilityError::Baseline(BaselineError::ArchitectureFlow)
            ))
        ),
        "{result:?}"
    );
    Ok(())
}

#[test]
fn staged_external_proposal_requires_its_gating_known_unknown() -> Result<(), Box<dyn Error>> {
    let root = workspace_root()?;
    let registry = schema::compile_workspace(&root)?;
    let mut lock = read_json(&root.join(super::LOCK_PATH))?;
    lock.get_mut("preImplementationKnownUnknowns")
        .and_then(Value::as_array_mut)
        .ok_or("committed lock must contain pre-implementation known unknowns")?
        .retain(|known_unknown| {
            known_unknown.as_str()
                != Some(oxyflut_qualification::readiness::EXTERNAL_CONTRACT_LOCK_KNOWN_UNKNOWN)
        });

    assert!(matches!(
        validate_documents(
            &root,
            &lock,
            &read_json(&root.join(super::PHASE_PATH))?,
            &registry,
        ),
        Err(ReadinessError::Invariant {
            code: "external-lock-proposal-without-ku"
        })
    ));
    Ok(())
}

#[test]
fn nested_kk_claim_without_digest_bound_evidence_fails_closed() -> Result<(), Box<dyn Error>> {
    let root = ready_fixture_root()?;
    let mut issues = Vec::new();
    let result = validate_platform_value(
        &root,
        &read_json(&root.join("negative/missing-nested-kk-platform.json"))?,
        &mut issues,
    );
    assert!(matches!(
        result,
        Err(ReadinessError::Invariant {
            code: "platform-claim-evidence"
        })
    ));
    Ok(())
}

#[test]
fn schema_valid_platform_containers_validate_their_nested_kk_claims() -> Result<(), Box<dyn Error>>
{
    let root = ready_fixture_root()?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let platform = read_json(&root.join(super::PLATFORM_CONTRACTS_PATH))?;
    registry.validate(super::PLATFORM_SCHEMA, &platform)?;

    let mut issues = Vec::new();
    validate_platform_value(&root, &platform, &mut issues)?;
    assert!(issues.is_empty());
    Ok(())
}

#[test]
fn ready_fixture_exercises_candidate_and_measurement_true_paths() -> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = ready_fixture_root()?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let report = validate_documents(
        &root,
        &read_json(&root.join(super::LOCK_PATH))?,
        &read_json(&root.join(super::PHASE_PATH))?,
        &registry,
    )?;
    assert_eq!(report.candidate_implementation, GateStatus::Ready);
    assert_eq!(report.measurement, GateStatus::Ready);
    Ok(())
}

#[test]
fn contracts_validate_readiness_family_rejects_all_relative_resolved_tools()
-> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let workspace = workspace_root()?;
    let root = temporary_fixture_root("all-relative-resolved-tools");
    copy_directory(
        &workspace.join(".constitution"),
        &root.join(".constitution"),
    )?;
    copy_directory(
        &workspace.join("qualification"),
        &root.join("qualification"),
    )?;

    let relative_path = "qualification/fixtures/readiness/relative-tool";
    let tool_path = root.join(relative_path);
    let parent = tool_path
        .parent()
        .ok_or("relative tool fixture must have a parent")?;
    fs::create_dir_all(parent)?;
    fs::write(&tool_path, b"digest-valid relative tool")?;
    let mut lock = read_json(&root.join(super::LOCK_PATH))?;
    *lock
        .get_mut("resolvedTools")
        .ok_or("lock must contain resolved tools")? = json!([{
        "name": "c-compiler",
        "version": "fixture-version",
        "sourceIdentity": "fixture-source",
        "hostTriple": "x86_64-unknown-linux-gnu",
        "licenseId": "MIT",
        "executablePath": relative_path,
        "sha256": hash_file(&tool_path)?.to_string(),
    }]);
    let registry = schema::compile_workspace(&workspace)?;
    let result = validate_documents(
        &root,
        &lock,
        &read_json(&root.join(super::PHASE_PATH))?,
        &registry,
    );
    fs::remove_dir_all(&root)?;

    assert!(matches!(
        result,
        Err(ReadinessError::Invariant {
            code: "resolved-tool-mismatch"
        })
    ));
    Ok(())
}

#[test]
fn candidate_artifact_source_revisions_and_resolved_tools_fail_closed() -> Result<(), Box<dyn Error>>
{
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = ready_fixture_root()?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let phase = read_json(&root.join(super::PHASE_PATH))?;

    for (fixture, code) in [
        ("negative/missing-tool-lock.json", "resolved-tool-missing"),
        (
            "negative/mismatched-tool-lock.json",
            "resolved-tool-mismatch",
        ),
        (
            "negative/unresolved-tool-fields-lock.json",
            "resolved-tool-invalid",
        ),
    ] {
        let fixture_path = root.join(fixture);
        let lock = if fixture == "negative/unresolved-tool-fields-lock.json" {
            serde_json::from_slice(&fs::read(&fixture_path)?)?
        } else {
            read_json(&fixture_path)?
        };
        let result = validate_documents(&root, &lock, &phase, &registry);
        assert!(
            matches!(result, Err(ReadinessError::Invariant { code: actual }) if actual == code),
            "{fixture}: {result:?}"
        );
    }

    let wrong_engine = validate_documents(
        &root,
        &read_json(&root.join("negative/mismatched-engine-revision-lock.json"))?,
        &phase,
        &registry,
    );
    assert!(matches!(
        wrong_engine,
        Err(ReadinessError::Invariant {
            code: "candidate-artifact-source-revision"
        })
    ));

    Ok(())
}

#[test]
fn nonempty_resolved_tools_must_match_the_staged_manifest() -> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = workspace_root()?;
    let manifest = crate::toolchain::ToolchainManifest::from_json(&fs::read(
        root.join("qualification/tools/native-contract-toolchain.json"),
    )?)?;
    let tools = crate::toolchain::lock::lock_resolved_tools(&manifest)?;
    super::verify_resolved_tools(&root, &tools)?;

    let mut altered = tools;
    let tool = altered
        .first_mut()
        .and_then(Value::as_object_mut)
        .ok_or("complete fixture must contain a tool object")?;
    *tool
        .get_mut("sha256")
        .ok_or("complete fixture must bind a tool digest")? = Value::String("0".repeat(64));
    assert!(matches!(
        super::verify_resolved_tools(&root, &altered),
        Err(ReadinessError::Invariant {
            code: "resolved-tool-mismatch"
        })
    ));
    Ok(())
}

#[test]
fn readiness_fixture_toolchain_manifests_match_the_canonical_manifest() -> Result<(), Box<dyn Error>>
{
    let workspace = workspace_root()?;
    let canonical = fs::read(workspace.join(super::TOOLCHAIN_MANIFEST_PATH))?;
    for fixture in [ready_fixture_root()?, production_fixture_root()?] {
        assert_eq!(
            fs::read(fixture.join(super::TOOLCHAIN_MANIFEST_PATH))?,
            canonical
        );
    }
    Ok(())
}

#[test]
fn external_snapshots_and_platform_versions_fail_closed() -> Result<(), Box<dyn Error>> {
    let workspace = workspace_root()?;
    let registry = schema::compile_workspace(&workspace)?;
    let root = temporary_fixture_root("external-platform");
    copy_directory(&ready_fixture_root()?, &root)?;
    let phase = read_json(&root.join(super::PHASE_PATH))?;

    fs::copy(
        root.join("negative/mismatched-external-contract-lock.json"),
        root.join(super::EXTERNAL_CONTRACT_LOCK_PATH),
    )?;
    let mut mismatched_lock = read_json(&root.join(super::LOCK_PATH))?;
    let mismatched_digest = hash_file(&root.join(super::EXTERNAL_CONTRACT_LOCK_PATH))?;
    let mismatched_field = mismatched_lock
        .pointer_mut("/measurementPolicy/externalContractLock")
        .ok_or("lock must include the external contract lock digest")?;
    *mismatched_field = Value::String(mismatched_digest.to_string());
    assert!(matches!(
        super::candidate_input_issues(&root, &mismatched_lock, "0.15.0", &registry),
        Err(ReadinessError::Digest(DigestError::DigestMismatch { .. }))
    ));

    fs::copy(
        root.join("negative/unresolved-external-contract-lock.json"),
        root.join(super::EXTERNAL_CONTRACT_LOCK_PATH),
    )?;
    let mut lock = read_json(&root.join(super::LOCK_PATH))?;
    let external_digest = hash_file(&root.join(super::EXTERNAL_CONTRACT_LOCK_PATH))?;
    let external_field = lock
        .pointer_mut("/measurementPolicy/externalContractLock")
        .ok_or("lock must include the external contract lock digest")?;
    *external_field = Value::String(external_digest.to_string());
    let issues = super::candidate_input_issues(&root, &lock, "0.15.0", &registry)?;
    assert_eq!(issues, vec!["external-contract-known-unknown"]);
    assert!(matches!(
        validate_documents(&root, &lock, &phase, &registry),
        Err(ReadinessError::InvalidClaim {
            gate: "candidate-implementation"
        })
    ));

    copy_directory(&ready_fixture_root()?, &root)?;
    fs::copy(
        root.join("negative/stale-platform-contracts.json"),
        root.join(super::PLATFORM_CONTRACTS_PATH),
    )?;
    let mut lock = read_json(&root.join(super::LOCK_PATH))?;
    let platform_digest = hash_file(&root.join(super::PLATFORM_CONTRACTS_PATH))?;
    let platform_field = lock
        .pointer_mut("/measurementPolicy/platformContracts")
        .ok_or("lock must include the platform contract digest")?;
    *platform_field = Value::String(platform_digest.to_string());
    let result = validate_documents(&root, &lock, &phase, &registry);
    fs::remove_dir_all(&root)?;
    assert!(
        matches!(
            result,
            Err(ReadinessError::Invariant {
                code: "platform-contracts-specification-version"
            })
        ),
        "{result:?}"
    );
    Ok(())
}

#[test]
fn measurement_rejects_missing_final_candidate_source_identities() -> Result<(), Box<dyn Error>> {
    let root = ready_fixture_root()?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let result = validate_documents(
        &root,
        &read_json(&root.join("negative/missing-candidate-identities-lock.json"))?,
        &read_json(&root.join(super::PHASE_PATH))?,
        &registry,
    );
    assert!(matches!(
        result,
        Err(ReadinessError::InvalidClaim {
            gate: "measurement"
        })
    ));
    Ok(())
}

#[test]
fn production_fixture_resolves_typed_artifacts_then_rejects_untyped_promotion_artifacts()
-> Result<(), Box<dyn Error>> {
    let root = production_fixture_root()?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let result = validate_documents(
        &root,
        &read_json(&root.join(super::LOCK_PATH))?,
        &read_json(&root.join("production-3b-phase.json"))?,
        &registry,
    );
    assert!(
        matches!(
            result,
            Err(ReadinessError::ArtifactCannotProveBinding {
                key: "layoutQualification"
            })
        ),
        "{result:?}"
    );
    Ok(())
}

#[test]
fn promotion_qualification_evidence_reuses_the_exact_semantic_validator()
-> Result<(), Box<dyn Error>> {
    let root = production_fixture_root()?;
    let phase = read_json(&root.join("production-3b-phase.json"))?;
    let fabricated =
        read_json(&root.join("negative/fabricated-not-applicable-qualification.json"))?;
    let result =
        traceability::validate_promotion_qualification_evidence(&root, &fabricated, &phase);
    assert!(matches!(
        result,
        Err(traceability::TraceabilityError::Invariant {
            code: "absent-event-gate"
        })
    ));
    Ok(())
}

#[test]
fn fabricated_promotion_fixtures_reject_lock_candidate_version_selection_and_missing_artifacts()
-> Result<(), Box<dyn Error>> {
    let root = production_fixture_root()?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    for fixture in [
        "negative/promotion-wrong-lock-phase.json",
        "negative/promotion-wrong-candidate-phase.json",
        "negative/promotion-wrong-version-phase.json",
        "negative/promotion-untyped-wrong-lock-phase.json",
        "negative/promotion-selection-lower-score-phase.json",
        "negative/promotion-missing-artifact-phase.json",
    ] {
        let result = validate_documents(
            &root,
            &read_json(&root.join(super::LOCK_PATH))?,
            &read_json(&root.join(fixture))?,
            &registry,
        );
        match fixture {
            "negative/promotion-wrong-lock-phase.json" => assert!(matches!(
                result,
                Err(ReadinessError::Digest(DigestError::DigestMismatch { .. }))
            )),
            "negative/promotion-wrong-candidate-phase.json" => assert!(matches!(
                result,
                Err(ReadinessError::Invariant {
                    code: "selection-candidate"
                })
            )),
            "negative/promotion-wrong-version-phase.json" => assert!(matches!(
                result,
                Err(ReadinessError::Invariant {
                    code: "capability-baseline-version"
                })
            )),
            "negative/promotion-untyped-wrong-lock-phase.json" => assert!(matches!(
                result,
                Err(ReadinessError::Invariant {
                    code: "promotion-artifact-lock-digest"
                })
            )),
            "negative/promotion-selection-lower-score-phase.json" => assert!(
                matches!(
                    result,
                    Err(ReadinessError::Invariant {
                        code: "selection-selected-candidate"
                    })
                ),
                "{result:?}"
            ),
            "negative/promotion-missing-artifact-phase.json" => assert!(matches!(
                result,
                Err(ReadinessError::Digest(DigestError::MissingFile { .. }))
            )),
            _ => return Err("fixture must have a declared expected failure".into()),
        };
    }
    Ok(())
}

#[test]
fn tampered_canonical_adr_bytes_fail_closed() -> Result<(), Box<dyn Error>> {
    let workspace = workspace_root()?;
    let root = temporary_fixture_root("tampered-adr");
    fs::create_dir(&root)?;
    copy_directory(&production_fixture_root()?, &root)?;
    let adr_path = root.join(".constitution/tech-spec/adrs/ADR-0010-production-substrate.md");
    let accepted = fs::read_to_string(&adr_path)?;
    let (header, body) = accepted
        .split_once("\n---\n")
        .ok_or("production fixture must have front matter")?;
    let (header, _) = header
        .split_once("\nassumption: ")
        .ok_or("production fixture must state its assumption")?;
    let (decision, evidence) = body
        .split_once("## Evidence")
        .ok_or("production fixture must cite evidence")?;
    let unrelated_decision = decision.replace(
        "Selected candidate: focused.",
        "Selected candidate: integrated.",
    );
    let tampered_body = fs::read_to_string(
        workspace.join("qualification/fixtures/contracts/readiness/tampered-adr.md"),
    )?;
    let disguised_decision = format!(
        "{header}\nassumption: |\n  ## Decision\n  Selected candidate: focused.\n  ## Evidence\n---\n{unrelated_decision}## Evidence{evidence}"
    );
    let disguised_evidence = format!(
        "{header}\nassumption: |\n  {}\n---\n{decision}",
        evidence.trim()
    );

    let mut phase = read_json(&root.join("production-3b-phase.json"))?;
    let registry = schema::compile_workspace(&workspace)?;
    let lock = read_json(&root.join(super::LOCK_PATH))?;
    for (description, adr) in [
        ("tampered Markdown decision", tampered_body),
        (
            "candidate selection only in front matter",
            disguised_decision,
        ),
        ("evidence citation only in front matter", disguised_evidence),
    ] {
        assert!(
            accepted_adr_body(&adr, "ADR-0010").is_some(),
            "{description} must retain accepted front matter"
        );
        fs::write(&adr_path, adr)?;
        let declared = phase
            .pointer_mut("/promotionEvidence/acceptedAdr0010/sha256")
            .ok_or("fixture must include the accepted ADR digest")?;
        *declared = Value::String(hash_file(&adr_path)?.to_string());
        let result = validate_documents(&root, &lock, &phase, &registry);
        assert!(
            matches!(
                result,
                Err(ReadinessError::Invariant {
                    code: "accepted-adr-content"
                })
            ),
            "{description}: {result:?}"
        );
    }
    fs::remove_dir_all(&root)?;
    Ok(())
}

#[test]
fn selection_recomputes_score_margin_and_maintenance_tie_breaks() -> Result<(), Box<dyn Error>> {
    let root = temporary_fixture_root("selection-consistency");
    fs::create_dir_all(root.join("evidence"))?;
    let proof_path = root.join("evidence/proof.txt");
    fs::write(&proof_path, b"immutable maintenance proof")?;
    let proof = evidence_reference("evidence/proof.txt", &hash_file(&proof_path)?.to_string());

    let focused = selection_evidence([5, 5, 5, 5, 5, 5], proof.clone());
    let integrated = selection_evidence([4, 4, 4, 4, 4, 4], proof.clone());
    let focused_reference = write_selection_evidence(&root, "focused.json", &focused)?;
    let integrated_reference = write_selection_evidence(&root, "integrated.json", &integrated)?;
    let margin = two_candidate_selection(
        focused_reference.clone(),
        integrated_reference.clone(),
        100.0,
        80.0,
        20.0,
        "score-margin",
        "select-focused",
        "focused",
        false,
        None,
    );
    super::promotion::validate_selection_consistency(&root, &margin)?;

    let mut lower_scoring_selected = margin;
    *lower_scoring_selected
        .pointer_mut("/outcome")
        .ok_or("selection outcome must exist")? = Value::String("select-integrated".to_owned());
    *lower_scoring_selected
        .pointer_mut("/selectedCandidate")
        .ok_or("selection candidate must exist")? = Value::String("integrated".to_owned());
    assert!(matches!(
        super::promotion::validate_selection_consistency(&root, &lower_scoring_selected),
        Err(ReadinessError::Invariant {
            code: "selection-selected-candidate"
        })
    ));

    let near_tie = selection_evidence([5, 4, 5, 5, 5, 5], proof.clone());
    let near_tie_reference = write_selection_evidence(&root, "near-tie.json", &near_tie)?;
    let maintenance_tie_break = two_candidate_selection(
        focused_reference.clone(),
        near_tie_reference,
        100.0,
        96.0,
        4.0,
        "maintenance-tie-break",
        "select-focused",
        "focused",
        true,
        Some(proof.clone()),
    );
    super::promotion::validate_selection_consistency(&root, &maintenance_tie_break)?;

    let equal_reference = write_selection_evidence(&root, "equal.json", &focused)?;
    let inconclusive = two_candidate_selection(
        focused_reference,
        equal_reference,
        100.0,
        100.0,
        0.0,
        "inconclusive-tie-break",
        "continue-investigation",
        "none",
        true,
        Some(proof),
    );
    let result = super::promotion::validate_selection_consistency(&root, &inconclusive);
    fs::remove_dir_all(&root)?;
    result?;
    Ok(())
}

fn selection_evidence(scores: [u32; 6], maintenance_evidence: Value) -> Value {
    let weighted_total = [30_u32, 20, 15, 15, 10, 10]
        .into_iter()
        .zip(scores)
        .map(|(weight, score)| weight * score)
        .sum::<u32>();
    let score = |weight: u32, consensus: u32| {
        json!({
            "weight": weight,
            "consensusScore": consensus,
            "evidence": [maintenance_evidence.clone()]
        })
    };
    json!({
        "scores": {
            "platformCoverage": score(30, scores[0]),
            "upgradeMaintenance": score(20, scores[1]),
            "performance": score(15, scores[2]),
            "safetySecurityPrivacy": score(15, scores[3]),
            "distribution": score(10, scores[4]),
            "operationalClarity": score(10, scores[5])
        },
        "weightedTotal": f64::from(weighted_total) / 5.0
    })
}

fn evidence_reference(path: &str, sha256: &str) -> Value {
    json!({"path": path, "sha256": sha256})
}

fn write_selection_evidence(
    root: &Path,
    name: &str,
    evidence: &Value,
) -> Result<Value, Box<dyn Error>> {
    let path = root.join("evidence").join(name);
    fs::write(&path, format!("{}\n", serde_json::to_string(evidence)?))?;
    Ok(evidence_reference(
        &format!("evidence/{name}"),
        &hash_file(&path)?.to_string(),
    ))
}

#[allow(clippy::too_many_arguments)]
fn two_candidate_selection(
    focused: Value,
    integrated: Value,
    focused_score: f64,
    integrated_score: f64,
    difference: f64,
    decision_basis: &str,
    outcome: &str,
    selected_candidate: &str,
    tie_break_applied: bool,
    maintenance_evidence: Option<Value>,
) -> Value {
    let mut calculation = json!({
        "focusedScore": focused_score,
        "integratedScore": integrated_score,
        "absoluteDifference": difference,
        "tieBreakApplied": tie_break_applied
    });
    if let Some(maintenance_evidence) = maintenance_evidence
        && let Some(object) = calculation.as_object_mut()
    {
        object.insert("maintenanceEvidence".to_owned(), maintenance_evidence);
    }
    json!({
        "candidateEvidence": {"focused": focused, "integrated": integrated},
        "eligibility": {"focused": "eligible", "integrated": "eligible"},
        "decisionBasis": decision_basis,
        "outcome": outcome,
        "selectedCandidate": selected_candidate,
        "calculation": calculation
    })
}

fn read_json(path: &Path) -> Result<Value, Box<dyn Error>> {
    let mut value = super::read_json(path)?;
    let Some(tools) = value.get_mut("resolvedTools").and_then(Value::as_array_mut) else {
        return Ok(value);
    };
    let root = path
        .ancestors()
        .find(|ancestor| {
            ancestor
                .join("qualification/tools/native-contract-toolchain.json")
                .is_file()
        })
        .ok_or("readiness lock fixture must include the staged toolchain manifest")?;
    let manifest = crate::toolchain::ToolchainManifest::from_json(&fs::read(
        root.join("qualification/tools/native-contract-toolchain.json"),
    )?)?;
    *tools = crate::toolchain::lock::resolve_fixture_rustup_paths(&manifest, tools)?;
    Ok(value)
}

fn skip_on_unsupported_host() -> Result<bool, Box<dyn Error>> {
    if crate::toolchain::is_staged_host()? {
        Ok(false)
    } else {
        eprintln!("skipped: staged toolchain host is x86_64-unknown-linux-gnu");
        Ok(true)
    }
}

fn workspace_root() -> Result<PathBuf, Box<dyn Error>> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "xtask must remain directly below the workspace root".into())
}

fn ready_fixture_root() -> Result<PathBuf, Box<dyn Error>> {
    Ok(workspace_root()?.join("qualification/fixtures/contracts/readiness/ready"))
}

fn production_fixture_root() -> Result<PathBuf, Box<dyn Error>> {
    Ok(workspace_root()?.join("qualification/fixtures/contracts/readiness/production-3b"))
}

fn temporary_fixture_root(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("oxyflut-readiness-{name}-{}", std::process::id()))
}

fn copy_directory(source: &Path, destination: &Path) -> Result<(), Box<dyn Error>> {
    if destination.exists() {
        fs::remove_dir_all(destination)?;
    }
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

#[test]
fn entrant_declaration_requires_a_valid_prefix_and_consistent_source_pins()
-> Result<(), Box<dyn Error>> {
    let root = ready_fixture_root()?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let phase = read_json(&root.join(super::PHASE_PATH))?;
    for entered in [
        json!(["focused"]),
        json!(["focused", "integrated"]),
        json!(["integrated", "focused", "integrated"]),
    ] {
        let mut lock = read_json(&root.join(super::LOCK_PATH))?;
        *lock
            .pointer_mut("/qualificationSequence/enteredCandidates")
            .ok_or("ready lock must contain entered candidates")? = entered;
        assert!(registry.validate(super::LOCK_SCHEMA, &lock).is_err());
        assert!(matches!(
            validate_documents(&root, &lock, &phase, &registry),
            Err(ReadinessError::Invariant {
                code: "entered-candidates-prefix"
            })
        ));
    }

    let mut absent = read_json(&root.join(super::LOCK_PATH))?;
    absent
        .pointer_mut("/qualificationSequence")
        .and_then(Value::as_object_mut)
        .ok_or("ready lock must contain a qualification sequence")?
        .remove("enteredCandidates");
    assert!(registry.validate(super::LOCK_SCHEMA, &absent).is_err());
    assert!(validate_documents(&root, &absent, &phase, &registry).is_err());

    let mut unsupported = read_json(&root.join(super::LOCK_PATH))?;
    *unsupported
        .pointer_mut("/qualificationSequence/enteredCandidates")
        .ok_or("ready lock must contain entered candidates")? = json!(["integrated", "unknown"]);
    assert!(registry.validate(super::LOCK_SCHEMA, &unsupported).is_err());
    assert!(matches!(
        validate_documents(&root, &unsupported, &phase, &registry),
        Err(ReadinessError::Invariant {
            code: "entered-candidates"
        })
    ));

    let mut no_entrant = read_json(&root.join(super::LOCK_PATH))?;
    *no_entrant
        .pointer_mut("/qualificationSequence/enteredCandidates")
        .ok_or("ready lock must contain entered candidates")? = json!([]);
    assert!(registry.validate(super::LOCK_SCHEMA, &no_entrant).is_err());
    assert!(matches!(
        validate_documents(&root, &no_entrant, &phase, &registry),
        Err(ReadinessError::InvalidClaim {
            gate: "measurement"
        })
    ));

    for (status, commit) in [("kk", Value::Null), ("ku-gating", json!("b".repeat(40)))] {
        let mut lock = read_json(&root.join(super::LOCK_PATH))?;
        *lock
            .pointer_mut("/sourcePins/oxyflutAdapter/status")
            .ok_or("ready lock must contain the adapter status")? = json!(status);
        *lock
            .pointer_mut("/sourcePins/oxyflutAdapter/commit")
            .ok_or("ready lock must contain the adapter commit")? = commit;
        assert!(registry.validate(super::LOCK_SCHEMA, &lock).is_err());
        assert!(matches!(
            validate_documents(&root, &lock, &phase, &registry),
            Err(ReadinessError::Invariant {
                code: "source-pin-status-commit"
            })
        ));
    }
    Ok(())
}

#[test]
fn digest_valid_inventory_with_a_conflicting_captured_floor_is_rejected()
-> Result<(), Box<dyn Error>> {
    let root = temporary_fixture_root("inventory-conflict");
    copy_directory(&ready_fixture_root()?, &root)?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let phase = read_json(&root.join(super::PHASE_PATH))?;
    let inventory_path = root.join("evidence/wayland.inventory.json");
    let mut inventory = read_json(&inventory_path)?;
    *inventory
        .pointer_mut("/driverVersion/value")
        .ok_or("inventory must observe a driver version")? = json!("conflicting-driver");
    fs::write(&inventory_path, serde_json::to_string_pretty(&inventory)?)?;
    let mut lock = read_json(&root.join(super::LOCK_PATH))?;
    *lock
        .pointer_mut("/referenceEnvironments/wayland-linux-x86_64/inventory/sha256")
        .ok_or("lock must bind the Wayland inventory")? =
        json!(hash_file(&inventory_path)?.to_string());
    assert!(matches!(
        validate_documents(&root, &lock, &phase, &registry),
        Err(ReadinessError::Invariant {
            code: "environment-inventory-projection"
        })
    ));
    *lock
        .pointer_mut("/referenceEnvironments/wayland-linux-x86_64/measurementReady")
        .ok_or("Wayland must declare measurement readiness")? = json!(false);
    assert!(matches!(
        super::candidate_input_issues_for_environment(&root, &lock, "0.15.0", &registry, "wayland"),
        Err(ReadinessError::Invariant {
            code: "environment-inventory-projection"
        })
    ));
    fs::remove_dir_all(&root)?;
    Ok(())
}

#[test]
fn inventory_missing_observations_match_null_projection_and_lock_values()
-> Result<(), Box<dyn Error>> {
    let root = temporary_fixture_root("inventory-missing");
    copy_directory(&ready_fixture_root()?, &root)?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let phase = read_json(&root.join(super::PHASE_PATH))?;
    let projection_path = root.join("evidence/wayland.json");
    let inventory_path = root.join("evidence/wayland.inventory.json");
    let mut projection = read_json(&projection_path)?;
    *projection
        .get_mut("driverVersion")
        .ok_or("projection must contain a driver version")? = Value::Null;
    fs::write(&projection_path, serde_json::to_string_pretty(&projection)?)?;
    let mut inventory = read_json(&inventory_path)?;
    *inventory
        .get_mut("driverVersion")
        .ok_or("inventory must contain a driver version")? =
        json!({"reason":"unavailable-on-host","status":"missing"});
    *inventory
        .pointer_mut("/lockProjection/sha256")
        .ok_or("inventory must bind its projection")? =
        json!(hash_file(&projection_path)?.to_string());
    fs::write(&inventory_path, serde_json::to_string_pretty(&inventory)?)?;
    let mut lock = read_json(&root.join(super::LOCK_PATH))?;
    *lock
        .pointer_mut("/referenceEnvironments/wayland-linux-x86_64/driverVersion")
        .ok_or("lock must contain a driver version")? = Value::Null;
    *lock
        .pointer_mut("/referenceEnvironments/wayland-linux-x86_64/projection/sha256")
        .ok_or("lock must bind the projection")? = json!(hash_file(&projection_path)?.to_string());
    *lock
        .pointer_mut("/referenceEnvironments/wayland-linux-x86_64/inventory/sha256")
        .ok_or("lock must bind the inventory")? = json!(hash_file(&inventory_path)?.to_string());
    assert!(matches!(
        validate_documents(&root, &lock, &phase, &registry),
        Err(ReadinessError::InvalidClaim {
            gate: "candidate-implementation"
        })
    ));
    fs::remove_dir_all(&root)?;
    Ok(())
}

#[test]
fn macos_windows_ime_accessibility_ku_does_not_block_wayland_or_x11_measurement()
-> Result<(), Box<dyn Error>> {
    let root = ready_fixture_root()?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let phase = read_json(&root.join(super::PHASE_PATH))?;
    let active_version = phase
        .get("specificationVersion")
        .and_then(Value::as_str)
        .ok_or("ready fixture phase must declare an active version")?;
    let mut lock = read_json(&root.join(super::LOCK_PATH))?;
    lock.get_mut("gatingKnownUnknowns")
        .and_then(Value::as_array_mut)
        .ok_or("ready lock must contain gating KUs")?
        .push(json!(
            "complete-ime-editing-geometry-and-accessibility-maps"
        ));
    for environment in ["wayland", "x11"] {
        let issues = super::measurement_input_issues(
            &root,
            &lock,
            active_version,
            &registry,
            environment,
            true,
            &[],
            &["integrated", "focused"],
        )?;
        assert!(
            !issues
                .iter()
                .any(|issue| issue == "complete-ime-editing-geometry-and-accessibility-maps"),
            "{environment} must not inherit the macOS/Windows-only KU: {issues:?}"
        );
    }
    for environment in ["macos", "windows"] {
        let issues = super::measurement_input_issues(
            &root,
            &lock,
            active_version,
            &registry,
            environment,
            true,
            &[],
            &["integrated", "focused"],
        )?;
        assert!(
            issues
                .iter()
                .any(|issue| issue == "complete-ime-editing-geometry-and-accessibility-maps"),
            "{environment} must retain the in-scope KU"
        );
    }
    Ok(())
}

#[test]
fn one_entrant_measurement_neither_requires_nor_fabricates_focused_scoring_evidence()
-> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = temporary_fixture_root("one-entrant-measurement");
    copy_directory(&ready_fixture_root()?, &root)?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let platform_path = root.join(super::PLATFORM_CONTRACTS_PATH);
    let mut platform = read_json(&platform_path)?;
    let focused_map = platform
        .pointer_mut("/environments/wayland/accessibilityMaps/focused")
        .and_then(Value::as_object_mut)
        .ok_or("platform fixture must contain the focused Wayland accessibility map")?;
    focused_map.insert("status".to_owned(), json!("ku-gating"));
    focused_map.insert("path".to_owned(), Value::Null);
    focused_map.insert("sha256".to_owned(), Value::Null);
    let wayland = platform
        .pointer_mut("/environments/wayland")
        .and_then(Value::as_object_mut)
        .ok_or("platform fixture must contain Wayland")?;
    wayland.insert("status".to_owned(), json!("ku-gating"));
    wayland.insert(
        "openQuestions".to_owned(),
        json!(["candidate-specific accessibility evidence"]),
    );
    fs::write(&platform_path, serde_json::to_string_pretty(&platform)?)?;

    let mut lock = read_json(&root.join(super::LOCK_PATH))?;
    *lock
        .pointer_mut("/measurementPolicy/platformContracts")
        .ok_or("lock must bind platform contracts")? =
        json!(hash_file(&platform_path)?.to_string());
    *lock
        .pointer_mut("/measurementPolicy/scoringAnchors")
        .ok_or("lock must contain scoring anchors")? = Value::Null;
    *lock
        .pointer_mut("/measurementPolicy/assessors")
        .ok_or("lock must contain assessors")? = Value::Null;
    *lock
        .pointer_mut("/qualificationSequence/enteredCandidates")
        .ok_or("lock must contain entered candidates")? = json!(["integrated"]);

    registry.validate(super::LOCK_SCHEMA, &lock)?;
    let report = validate_documents(
        &root,
        &lock,
        &read_json(&root.join(super::PHASE_PATH))?,
        &registry,
    )?;
    fs::remove_dir_all(&root)?;
    assert_eq!(report.candidate_implementation, GateStatus::Ready);
    assert_eq!(report.measurement, GateStatus::Ready);
    Ok(())
}

#[test]
fn two_entrant_measurement_rejects_a_missing_scoring_or_assessor_digest()
-> Result<(), Box<dyn Error>> {
    let root = ready_fixture_root()?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let phase = read_json(&root.join(super::PHASE_PATH))?;
    for field in ["scoringAnchors", "assessors"] {
        let mut lock = read_json(&root.join(super::LOCK_PATH))?;
        *lock
            .pointer_mut(&format!("/measurementPolicy/{field}"))
            .ok_or("ready lock must contain scoring inputs")? = Value::Null;
        assert!(registry.validate(super::LOCK_SCHEMA, &lock).is_err());
        assert!(matches!(
            validate_documents(&root, &lock, &phase, &registry),
            Err(ReadinessError::InvalidClaim {
                gate: "measurement"
            })
        ));
    }
    Ok(())
}

#[test]
fn wayland_source_admission_verifies_canonical_staged_inputs() -> Result<(), Box<dyn Error>> {
    let root = temporary_fixture_root("wayland-staged-inputs");
    copy_directory(&ready_fixture_root()?, &root)?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let lock = read_json(&root.join(super::LOCK_PATH))?;
    for field in [
        "sampleValidityRules",
        "fuzzCorpora",
        "securityPatchRehearsal",
    ] {
        let path = super::staged_policy_path(field)?;
        let staged_file = root.join(path);
        let bytes = fs::read(&staged_file)?;
        fs::write(&staged_file, b"changed staged bytes")?;
        assert!(
            matches!(
                super::candidate_input_issues_for_environment(
                    &root, &lock, "0.15.0", &registry, "wayland"
                ),
                Err(ReadinessError::Digest(DigestError::DigestMismatch { .. }))
            ),
            "{field}"
        );

        fs::remove_file(&staged_file)?;
        assert!(
            matches!(
                super::candidate_input_issues_for_environment(
                    &root, &lock, "0.15.0", &registry, "wayland"
                ),
                Err(ReadinessError::Digest(DigestError::MissingFile { .. }))
            ),
            "{field}"
        );
        fs::write(staged_file, bytes)?;
    }
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn partial_wayland_claims_validate_independently_and_reject_unresolved_inventory()
-> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = temporary_fixture_root("partial-wayland");
    copy_directory(&ready_fixture_root()?, &root)?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let phase = read_json(&root.join(super::PHASE_PATH))?;
    let mut lock = read_json(&root.join(super::LOCK_PATH))?;
    for key in ["x11-linux-x86_64", "macos-arm64", "windows-x86_64"] {
        let environment = lock
            .pointer_mut(&format!("/referenceEnvironments/{key}"))
            .and_then(Value::as_object_mut)
            .ok_or("ready lock must contain every environment")?;
        environment.insert("candidateImplementationReady".to_owned(), json!(false));
        environment.insert("measurementReady".to_owned(), json!(false));
        for field in [
            "minimumVersion",
            "hardwareId",
            "gpuId",
            "driverVersion",
            "systemPackageLockDigest",
        ] {
            environment.insert(field.to_owned(), Value::Null);
        }
        for binding in ["projection", "inventory"] {
            environment.insert(binding.to_owned(), json!({"path": null, "sha256": null}));
        }
    }

    let wayland_issues = super::candidate_input_issues_for_environment(
        &root, &lock, "0.15.0", &registry, "wayland",
    )?;
    let x11_issues =
        super::candidate_input_issues_for_environment(&root, &lock, "0.15.0", &registry, "x11")?;
    assert!(wayland_issues.is_empty(), "{wayland_issues:?}");
    assert!(!x11_issues.is_empty());
    let report = validate_documents(&root, &lock, &phase, &registry)?;
    assert!(matches!(
        report.candidate_implementation,
        GateStatus::Open(_)
    ));
    assert!(matches!(report.measurement, GateStatus::Open(_)));

    *lock
        .pointer_mut("/referenceEnvironments/wayland-linux-x86_64/measurementReady")
        .ok_or("Wayland must declare measurement readiness")? = json!(false);
    for binding in ["projection", "inventory"] {
        let mut unbound = lock.clone();
        *unbound
            .pointer_mut(&format!(
                "/referenceEnvironments/wayland-linux-x86_64/{binding}"
            ))
            .ok_or("ready Wayland environment must contain capture bindings")? =
            json!({"path": null, "sha256": null});
        assert!(registry.validate(super::LOCK_SCHEMA, &unbound).is_err());
        assert!(matches!(
            validate_documents(&root, &unbound, &phase, &registry),
            Err(ReadinessError::Invariant {
                code: "candidate-environment-capture-binding"
            })
        ));
    }
    fs::remove_dir_all(&root)?;
    Ok(())
}

#[test]
fn candidate_neutral_wayland_admission_does_not_admit_candidate_specific_open_maps()
-> Result<(), Box<dyn Error>> {
    if skip_on_unsupported_host()? {
        return Ok(());
    }
    let root = temporary_fixture_root("candidate-specific-platform");
    copy_directory(&ready_fixture_root()?, &root)?;
    let registry = schema::compile_workspace(&workspace_root()?)?;
    let phase = read_json(&root.join(super::PHASE_PATH))?;
    let platform_path = root.join(super::PLATFORM_CONTRACTS_PATH);
    let mut platform = read_json(&platform_path)?;
    let integrated_map = platform
        .pointer_mut("/environments/wayland/accessibilityMaps/integrated")
        .and_then(Value::as_object_mut)
        .ok_or("platform fixture must contain the integrated Wayland accessibility map")?;
    integrated_map.insert("status".to_owned(), json!("ku-gating"));
    integrated_map.insert("path".to_owned(), Value::Null);
    integrated_map.insert("sha256".to_owned(), Value::Null);
    let wayland = platform
        .pointer_mut("/environments/wayland")
        .and_then(Value::as_object_mut)
        .ok_or("platform fixture must contain Wayland")?;
    wayland.insert("status".to_owned(), json!("ku-gating"));
    wayland.insert(
        "openQuestions".to_owned(),
        json!(["candidate-specific accessibility evidence"]),
    );
    fs::write(&platform_path, serde_json::to_string_pretty(&platform)?)?;

    let mut lock = read_json(&root.join(super::LOCK_PATH))?;
    *lock
        .pointer_mut("/measurementPolicy/platformContracts")
        .ok_or("lock must bind platform contracts")? =
        json!(hash_file(&platform_path)?.to_string());
    let wayland_issues = super::candidate_input_issues_for_environment(
        &root, &lock, "0.15.0", &registry, "wayland",
    )?;
    assert!(wayland_issues.is_empty(), "{wayland_issues:?}");
    assert!(matches!(
        validate_documents(&root, &lock, &phase, &registry),
        Err(ReadinessError::InvalidClaim {
            gate: "measurement"
        })
    ));
    fs::remove_dir_all(&root)?;
    Ok(())
}

#[test]
fn inventory_companions_require_the_projection_name_and_complete_wayland_interfaces()
-> Result<(), Box<dyn Error>> {
    let registry = schema::compile_workspace(&workspace_root()?)?;
    for name in [
        "partial-protocol",
        "absent-protocol",
        "wrong-companion-name",
    ] {
        let root = temporary_fixture_root(name);
        copy_directory(&ready_fixture_root()?, &root)?;
        let phase = read_json(&root.join(super::PHASE_PATH))?;
        let mut lock = read_json(&root.join(super::LOCK_PATH))?;
        let inventory_path = root.join("evidence/wayland.inventory.json");
        if name == "wrong-companion-name" {
            let wrong_path = root.join("evidence/wayland-inventory.json");
            fs::copy(&inventory_path, &wrong_path)?;
            *lock
                .pointer_mut("/referenceEnvironments/wayland-linux-x86_64/inventory/path")
                .ok_or("Wayland must bind an inventory path")? =
                json!("evidence/wayland-inventory.json");
        } else {
            let mut inventory = read_json(&inventory_path)?;
            if name == "partial-protocol" {
                *inventory
                    .pointer_mut("/protocolVersion/value")
                    .ok_or("protocol observation must contain a value")? =
                    json!("wayland-wl_compositor-6-wl_shm-1");
            } else {
                *inventory
                    .get_mut("protocolVersion")
                    .ok_or("inventory must contain protocolVersion")? =
                    json!({"status":"missing","reason":"source-unavailable"});
            }
            fs::write(&inventory_path, serde_json::to_string_pretty(&inventory)?)?;
            *lock
                .pointer_mut("/referenceEnvironments/wayland-linux-x86_64/inventory/sha256")
                .ok_or("Wayland must bind an inventory digest")? =
                json!(hash_file(&inventory_path)?.to_string());
        }
        let result = validate_documents(&root, &lock, &phase, &registry);
        fs::remove_dir_all(&root)?;
        let expected = if name == "wrong-companion-name" {
            "environment-inventory-name"
        } else {
            "environment-inventory-document"
        };
        assert!(
            matches!(result, Err(ReadinessError::Invariant { code }) if code == expected),
            "{name}: {result:?}"
        );
    }
    Ok(())
}

#[test]
fn producer_inventory_value_matches_the_private_lock_reader_contract() -> Result<(), Box<dyn Error>>
{
    let observed = |value: &str| InventoryValue::observed(value.to_owned());
    let system_package_lock = SystemPackageLock::from_records(vec![SystemPackage::new(
        "synthetic-package".to_owned(),
        "1.0".to_owned(),
    )?])?;
    let inventory = EnvironmentInventory::new(
        EnvironmentId::Wayland,
        EnvironmentFields {
            operating_system: observed("nixos-26.11")?,
            minimum_version: InventoryValue::missing(MissingReason::NotDeclaredByLock),
            architecture: observed("x86_64")?,
            hardware_id: observed("hardware")?,
            gpu_id: observed("gpu")?,
            driver_version: observed("driver")?,
            compiler_identity: observed("compiler")?,
            sdk_identity: observed("sdk")?,
            rust_toolchain: observed("rust-1.98.0")?,
            compositor: observed("Hyprland")?,
            session: observed("wayland")?,
            protocol_version: observed(
                "wayland-wl_compositor-6-wl_shm-1-wl_seat-9-wl_output-4-xdg_wm_base-6-zwp_linux_dmabuf_v1-5-wp_viewporter-1-wp_fractional_scale_manager_v1-1",
            )?,
            system_package_lock,
        },
    )?;
    let projection_path = RepositoryPath::parse("evidence/wayland.json")?;
    let projection_sha256: Sha256Digest =
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".parse()?;
    let artifact = inventory.inventory_value(&projection_path, &projection_sha256);

    assert!(super::validate_environment_inventory_document(
        "wayland", &artifact
    ));
    assert!(!super::validate_environment_inventory_document(
        "x11", &artifact
    ));

    let mut wrong_digest = artifact.clone();
    *wrong_digest
        .pointer_mut("/systemPackageLock/digest/value")
        .ok_or("producer inventory must contain a package digest")? = json!("0".repeat(64));
    assert!(!super::validate_environment_inventory_document(
        "wayland",
        &wrong_digest
    ));

    let mut empty_packages = artifact.clone();
    let empty_records = oxyflut_qualification::evidence::canonical_json_bytes(&json!([]))?;
    let empty_digest = oxyflut_qualification::hash::hash_reader(empty_records.as_slice())?;
    *empty_packages
        .get_mut("systemPackageLock")
        .ok_or("producer inventory must contain a package lock")? = json!({
        "digest": {"status": "observed", "value": empty_digest.to_string()},
        "packages": [],
    });
    assert!(!super::validate_environment_inventory_document(
        "wayland",
        &empty_packages
    ));
    *empty_packages
        .pointer_mut("/systemPackageLock/digest")
        .ok_or("producer inventory must contain a package digest")? =
        json!({"status": "missing", "reason": "not-installed"});
    assert!(super::validate_environment_inventory_document(
        "wayland",
        &empty_packages
    ));

    let mut partial_package = artifact.clone();
    *partial_package
        .pointer_mut("/systemPackageLock/packages/0/version")
        .ok_or("producer inventory must contain a package version")? =
        json!({"status":"missing","reason":"not-installed"});
    assert!(!super::validate_environment_inventory_document(
        "wayland",
        &partial_package
    ));

    let mut missing_package = artifact;
    *missing_package
        .pointer_mut("/systemPackageLock/packages/0/version")
        .ok_or("producer inventory must contain a package version")? =
        json!({"status":"missing","reason":"not-installed"});
    *missing_package
        .pointer_mut("/systemPackageLock/digest")
        .ok_or("producer inventory must contain a package digest")? =
        json!({"status":"missing","reason":"not-installed"});
    assert!(super::validate_environment_inventory_document(
        "wayland",
        &missing_package
    ));
    Ok(())
}

#[test]
fn schema_wayland_required_interfaces_match_the_lock_reader_floor() -> Result<(), Box<dyn Error>> {
    let schema = read_json(
        &workspace_root()?.join("qualification/data-models/qualification-lock.schema.json"),
    )?;
    let patterns = schema
        .pointer(
            "/$defs/interfaceSetCompleteness/then/properties/protocolVersion/properties/value/allOf",
        )
        .and_then(Value::as_array)
        .ok_or("qualification lock schema must contain interfaceSetCompleteness")?;
    let interfaces = patterns
        .iter()
        .filter_map(|pattern| {
            pattern
                .get("pattern")
                .and_then(Value::as_str)?
                .strip_prefix("(^|-)")?
                .strip_suffix("-[0-9]+")
        })
        .collect::<Vec<_>>();
    assert_eq!(
        interfaces,
        super::SCHEMA_WAYLAND_REQUIRED_INTERFACES.to_vec()
    );
    Ok(())
}
