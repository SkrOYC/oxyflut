# Epic E: Specification landings and Linux readiness

- **Status:** Active.
- **Total effort:** 85 points.
- **Plane:** Qualification.
- **Disjointness:** This epic owns the listed qualification specifications, fixtures, evidence, lock inputs, and `xtask` files. It excludes `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates.
- **Boundary:** This epic lands the nonblocked reconciliation checklist rows and prepares per-environment candidate-adapter readiness. It does not collect comparative measurements, select a rendering substrate, or promote Phase 3B.

Every ticket that changes the active lock also owns the affected current synthetic references and digest sidecars under `qualification/fixtures/`. Refresh those references in the same change and preserve the bytes of historical evidence and immutable snapshots. Run `contracts validate` and the affected fixture tests after each active lock write.

## Tickets

#### OXY-E001 Reassign readiness-input owners

- **Type:** Chore
- **Effort:** 2
- **Dependencies:** None
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `crates/oxyflut-qualification/src/readiness.rs`
  - `xtask/src/commands/lock_tests.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if an owner or binding lacks an approved Stage 3 definition; route the gap to Stage 3."
- **Description:** Apply T5.2a. Reassign the named `POLICY_FIELDS` and `KNOWN_UNKNOWN_BINDINGS` owners without changing their enforcing-check names or the historical report assertions.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
POLICY_FIELDS, KNOWN_UNKNOWN_BINDINGS, candidate_report_lines_are_stable_and_content_free, and staged_input_registry_binds_every_pathless_measurement_policy_digest preserve their stated checks while assigning the checklist owners.
```

#### OXY-E002 Land foundational schema and inventory types

- **Type:** Feature
- **Effort:** 3
- **Dependencies:** None
- **Category:** Feature-Evolution
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/data-models/capability-traceability.schema.json`
  - `.constitution/tech-spec/data-models/specification-phase.schema.json`
  - `.constitution/tech-spec/data-models/raw-measurement.schema.json`
  - `.constitution/tech-spec/data-models/ingress-inventory.schema.json`
  - `xtask/src/contracts/schema.rs`
  - `xtask/src/contracts/traceability/mod.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if a physical contract-test location or typed evidence reference lacks an approved Stage 3 definition; route the gap to Stage 3."
- **Description:** Apply the remaining T1.1 changes. Land the approved traceability, promotion-evidence, raw-measurement, and ingress-inventory shapes with any affected active fixtures. OXY-E011 owns the v6 lock's environment-inventory binding for T1.6.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
discover_contract_instances validates self-declared raw measurements and traceability contract-test locations. The ingress-inventory fixture corpus passes.
```

#### OXY-E003 Land semantic-role schemas and fixture corpora

- **Type:** Feature
- **Effort:** 3
- **Dependencies:** OXY-E002
- **Category:** Feature-Evolution
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/data-models/semantic-role-registry.schema.json` (proposed in SPK-B001, not committed)
  - `.constitution/tech-spec/data-models/semantic-role-registry-snapshot.schema.json` (proposed in SPK-B001, not committed)
  - `qualification/fixtures/contracts/semantic-role-registry/` (proposed in SPK-B001, not committed)
  - `qualification/fixtures/contracts/semantic-role-registry-snapshot/` (proposed in SPK-B001, not committed)
  - `xtask/src/contracts/schema.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if the schema and fixture-directory sets cannot land together; route the gap to Stage 3."
- **Description:** Apply T1.2 and T2.1 as one schema and corpus migration. Add valid and invalid registry and snapshot fixtures with expected sidecars. Advance the schema count from 18 to 20.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
run_fixture_corpus accepts the semantic-role registry and snapshot directory sets only when each schema has the required valid and invalid corpus.
```

#### OXY-E005 Preserve macOS, Wayland, and X11 external fixtures

- **Type:** Chore
- **Effort:** 5
- **Dependencies:** None
- **Category:** Dependency-Upgrade
- **Scope (In-Scope Files):**
  - `qualification/fixtures/external-contracts/macos/` (proposed in SPK-B001, not committed)
  - `qualification/fixtures/external-contracts/wayland/` (proposed in SPK-B003, not committed)
  - `qualification/fixtures/external-contracts/x11/` (proposed in SPK-B004, not committed)
  - `xtask/src/commands/external_contracts.rs`
  - `xtask/src/commands/external_contracts_tests.rs`
- **Scope (Out-of-Scope Files):**
  - `qualification/fixtures/external-contracts/windows/` (proposed in SPK-B002, not committed; don't touch), `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- external-contracts verify`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if a canonical upstream byte source is unavailable or its license data is incomplete; preserve no proxy body and record the blocked source."
  - "STOP if a sidecar or its sibling digest differs from canonical source bytes; reject the fixture."
- **Description:** Apply T2.6.1-T2.6.2. Use the permitted network fetch to preserve the macOS canonical-URL-list fixtures, 11 Wayland fixtures, and 15 X11 fixtures as regular files with `<FIXTURE>.source.json` sidecars. Keep the Windows excerpt set outside this ticket.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
external-contracts verify accepts each expected macOS, Wayland, and X11 fixture set only when every regular fixture has a valid sidecar. The validator rejects a missing sidecar, a mismatched sibling digest, an extra fixture, a missing fixture, a noncanonical retrieval URL, or incomplete license data.
```

#### OXY-E006 Capture the Wayland reference-environment projection

- **Type:** Chore
- **Effort:** 3
- **Dependencies:** OXY-E011
- **Category:** DX
- **Scope (In-Scope Files):**
  - `qualification/fixtures/environments/wayland/`
  - `qualification/fixtures/environments/wayland-*/`
  - `qualification/evidence/environments/wayland/`
  - `qualification/tools/native-contract-toolchain.json`
  - `.constitution/tech-spec/contracts/qualification-lock.json`
  - `.constitution/tech-spec/data-models/qualification-lock.schema.json`
  - `qualification/fixtures/contracts/qualification-lock/`
  - `crates/oxyflut-qualification/src/environment.rs`
  - `xtask/src/commands/environment/linux.rs`
  - `xtask/src/commands/environment/linux_tests.rs`
  - `xtask/src/commands/environment/wayland.rs`
  - `xtask/src/commands/environment/mod.rs`
  - `xtask/src/contracts/readiness.rs`
  - `xtask/src/commands/lock.rs`
  - `xtask/src/commands/lock_tests.rs`
  - `crates/oxyflut-qualification/src/readiness.rs`
- **Scope (Out-of-Scope Files):**
  - `qualification/fixtures/environments/macos/`, `qualification/fixtures/environments/windows/`, `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `devenv shell -- nix shell github:NixOS/nixpkgs/56c02bc00adcf003215cc4bd996d6efaf4cff188#wayland-utils --command cargo +1.98.0 run -p xtask -- environment inspect --environment wayland --output qualification/evidence/environments/wayland/projection.json`
- **Expected Success Output:** `exit 0`, `projection.json` and `projection.inventory.json`, followed by a successful `contracts validate` check of their v6 lock binding.
- **STOP Conditions:**
  - "STOP if a capture is not from `thinkpadp14s`, or if it lacks a Nix system-closure digest; do not substitute an Ubuntu package snapshot."
  - "STOP if a required observed Wayland compositor, protocol, or interface version is absent. Keep the Wayland minimum-version requirement open."
  - "STOP if a resolved tool lacks an exact matching record in `qualification/tools/native-contract-toolchain.json`; retain the gate as open."
  - "STOP if the pinned `wayland-info` capture is incomplete or exceeds 256 KiB. Keep the Wayland floor open and route an insufficient bound to Stage 3."
- **Description:** Apply the Wayland parts of T3.3c and T7.2 after OXY-E011 migrates the active lock. Capture typed compositor, protocol, and complete advertised interface versions on `thinkpadp14s`. Preserve the NixOS, AMD Renoir, and Hyprland identities. Record the byte count of complete `wayland-info` stdout alongside `projection.inventory.json` and verify that it fits within 256 KiB. Record the NixOS system-closure `narHash` from `nix path-info --json /run/current-system` in the companion inventory and bind its SHA-256 as `systemPackageLockDigest`. Freeze the observed Wayland version set as `minimumVersion` after the v6 validation passes. Clear only the Wayland minimum-version requirement. Update the v6 shape, fixtures, and readers together if the collector requires additional typed fields.
- **Acceptance:**
  - **Mode:** hitl_sil
  - **Evidence:**

```text
validate_lock_environment_projection accepts the Wayland projection and companion inventory against v6. It rejects missing, partial, or mismatched versions, invalid closure proof, and unclassified tools. The capture clears only the Wayland minimum-version requirement. The X11, macOS, and Windows requirements remain open and all readiness flags stay false.
The complete pinned wayland-info capture on thinkpadp14s fits within 256 KiB. The oversized_wayland_response_reports_inventory_exceeds_bound test confirms that a truncated response with a parseable prefix yields inventory-exceeds-bound and cannot supply the protocol observation required to freeze the floor.
```

#### OXY-E007 Define and publish the approved capability baseline

- **Type:** Feature
- **Effort:** 3
- **Dependencies:** OXY-E002, OXY-E011
- **Category:** Feature-Evolution
- **Scope (In-Scope Files):**
  - `qualification/fixtures/baselines/approved-capability-baseline.json`
  - `qualification/evidence/baselines/`
  - `.constitution/tech-spec/contracts/qualification-lock.json`
  - `xtask/src/commands/baseline.rs`
  - `xtask/src/commands/lock_tests.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- baseline validate --input INPUT_PATH --output OUTPUT_PATH`
- **Expected Success Output:** `exit 0` and a canonical baseline artifact with its provenance sidecar.
- **STOP Conditions:**
  - "STOP if the project owner has not recorded approval in the baseline provenance fields; do not bind the baseline to the lock."
  - "STOP if the baseline does not contain exactly the approved 52-capability candidate-neutral set; reject publication."
- **Description:** Create the approved 52-capability candidate-neutral baseline. Validate its input with `cargo +1.98.0 run -p xtask -- baseline validate --input INPUT_PATH`, publish the canonical artifact with `cargo +1.98.0 run -p xtask -- baseline validate --input INPUT_PATH --output OUTPUT_PATH`, record project-owner approval in provenance, and bind the published digest as `measurementPolicy.capabilityBaseline`. Store the provenance sidecar in `qualification/evidence/baselines/`, a subdirectory of the `qualification/evidence/` target structure in Stage 3 guidelines.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
baseline validate accepts the approved 52-capability input and the published canonical artifact. The provenance sidecar binds the source and published digests, and lock validation rejects synthetic, unapproved, partial, or mismatched baseline references.
```

#### OXY-E008 Set Wayland candidate-adapter readiness

- **Type:** Chore
- **Effort:** 3
- **Dependencies:** OXY-E005, OXY-E006, OXY-E007, OXY-E015, OXY-E020, OXY-E021, OXY-E024, OXY-G008
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/contracts/qualification-lock.json`
  - `qualification/fixtures/readiness/complete.synthetic.json`
  - `qualification/fixtures/readiness/invalid.json`
  - `qualification/fixtures/readiness/cleared-without-evidence.json`
  - `xtask/src/commands/lock.rs`
  - `xtask/src/commands/lock_tests.rs`
  - `xtask/src/contracts/readiness.rs`
  - `crates/oxyflut-qualification/src/readiness.rs`
- **Scope (Out-of-Scope Files):**
  - `qualification/fixtures/environments/macos/`, `qualification/fixtures/environments/windows/`, `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- lock status --gate candidate-implementation --environment wayland`
- **Expected Success Output:** Wayland exits `0`. X11, macOS, and Windows exit `2` while their candidate-implementation gates remain open.
- **STOP Conditions:**
  - "STOP if a required Wayland pre-implementation input remains a KU or has a digest mismatch. Keep the Wayland gate open."
  - "STOP if the readiness change would claim measurementReady, a provisional selection, or a final selection."
- **Description:** Verify the resolved Wayland prerequisites, including the approved baseline, validated workload, frozen Wayland floor and projection, external fixtures, v6 policy, active specification version, fuzz corpus, security-patch record, and null-substrate result. Verify the cap against its archived lock and compare the inputs already frozen in the active lock. Verify the shared layout and runner revision. Bind that identity and the result, then set `candidateImplementationReady` for Wayland. This gate unblocks OXY-F003 independently of X11 capture and readiness.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
Wayland candidate-implementation status exits 0 with the valid bound cap evidence. X11, macOS, and Windows status exit 2. Tampered, missing, or mismatched cap evidence keeps Wayland open. Every measurement gate remains open.
```

#### OXY-E009 Land the accessibility-map schema and corpus migration

- **Type:** Feature
- **Effort:** 3
- **Dependencies:** OXY-E003
- **Category:** Feature-Evolution
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/data-models/accessibility-map.schema.json`
  - `qualification/fixtures/contracts/accessibility-map/`
  - `qualification/fixtures/contracts/migration/accessibility-map-v5-to-v6.input.json` (proposed in SPK-B001, not committed)
  - `qualification/fixtures/contracts/migration/accessibility-map-v5-to-v6.expected.json` (proposed in SPK-B001, not committed)
  - `xtask/src/contracts/schema.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if keyed-role provenance or text-layout generation needs a term or contract absent from Stage 3; route the gap to Stage 3."
- **Description:** Apply T1.3 and T2.2 as one schema and corpus migration. Add keyed forward roles, registry provenance, text-layout generation, supersession coverage, and the required migration pair.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
ACCESSIBILITY_MAP_SCHEMA, run_fixture_corpus, discover_contract_instances, and validate_migration_fixture accept the v6 corpus and reject invalid keyed-role, provenance, and migration inputs.
```

#### OXY-E010 Land the layout prequalification schemas, corpus, and validator

- **Type:** Feature
- **Effort:** 5
- **Dependencies:** OXY-E003, OXY-E011
- **Category:** Feature-Evolution
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/data-models/layout-qualification-record.schema.json` (proposed in SPK-B005, not committed)
  - `.constitution/tech-spec/data-models/layout-prequalification-run.schema.json` (proposed in SPK-B005, not committed)
  - `.constitution/tech-spec/data-models/layout-prequalification-suite.schema.json` (proposed in SPK-B005, not committed)
  - `qualification/fixtures/contracts/layout-qualification-record/` (proposed in SPK-B005, not committed)
  - `qualification/fixtures/contracts/layout-prequalification-run/` (proposed in SPK-B005, not committed)
  - `qualification/fixtures/contracts/layout-prequalification-suite/` (proposed in SPK-B005, not committed)
  - `qualification/fixtures/layout-prequalification/` (proposed in SPK-B005, not committed)
  - `xtask/src/commands/layout_prequalification.rs`
  - `xtask/src/commands/mod.rs`
  - `xtask/src/contracts/schema.rs`
  - `xtask/src/main.rs`
  - `xtask/tests/cli_output.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- layout-prequalification validate --lock LOCK_PATH --corpus CORPUS_PATH --suite-schema SUITE_SCHEMA_PATH --suite SUITE_PATH --output RESULT_PATH`
- **Expected Success Output:** `exit 0` and one schema-valid suite result at `RESULT_PATH` for the valid fixture. Each invalid fixture exits `1`. The supplied lock stays unchanged.
- **STOP Conditions:**
  - "STOP if the null-substrate candidate shape or nullable paint-submission field lacks an approved Stage 3 schema definition; route the gap to Stage 3."
- **Description:** Apply T1.5, T2.3, T2.5, and T3.4b after OXY-E011 lands the authoritative v6 lock schema. Register `layout-prequalification validate` in `CommandRoute`, `dispatch`, and `execute`, and cover the route in the dispatcher tests. Add the three schemas and their corpora, and advance the schema count from 20 to 23. Classify the custom fixture directory separately from schema corpora. Implement the six-tuple Wayland matrix and the null paint arithmetic in ADR-0011. Exercise the public command with a synthetic snapshot validated against the committed v6 lock schema. Bind the fixture corpus and revised schema bytes in that snapshot so validation can run before OXY-E022 binds the artifacts in the active lock.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
The schema corpus passes with schema_count=23. The dispatcher preserves the command's arguments. The public layout-prequalification validate command accepts the complete six-tuple synthetic suite with a snapshot that passes the committed v6 lock schema. It exits 1 for a snapshot that violates the v6 schema even when the suite binds the matching snapshot digest.
The custom validator rejects a missing, duplicate, extra, failed, or mismatched tuple. It rejects unbound snapshot, source, host, flags, or schema bytes, missing frames or transactions, non-null paint, and altered aggregates or percentiles.
```

#### OXY-E011 Migrate the qualification lock and its fixture corpus

- **Type:** Feature
- **Effort:** 5
- **Dependencies:** OXY-E001, OXY-E002
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/contracts/qualification-lock.json`
  - `.constitution/tech-spec/data-models/qualification-lock.schema.json`
  - `qualification/fixtures/contracts/qualification-lock/`
  - `qualification/fixtures/contracts/migration/qualification-lock-v5-to-v6.input.json` (proposed in SPK-B005, not committed)
  - `qualification/fixtures/contracts/migration/qualification-lock-v5-to-v6.expected.json` (proposed in SPK-B005, not committed)
  - `qualification/fixtures/contracts/supersession.json`
  - `qualification/fixtures/readiness/`
  - `qualification/fixtures/contracts/readiness/`
  - `qualification/fixtures/contracts/{ci-invocation,qualification-evidence,raw-measurement}/`
  - `qualification/fixtures/{measurements,sample-validity}/`
  - `crates/oxyflut-qualification/src/readiness.rs`
  - `xtask/src/contracts/{digests,readiness,readiness_tests}.rs`
  - `xtask/src/contracts/schema.rs`
  - `xtask/src/commands/{environment/mod,lock,lock_tests}.rs`
  - `xtask/src/toolchain/lock.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if a lock field, migration pair, or readiness fixture lacks an approved v6 definition; route the gap to Stage 3."
- **Description:** Apply T1.4, T1.6, and T2.4 after OXY-E001 reassigns readiness-input owners and OXY-E002 lands the inventory types. Migrate the active lock, schema, v5-to-v6 fixture pair, and dependent readiness, projection, schema, and tool readers together. Rebind the fixtures and sidecars that must resolve the new active lock bytes. Preserve immutable historical evidence with its original lock reference. Type the layout and inventory bindings and both declared sequences. Convert the global version requirements to per-environment requirements in both KU sets. Keep all readiness flags false and preserve unresolved inputs. Leave the five layout artifact digests unbound in the active lock until OXY-E022 can bind the artifacts and the schemas from OXY-E010.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
contracts validate and the workspace tests accept the active v6 lock and regenerated fixtures and sidecars with all readiness flags false and the five layout artifact digests set to null. run_fixture_corpus accepts schema-valid v6 fixtures and rejects v5 as an active lock, missing layout fields, and inconsistent environments. validate_migration_fixture maps the preserved v5 input to the expected v6 output with every unresolved environment still open.
```

#### OXY-E012 Land semantic-role contracts and the registry artifact

- **Type:** Feature
- **Effort:** 3
- **Dependencies:** OXY-E009, OXY-E011
- **Category:** Feature-Evolution
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/contracts/semantic-role-registry.json` (proposed in SPK-B001, not committed)
  - `.constitution/tech-spec/contracts/capability-traceability.json`
  - `.constitution/tech-spec/contracts/oxyflut-public.rs`
  - `.constitution/tech-spec/contracts/oxyflut-substrate.rs`
  - `.constitution/tech-spec/contracts/oxyflut-substrate.h`
  - `qualification/fixtures/external-contracts/accessibility/candidate-neutral-role-registry.json` (proposed in SPK-B001, not committed)
  - `qualification/fixtures/external-contracts/accessibility/candidate-neutral-role-registry.json.sha256` (proposed in SPK-B001, not committed)
  - `xtask/src/contracts/schema.rs`
  - `xtask/src/contracts/traceability/edges.rs`
  - `xtask/src/contracts/traceability/validation.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if a generated symbol, registry value, or physical test location differs across the approved contracts; route the gap to Stage 3."
- **Description:** Apply T3.1, T3.1a, and T7.1. Bind CAP-SEM to the registry, generate matching role definitions in every approved contract, and preserve the candidate-neutral registry artifact and digest outside the upstream-fixture convention. Advance the committed-instance count from six to seven with the registry instance.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
discover_contract_instances, validate_required_symbol_edges, and the generated-role contract test require every registry name and code in each approved contract and the candidate-neutral registry artifact.
```

#### OXY-E013 Land the platform-contract baseline

- **Type:** Feature
- **Effort:** 3
- **Dependencies:** OXY-E005
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/contracts/platform-contracts.json`
  - `.constitution/tech-spec/stack.md`
  - `xtask/src/contracts/traceability/validation.rs`
  - `xtask/src/contracts/traceability/tests.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if a platform row references a fixture that T2.6.1-T2.6.2 did not preserve; return to OXY-E005."
- **Description:** Apply T3.2 after external-fixture preservation. Land the macOS retentions, Windows edits, Wayland replacement, X11 edits, aligned GTK and AT-SPI rows, and retained Orca gate without claiming unavailable Windows canonical capture.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
validate_platform_baseline accepts only platform-contract references backed by the preserved macOS, Wayland, and X11 fixture sets and rejects a missing or mismatched reference.
```

#### OXY-E014 Land layout public-contract and inventory changes

- **Type:** Feature
- **Effort:** 3
- **Dependencies:** OXY-E010
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/contracts/oxyflut-public.rs`
  - `.constitution/tech-spec/contracts/oxyflut-qualification.rs`
  - `.constitution/tech-spec/adrs/ADR-0005-platform-hosts.md`
  - `.constitution/tech-spec/data-models/README.md`
  - `xtask/src/commands/contracts.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if a public field, harness operation, or inventory compatibility rule lacks an approved Stage 3 contract; route the gap to Stage 3."
- **Description:** Apply T3.4, T3.4a, and T3.4d. Add `attempted_ordinary_visits`, `LayoutTransactionCounters`, and `CandidateProbe::run_layout_fixture`; add the external-client Rust-contract assertion; update the platform-host ADR text; and update the durable-data inventory.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
The rust-contract family constructs LayoutResult with attempted_ordinary_visits and type-checks CandidateProbe::run_layout_fixture. The schema inventory lists the layout and semantic-role records with their approved compatibility rules.
```

#### OXY-E015 Land lock policy bindings and per-environment status

- **Type:** Feature
- **Effort:** 5
- **Dependencies:** OXY-E002, OXY-E006, OXY-E007, OXY-E011, OXY-E013, OXY-E021, OXY-E022
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/contracts/qualification-lock.json`
  - `qualification/fixtures/readiness/complete.synthetic.json`
  - `qualification/fixtures/readiness/invalid.json`
  - `qualification/fixtures/readiness/cleared-without-evidence.json`
  - `crates/oxyflut-qualification/src/readiness.rs`
  - `xtask/src/contracts/readiness.rs`
  - `xtask/src/contracts/readiness_tests.rs`
  - `xtask/src/toolchain/lock.rs`
  - `xtask/src/commands/lock.rs`
  - `xtask/src/commands/lock_tests.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if a readiness rule needs an unapproved lock v6 field, fixture, or assertion; route the gap to Stage 3."
  - "STOP if a one-candidate provisional selection would require scoringAnchors or assessors at candidate-implementation readiness; apply the ADR-0011 rule instead."
- **Description:** Complete T3.3, T3.3a, T3.3b, T3.3d, and T3.3e against the active v6 lock from OXY-E011. Bind the staged policy inputs and enforce the platform rows applicable to the requested environment and gate. Candidate-implementation status requires the applicable candidate-neutral platform rows. Candidate-dependent evidence stays required at its measurement or qualification gate. Implement per-environment status for `candidate-implementation` and `measurement`. Require `scoringAnchors` and `assessors` at measurement readiness only when two substrate candidates enter qualification.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
A synthetic Wayland-ready fixture remains ready with open later-environment rows and unresolved candidate-only accessibility mapping. The gates reject missing Wayland prerequisites and missing candidate evidence when it becomes applicable. Each status command returns 0 for ready, 2 for valid but open, and 1 for invalid. Without --environment it reports all environments and returns 2 if any gate is open. The active lock remains open.
```

#### OXY-E016 Land migration notes, advisory policy, and baseline ownership

- **Type:** Chore
- **Effort:** 3
- **Dependencies:** OXY-E001
- **Category:** Dependency-Upgrade
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/changelog.md`
  - `.constitution/tech-spec/guidelines.md`
  - `.constitution/tech-spec/data-models/README.md`
  - `devenv.nix`
  - `devenv.lock`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if an advisory database source, digest, refresh authority, or cadence is absent; retain advisory validation as blocked."
- **Description:** Apply T3.5, including T3.5b, T3.5c, T3.5d, and T3.5e. Record the accessibility-map and qualification-lock migrations, bind the offline RustSec advisory database and refresh policy, and record the Stage 3 schema-and-typing and Stage 4 workload-and-scoring-anchor ownership split.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
baseline validate, measurement validate, generate_templates, and digests::validate_workspace preserve the migration and ownership records. The advisory command remains blocked until its pinned offline database and refresh policy validate.
```

#### OXY-E017 Reconcile known-unknown arrays and readiness assertions

- **Type:** Chore
- **Effort:** 3
- **Dependencies:** OXY-E015
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/contracts/qualification-lock.json`
  - `qualification/fixtures/readiness/invalid.json`
  - `qualification/fixtures/readiness/cleared-without-evidence.json`
  - `crates/oxyflut-qualification/src/readiness.rs`
  - `xtask/src/commands/lock_tests.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if a changed KU lacks a named binding field and owner; route the gap to Stage 3."
- **Description:** Apply T4.1, T4.2, T5.1, and T5.2 as one lexicographic transaction. Reconcile active and fixture KU sets, changed bindings, owner literals, and exact assertions after their lock fields settle.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
committed_candidate_gate_is_valid_but_open_with_the_exact_ku_set, cleared_ku_without_evidence_remains_open_with_the_exact_remaining_ku_set, clearing_a_ku_string_without_its_evidence_keeps_the_gate_open, collect_known_unknowns, and candidate_report_lines_are_stable_and_content_free accept only the reconciled arrays and output.
```

#### OXY-E018 Reconcile traceability edges and migration assertions

- **Type:** Chore
- **Effort:** 3
- **Dependencies:** OXY-E009, OXY-E011, OXY-E012
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `xtask/src/contracts/traceability/edges.rs`
  - `xtask/src/contracts/traceability/fixtures.rs`
  - `xtask/src/contracts/traceability/mod.rs`
  - `xtask/src/contracts/traceability/tests.rs`
  - `xtask/src/contracts/traceability/validation.rs`
  - `qualification/fixtures/contracts/migration/`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if an exact edge or migration pair has no named source landing; return to that ticket."
- **Description:** Apply T5.5 and T5.6 after their schema and corpus sources settle. Update the accessibility registry edges and named migration-pair validation.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
ACCESSIBILITY_MAP_SCHEMA, REQUIRED_ACCESSIBILITY_CATEGORIES, validate_required_symbol_edges, and validate_migration_fixture reject incorrect edges, source bytes, expected bytes, and v6 migration output.
```

#### OXY-E019 Regenerate ABI and binding artifacts

- **Type:** Chore
- **Effort:** 3
- **Dependencies:** OXY-E012
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/contracts/oxyflut-substrate.h`
  - `qualification/fixtures/native/interface.json`
  - `qualification/fixtures/native/layout-probe.c.in`
  - `qualification/fixtures/native/layout.x86_64-unknown-linux-gnu.json`
  - `qualification/fixtures/generated-bindings/oxyflut-substrate.rs`
  - `qualification/fixtures/generated-bindings/oxyflut-substrate.rs.sha256`
  - `xtask/src/contracts/native_tests.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if a header, layout fixture, or generated binding differs from the approved ABI contract; route the gap to Stage 3."
- **Description:** Apply T5.4, T8.1, and T8.2. Advance the C ABI to 11, regenerate the native layout fixture and generated-bindings golden after the semantic-role constants settle, and update the ABI rejection assertion.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
abi_seven_through_ten_fail_before_callbacks_install, validate_interface, layout validation, validate_bindings, and the generated-role contract test accept ABI 11 and reject every earlier ABI before callbacks install.
```

#### OXY-E020 Migrate active specification versions

- **Type:** Chore
- **Effort:** 3
- **Dependencies:** OXY-E001, OXY-E002, OXY-E003, OXY-E005, OXY-E006, OXY-E007, OXY-E009, OXY-E010, OXY-E011, OXY-E012, OXY-E013, OXY-E014, OXY-E015, OXY-E016, OXY-E017, OXY-E018, OXY-E019, OXY-E023, OXY-E024, OXY-E026
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/changelog.md`
  - `.constitution/tech-spec/guidelines.md`
  - `.constitution/tech-spec/stack.md`
  - `.constitution/tech-spec/contracts/{specification-phase,platform-contracts,capability-traceability,qualification-lock}.json`
  - `qualification/evidence/baselines/`
  - `qualification/fixtures/{baselines,evidence,measurements,sample-validity}/`
  - `qualification/fixtures/contracts/`
  - `qualification/fixtures/readiness/`
  - `qualification/staged/`
  - `xtask/src/contracts/digests.rs`
  - `xtask/src/contracts/readiness.rs`
  - `xtask/src/contracts/readiness_tests.rs`
  - `xtask/src/contracts/schema.rs`
  - `xtask/src/contracts/traceability/{fixtures,tests}.rs`
  - `xtask/src/commands/contracts.rs`
  - `xtask/src/commands/environment/mod.rs`
  - `xtask/src/commands/external_contracts.rs`
  - `xtask/src/commands/lock.rs`
  - `xtask/src/commands/lock_tests.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if the active-version inventory contains an unreviewed occurrence after the migration; reconcile it before regenerating parent digests."
- **Description:** Apply T6.1-T6.3 after the active schema, policy, workload, and fixture landings settle. Recount the active `0.15.0` inventory. Migrate the active instances, staged inputs, fixtures, and assertions to `0.16.0`. Preserve immutable historical source bytes, including migration inputs. Regenerate altered leaf bytes first, then their sidecars, referencing parents, and lock bindings in dependency order. Update the command and stack version references and record the completed migration in the technical-spec changelog.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
The active-version inventory records 0.16.0. Historical migration inputs retain their reviewed versions and original digests. contracts validate and workspace tests accept the regenerated parents, sidecars, and fixtures.
```

#### OXY-E021 Stage fuzz-corpus and security-patch records

- **Type:** Feature
- **Effort:** 2
- **Dependencies:** OXY-E011
- **Category:** Security
- **Scope (In-Scope Files):**
  - `qualification/staged/fuzz-corpora.json` (proposed in SPK-B006, not committed)
  - `qualification/staged/security-patch-rehearsal.json` (proposed in SPK-B006, not committed)
  - `.constitution/tech-spec/contracts/qualification-lock.json`
  - `crates/oxyflut-qualification/src/readiness.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if a staged byte stream differs from its canonical SPK-B006 digest; reject it before lock binding."
- **Description:** Apply T8.3. Create the proposed fuzz-corpus and security-patch records, bind their digests, and preserve the campaign-host classification.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
POLICY_FIELDS and digests::validate_workspace accept only the canonical staged records and reject a changed byte stream or unclassified campaign host.
```

#### OXY-E022 Stage layout artifacts and lock bindings

- **Type:** Feature
- **Effort:** 2
- **Dependencies:** OXY-E010, OXY-E011
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `qualification/staged/layout-visit-corpus.json` (proposed in SPK-B005, not committed)
  - `qualification/staged/layout-visit-counting-rules.json` (proposed in SPK-B005, not committed)
  - `.constitution/tech-spec/contracts/qualification-lock.json`
  - `crates/oxyflut-qualification/src/readiness.rs`
  - `xtask/src/contracts/readiness.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if the corpus or counting-rule bytes differ from the approved SPK-B005 inputs, or if the schema digests differ from the revised schemas landed in OXY-E010."
- **Description:** Apply T8.4 after OXY-E011 migrates the active lock and OXY-E010 lands and validates the revised layout schemas. Freeze the SPK-B005 corpus and counting rules and bind their digests and the revised record, run, and suite schema digests. Keep `layoutVisitCap` unresolved until OXY-G008 supplies the null-substrate result.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
POLICY_FIELDS and digests::validate_workspace accept the canonical layout artifacts and their bound schema digests. The lock rejects an altered artifact or a layoutVisitCap claim without OXY-G008 evidence.
```

#### OXY-E023 Land provisional-selection records and checks

- **Type:** Feature
- **Effort:** 3
- **Dependencies:** OXY-E015
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/data-models/qualification-evidence.schema.json`
  - `.constitution/tech-spec/data-models/selection-decision.schema.json`
  - `qualification/fixtures/contracts/qualification-evidence/`
  - `qualification/fixtures/contracts/selection-decision/`
  - `qualification/fixtures/contracts/readiness/production-3b/`
  - `xtask/src/contracts/readiness_promotion.rs`
  - `xtask/src/contracts/readiness_tests.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if a provisional record can promote Phase 3B, remove an untriggered candidate recipe, or require scores for one entered candidate; reject the record."
- **Description:** Apply the ADR-0011 provisional-selection landing and D6. Migrate qualification evidence to distinguish entered and not-entered environments. Require every entered row to cite its immutable measurement-ready lock snapshot. Migrate selection records to cite every entrant and require scores only when two candidates are eligible. Validate all ordered snapshots and common frozen inputs before final selection or promotion.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
The corpus accepts a one-eligible-candidate provisional outcome and a final outcome with valid ordered snapshots. It accepts an entered ineligible candidate only with cited evidence and requires assessor scores only for two eligible candidates. Promotion rejects premature final status, missing entered evidence, unrelated or out-of-order snapshots, and comparable-input or existing-source drift.
```

#### OXY-E024 Define candidate-readiness workload inputs

- **Type:** Feature
- **Effort:** 3
- **Dependencies:** OXY-E015, OXY-E026
- **Category:** Feature-Evolution
- **Scope (In-Scope Files):**
  - `qualification/staged/workload/referenceApplication.json`
  - `qualification/staged/workload/scenes.json`
  - `qualification/staged/workload/interactionScripts.json`
  - `qualification/staged/workload/fonts.json`
  - `qualification/staged/workload/assets.json`
  - `qualification/staged/workload/windowMatrix.json`
  - `qualification/staged/workload/cacheStates.json`
  - `qualification/staged/workload/releaseFlags.json`
  - `qualification/staged/workload/inputs/`
  - `.constitution/tech-spec/contracts/qualification-lock.json`
  - `crates/oxyflut-qualification/src/readiness.rs`
  - `xtask/src/contracts/{digests,readiness,readiness_tests}.rs`
  - `xtask/src/commands/lock_tests.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if a workload document violates its `workload-input` schema or its lock digest differs; reject the document."
- **Description:** Produce and validate the eight candidate-readiness workload documents. Bind the SHA-256 of each document in the lock. Extend lock validation to verify the expected field, schema, identity, and referenced input bytes and byte count for each document. Produce the release flags before OXY-G008 freezes the layout snapshot.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
Lock validation accepts the complete, typed, digest-bound workload. Missing inputs keep the unclaimed gate open. A mismatched digest, wrong field, malformed schema, or altered referenced byte stream rejects the asserted binding or claimed readiness.
```

#### OXY-E025 Land the selection-citation and evidence-digest migrations

- **Type:** Chore
- **Effort:** 3
- **Dependencies:** OXY-E020, OXY-E023, OXY-E024, OXY-E028
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/adrs/ADR-0010-production-substrate.md`
  - `.constitution/tech-spec/contracts/qualification-lock.json`
  - `.constitution/tech-spec/data-models/qualification-evidence.schema.json`
  - `.constitution/tech-spec/data-models/selection-decision.schema.json`
  - `qualification/fixtures/contracts/qualification-evidence/`
  - `qualification/fixtures/contracts/selection-decision/`
  - `qualification/fixtures/contracts/readiness/production-3b/`
  - `xtask/src/contracts/readiness_promotion.rs`
  - `xtask/src/contracts/readiness_tests.rs`
  - `xtask/src/contracts/digests.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if transformed selection evidence, its schema, or its digest has not settled; retain the ADR citation and production-3b fixture cascade."
- **Description:** Apply T8.5 and T8.6 after the planned Epic E active lock writes and the ADR-0011 evidence migration settle. Reconcile the ADR-0010 citation and production-readiness fixtures using validated transformed evidence. Regenerate changed derived artifacts, sidecars, parents, and active lock references in dependency order. Preserve immutable snapshot bytes and verify the lineage. Keep final selection and Phase 3B promotion pending real qualification evidence.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
The validators check the transformed schema, verified lineage, active references, digests, and ADR citation together. They reject provisional selection, incomplete Tier 1 evidence, a changed snapshot, and an unrelated or drifted lock lineage as a Phase 3B basis.
```

#### OXY-E026 Land the workload-input schema and fixture corpus

- **Type:** Feature
- **Effort:** 3
- **Dependencies:** OXY-E010, OXY-E012
- **Category:** Feature-Evolution
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/data-models/workload-input.schema.json`
  - `qualification/fixtures/contracts/workload-input/`
  - `xtask/src/contracts/schema.rs`
- **Scope (Out-of-Scope Files):**
  - `xtask/src/commands/candidate.rs`, `xtask/src/commands/probe.rs`, `qualification/probes/`, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- contracts validate`
- **Expected Success Output:** `exit 0`.
- **STOP Conditions:**
  - "STOP if a required workload-input field or fixture rule lacks the Stage 3 contract; route the gap to Stage 3."
- **Description:** Land `workload-input.schema.json` and its valid and invalid fixture corpus. Each document has `schemaVersion`; `field` as an enum of `referenceApplication`, `scenes`, `interactionScripts`, `fonts`, `assets`, `windowMatrix`, `cacheStates`, and `releaseFlags`; `id`; `description`; a repository-relative `path` under `qualification/staged/workload/`; `sha256`; `byteCount`; `identities` with `name` and `revision`; and `license` as an SPDX expression or `LicenseRef-` value. Advance the schema count from 23 to 24 after OXY-E010 lands the layout schemas and OXY-E012 adds the seventh instance.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
run_fixture_corpus accepts the workload-input corpus only when its valid and invalid fixtures conform to workload-input.schema.json. schema_compiles_committed_contract_instances_and_fixture_corpus pins schema_count=24 and instance_count=7.
```

#### OXY-E027 Capture the X11 reference-environment projection

- **Type:** Chore
- **Effort:** 3
- **Dependencies:** OXY-E008
- **Category:** DX
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/contracts/qualification-lock.json`
  - `.constitution/tech-spec/data-models/qualification-lock.schema.json`
  - `qualification/fixtures/contracts/qualification-lock/`
  - `qualification/fixtures/environments/x11/`
  - `qualification/fixtures/environments/x11-*/`
  - `qualification/evidence/environments/x11/`
  - `qualification/tools/native-contract-toolchain.json`
  - `crates/oxyflut-qualification/src/{environment,readiness}.rs`
  - `xtask/src/commands/environment/{linux,linux_tests,mod,x11}.rs`
  - `xtask/src/commands/lock_tests.rs`
  - `xtask/src/contracts/readiness.rs`
- **Scope (Out-of-Scope Files):**
  - Other environment captures, candidate adapter crates, and shared application-runtime crates (don't touch).
- **Verification Command:** `devenv shell -- nix shell github:NixOS/nixpkgs/56c02bc00adcf003215cc4bd996d6efaf4cff188#xdpyinfo --command cargo +1.98.0 run -p xtask -- environment inspect --environment x11 --output qualification/evidence/environments/x11/projection.json`
- **Expected Success Output:** `exit 0`, `projection.json` and `projection.inventory.json`, followed by a successful `contracts validate` check of the new v6 lock binding.
- **STOP Conditions:**
  - "STOP if either independent X server observation, the X protocol version, the system-closure proof, or the tool classification is missing or mismatched. Keep the X11 floor open."
  - "STOP if either pinned `xdpyinfo` capture is incomplete or exceeds 256 KiB. Keep the X11 floor open and route an insufficient bound to Stage 3."
- **Description:** Apply the X11 parts of T3.3c and T7.2. Capture typed server and protocol versions for interactive Xwayland and headless Xvfb on their respective displays on `thinkpadp14s`. Record the byte count of complete `xdpyinfo` stdout for each display alongside `projection.inventory.json` and verify that each fits within 256 KiB. Bind the exact `xdpyinfo` tool identity and the NixOS `narHash` proof. Freeze the verified X11 floor in the v6 lock and clear only its matching minimum-version requirement.
- **Acceptance:**
  - **Mode:** hitl_sil
  - **Evidence:**

```text
validate_lock_environment_projection accepts the X11 projection and companion inventory with both server versions, protocol, system closure, and classified tools. Missing or conflicting observations keep X11 open. Wayland remains ready, and the macOS and Windows minimum-version requirements stay open.
The complete pinned xdpyinfo captures for Xwayland and Xvfb on thinkpadp14s each fit within 256 KiB. The oversized_x11_response_reports_inventory_exceeds_bound test confirms that a truncated response with a parseable prefix yields inventory-exceeds-bound and cannot supply the protocol observation required to freeze the floor.
```

#### OXY-E028 Set X11 candidate-adapter readiness

- **Type:** Chore
- **Effort:** 2
- **Dependencies:** OXY-E027
- **Category:** Correctness
- **Scope (In-Scope Files):**
  - `.constitution/tech-spec/contracts/qualification-lock.json`
  - `qualification/fixtures/readiness/`
  - `xtask/src/commands/lock_tests.rs`
  - `xtask/src/contracts/readiness_tests.rs`
- **Scope (Out-of-Scope Files):**
  - Other environments' captures and candidate adapter crates (don't touch).
- **Verification Command:** `cargo +1.98.0 run -p xtask -- lock status --gate candidate-implementation --environment x11`
- **Expected Success Output:** X11 exits `0` after the Wayland gate passes. macOS and Windows exit `2`.
- **STOP Conditions:**
  - "STOP if any X11 readiness evidence is missing, does not match the lock, or would require claiming measurement readiness or a selection."
- **Description:** Set `candidateImplementationReady` for X11 after the X11 inputs and shared layout-cap evidence validate. Starting X11 adapter work also requires the provisional selection from actual Wayland qualification under ADR-0011.
- **Acceptance:**
  - **Mode:** contract_test
  - **Evidence:**

```text
Wayland and X11 candidate-implementation status exit 0. macOS and Windows candidate-implementation status and all measurement statuses exit 2. An incomplete X11 fixture exits 2 for X11 and leaves Wayland ready.
```
