# Environment-sequenced qualification readiness

- **Status:** accepted for Phase 3A
- **Date:** 2026-08-29

## Context

D2 requires Tier 1 qualification in a declared environment sequence and makes a selection from complete first-environment evidence provisional. D3 makes `thinkpadp14s` the Linux reference configuration for Wayland and X11, while macOS and Windows remain blocked on accountable hardware. The existing qualification lock has global readiness flags, which cannot represent readiness independently for the four environments.

## Decision

Qualify environments in this order: Wayland, X11, macOS, then Windows. For each environment, `candidateImplementationReady` permits candidate-adapter and engine-bridge work only for that environment, and `measurementReady` permits comparable or scored evidence only for that environment after completed candidate source identities are pinned. The integrated candidate enters the frozen suite first. Build the focused candidate only if the integrated candidate fails hard-gate eligibility in Wayland, the first qualification environment.

A selection supported by complete Wayland evidence is provisional. It permits adapter work for the provisional selection in X11 and preserves the focused candidate build recipe when its trigger has not occurred. It does not permit Phase 3B, final candidate removal, or a production implementation plan. A selection is final only after all four Tier 1 environments pass under the frozen suite.

## Pre-implementation inputs per environment

Lock v6 scopes `candidateImplementationReady` to one Tier 1 environment. That environment's candidate-implementation gate requires these `measurementPolicy` fields: `rawMeasurementSchema`, `sampleValidityRules`, `capabilityBaseline`, `platformContracts`, `fuzzCorpora`, `securityPatchRehearsal`, `externalContractLock`, `layoutVisitCap`, `layoutVisitCorpus`, `layoutQualificationRecordSchema`, `layoutPrequalificationRunSchema`, `layoutPrequalificationSuiteSchema`, `layoutVisitCountingRules`, and `layoutPrequalificationIdentities`.

That environment's candidate-implementation gate also requires `referenceEnvironments.<environment>.minimumVersion`, `hardwareId`, `gpuId`, `driverVersion`, and `systemPackageLockDigest` for that environment only.

Validate `platformContracts` against the requested environment and gate. Candidate-implementation readiness requires its applicable candidate-neutral platform prerequisites. A later environment's open row can't block an earlier environment. Candidate-specific evidence, including accessibility mappings, must pass at the gate that evaluates it. Every applicable P0 row must pass before final qualification.

## Reference-environment minimum versions

A reference environment's `minimumVersion` is the version set observed on its own reference session by `environment inspect`. Capture the version set once and freeze it in the lock as that environment's floor. The lock must not claim a floor that differs from the captured evidence.

For Wayland, the capture records the compositor version and the complete advertised protocol and interface version set. For X11, the capture records the Xwayland and Xvfb server versions and the X protocol version, measured on their respective displays. Lock v6 attributes the minimum-version requirement separately to each environment. Resolving the two Linux requirements leaves the macOS and Windows requirements open.

For T7.2, OXY-E006 confirms the 256 KiB capture bound against the pinned `wayland-info` output on `thinkpadp14s`. OXY-E027 confirms the same bound against pinned `xdpyinfo` output from both Xwayland and Xvfb on that NixOS host. Record the complete stdout byte count for each capture with its companion inventory. The capture must report truncated protocol output as `inventory-exceeds-bound` and leave the corresponding floor unresolved.

`measurementPolicy.scoringAnchors` and `measurementPolicy.assessors` move to that environment's `measurementReady`. They are required there only when two substrate candidates have entered qualification. A one-candidate provisional selection requires neither field. Every measurement-ready snapshot must pin the completed source identities of the candidates whose evidence it permits.

## Layout-cap prequalification

To resolve `layoutVisitCap` for candidate-implementation readiness, run the shared `oxyflut-layout` crate with `null-substrate` on the Wayland reference session on `thinkpadp14s`. This readiness suite supersedes the historical 48-tuple SPK-B005 procedure for that gate. Its matrix contains exactly six unique `(null-substrate, wayland, fixtureId)` tuples, one for each passing fixture from the frozen SPK-B005 corpus. The application-owned work is shared across environments, so the Wayland session provides one reference measurement for both Linux readiness gates.

Freeze an immutable, schema-valid v6 prequalification lock snapshot before running the suite. Keep its `layoutVisitCap` unresolved and its readiness flags false. Bind the corpus, counting rules, record, run, and suite schemas, shared layout and runner source revision, Wayland host and system closure, hardware, GPU, driver, and layout release flags. The release-flags input comes from the validated workload documents. Every record and run must match the corresponding snapshot inputs. The suite and validation result reference the snapshot by path and SHA-256.

At cap publication, verify the archived snapshot and its equality with the inputs already frozen in the active lock. Verify the shared layout and runner source against the recorded revision. Bind their identity and the validated cap result together in the active lock. The archived snapshot retains its original digest after publication.

Keep the SPK-B005 cap of two ordinary visits for each counted input node and the corpus-defined counter and outcome checks. For each tuple, run 20 launches with 300 warmup and 500 measured frames per launch. Record every root transaction, including ordinary and attempted ordinary visits, intrinsic queries, and application-owned layout time. `paintSubmissionNs` must be `null` on every null-substrate transaction. Its `aggregateNs` equals `applicationOwnedLayoutNs`. Sum all transaction aggregates for each frame. Select the 495th smallest measured frame total for each launch, then take the maximum of the 20 launch values. Every tuple must meet the 2,000,000 ns threshold with complete, non-excluded evidence.

The next Stage 4 epic must implement this matrix and arithmetic in the record, run, and suite schemas and the custom validator. Enforce complete tuple coverage, run digests, snapshot identities, frame and transaction completeness, and exact recomputation with `schema_compiles_committed_contract_instances_and_fixture_corpus`, `run_fixture_corpus`, and the `layout-prequalification validate` fixture corpus. Candidate qualification still requires the frozen CAP-LAY-001 and CON-PERF-001 gates, including applicable paint time, for every entered candidate and environment. Null-substrate evidence supplies the readiness cap only.

## Per-environment lock status

The lock v6 command contract is `lock status --gate candidate-implementation --environment ENVIRONMENT` and `lock status --gate measurement --environment ENVIRONMENT`. Each form exits 0 when the requested environment is ready, 2 when the lock is valid but that environment remains open, and 1 when the lock is invalid. Without `--environment`, `lock status` reports every environment and exits 2 unless every environment is ready.

## Capability baseline approval

The approved 52-capability baseline is an Epic E deliverable, not an external input. Produce it with `baseline validate --input PATH`, publish its canonical draft with that command's `--output` form, and record project-owner approval in the baseline provenance fields. Enforce publication and approval with `baseline validate` and `validate_capability_baseline`.

## Workload input contract

The next Stage 4 epic must add `data-models/workload-input.schema.json` and its fixture corpus. The schema types every `workload.*` lock entry as an object with `schemaVersion`, `field`, `id`, `description`, `path`, `sha256`, `byteCount`, `identities`, and `license`.

The `field` enum contains `referenceApplication`, `scenes`, `interactionScripts`, `fonts`, `assets`, `windowMatrix`, `cacheStates`, and `releaseFlags`. Each `path` is repository-relative under `qualification/staged/workload/`. The `identities` object contains `name` and `revision`. The `license` value is an SPDX expression or an identifier that begins with `LicenseRef-`.

Each of the lock's eight workload digests binds the SHA-256 of its workload-input document. Validate the document schema, field, and identity, then verify the referenced input bytes and byte count. The schema and its fixtures must bring `schema_count` to 24 and pass `run_fixture_corpus`.

## Provisional selection artifact

The next Stage 4 epic must migrate `qualification-evidence.schema.json` so its `environments` object records per-environment eligibility. The object requires results and eligibility only for Tier 1 environments that have entered the declared sequence. It records every later environment with the explicit `not-entered` state and no result record. An entered environment carries the identical frozen suite required by CAP-SUB-001.

The next Stage 4 epic must migrate `selection-decision.schema.json` with a candidate-state enum of `entered`, `untriggered`, and `ineligible`. A record with one `entered` candidate and one `untriggered` candidate is valid. An `untriggered` candidate has no candidate evidence or score. A candidate that entered and failed a hard gate is `ineligible`.

The migrated selection-decision record has `selectionState` of `provisional` or `final`. It is `provisional` after complete evidence for the first entered Tier 1 environment. It changes to `final` only after every Tier 1 environment passes in the declared order. Cite immutable evidence for every candidate that entered, including an ineligible candidate. Require assessor scores and the weighted selection rule only when two candidates are eligible. The two-entrant requirement for measurement inputs still applies before measurement.

Each entered candidate and environment result cites the path and SHA-256 of the immutable lock snapshot that authorized its measurement. Preserve the snapshots in sequence and bind each successor to its predecessor by path and digest. The selection and promotion records cite the final snapshot and the ordered evidence. Verify each cited gate and source identity. Verify equality of the common frozen qualification policy and the comparable inputs for every previously entered candidate and environment.

A successor may pin a newly entered candidate after the Wayland trigger, bind the next environment's reference data, or advance readiness in the declared order. Keep measurements already collected under their original snapshots, including an integrated Wayland failure that triggers focused entry. A change to common policy, a previously entered environment's comparable inputs, or an existing source identity invalidates affected earlier evidence and requires a new lineage and reruns before final selection. Reject an out-of-order, missing, unrelated, or mismatched snapshot.

The current schemas remain unchanged in this milestone because their bytes are digest-bound. The next Stage 4 epic must change `LOCK_SCHEMA`, the `readiness_promotion.rs` final-selection checks, the qualification-evidence and selection-decision schema fixture corpora, and every affected digest in one transaction. The changelog routes the schema, fixture, assertion, and digest landings.

## Consequences

The committed v5 lock remains global and requires its fully resolved `measurementPolicy` for `candidateImplementationReady`. The next Stage 4 epic must land `qualification-lock.schema.json` v6 with `qualificationSequence.candidateOrder`, `qualificationSequence.environmentOrder`, `referenceEnvironments.<environment>.candidateImplementationReady`, and `referenceEnvironments.<environment>.measurementReady`, applying the per-environment field allocation in this ADR.

After OXY-E001 reassigns readiness-input owners and OXY-E002 lands the inventory types, OXY-E011 migrates the active lock to v6. Land the schema, fixtures, v5-to-v6 migration pair, readers, readiness assertions, and affected digest bindings in the same transaction. Keep the readiness flags false and leave the five layout artifact digests and uncaptured inputs unresolved.

OXY-E010 then lands the layout schemas and public `layout-prequalification validate` command. Its acceptance must invoke the command with a synthetic snapshot that validates against the committed v6 lock schema. After the layout schemas land, OXY-E022 binds their digests and the frozen corpus and counting-rule digests in the active lock.

After OXY-E011 lands v6, OXY-E006 captures and validates the Wayland projection against that lock. OXY-E015 then completes per-environment gate applicability and public lock-status reporting with the staged inputs and open-gate defaults. OXY-E027 captures and validates the X11 projection after Wayland reaches candidate-adapter readiness. OXY-E023 owns the selection and promotion checks for the snapshot lineage.

Shared substrate-neutral crates and the candidate-neutral `oxyflut-substrate` contract crate remain plannable with a null or test substrate and do not depend on an environment readiness flag. Measurement and production promotion remain gated as stated above.
