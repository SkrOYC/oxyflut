---
owner: Stage 4
---

# Archived epic execution history

The August 2026 records below preserve reported verification results, review commits, cross-epic ticket dependencies, and the reconciliation handoff that preceded the Linux-first plan. Consult the archived YAML for structured ticket statuses and outstanding obligations.

Source records are the four completed epic Markdown files at `4fb06d320845cea075ad41c2571f828635343405`. File paths in code spans and commands identify the source tree or the proposal as it existed then. For the current environment-sequenced qualification approach and later specification decisions, see [Environment-sequenced qualification readiness](../tech-spec/adrs/ADR-0011-environment-sequenced-readiness.md).

## Reconstructed Git actuals

The archive uses the reconciliation tool’s Git measurement at each GitHub-confirmed merge commit on the default branch. The measurement ran on 2026-12-01. It selects commit messages containing the epic’s ticket IDs and counts each matching commit once, attributing a shared match to the first matching ticket in archive order. It sums additions and deletions, excludes `**/Cargo.lock` and `**/*.snap`, and counts a match as a review round when its subject contains `review`. The counts describe the tool’s commit matches. Commits without a ticket ID can still appear in the preserved review record.

| Epic | Merge commit | Pull request |
| :-- | :-- | :-- |
| A | `12645d68be905ccd2b83d0cd0613dd7fcae7a187` | [#1](https://github.com/SkrOYC/oxyflut/pull/1) |
| B | `d375e94e7e342da234007993fcf48436e1980e6e` | [#3](https://github.com/SkrOYC/oxyflut/pull/3) |
| C | `b6616866ed8abd27131830f846b62d7c5a162774` | [#2](https://github.com/SkrOYC/oxyflut/pull/2) |
| D | `0354e959f0a3e0e2fc30b1d3a6bc6cc262eaaa76` | [#4](https://github.com/SkrOYC/oxyflut/pull/4) |

## Epic A execution record

[Structured archive](../tasks/completed/EPIC-A-qualification-foundation.yaml)

Build the repository and validation foundation permitted before candidate implementation. This epic doesn't implement either rendering substrate or any P0 product capability.

### Completion

Epic A completed its 34 story points without implementing candidate, platform, or product-capability behavior. The ticket records below preserve the implementation and review commits, verification outcomes, and scope deviations.

#### Ticket completion

| Ticket | Commits | Verification result | Deviations and assumptions |
| :-- | :-- | :-- | :-- |
| OXY-A001 | `94966fc`, `9d9cece243a76949694fb1a6af15ce564a416b6f`, `000448dfd1fca5b45b63ea6deae6d9992fc0b0f3` | `cargo +1.98.0 fmt --all --check` passed with exit 0. | Added the reproducible toolchain and documented empty target-structure directories. |
| OXY-A002 | `ce3019bac4622d34960911dcc0275786fb16ea4f`, `971f12e706dbdd3860aba8fcf1efcfcc558ac4c1` | `cargo +1.98.0 test --workspace --all-features schema && cargo +1.98.0 test --workspace --all-features hash` passed with exit 0. | Added shared pinned dependencies, dispatcher support, and a local keyword fixture. |
| OXY-A003 | `ddbc70c976f8a06b21f19f8c76ff460703bce61d`, `f2c9087db747b6211766f04b3902463f7ecfe94a`, `7ceea79679cbf7a15e83b44dbf2af4c25408ad7e` | `cargo +1.98.0 test -p xtask contracts::traceability` passed with exit 0. | Added command wiring and schema-fixture exclusion; the contract-test location and accessibility generation gaps are routed below. |
| OXY-A004 | `6a8447ee51c485c114effc072ec28fd903ee9883`, `a245e4b48066ea8258491a8bb64b097fbc279dec` | `cargo +1.98.0 test -p xtask contracts::readiness` passed with exit 0. | Added validator wiring and reused traceability validation; the five promotion-artifact schema gaps are routed below. |
| OXY-A008 | `538fde1dbc15fefd1db80b93d022143b16a5b5cb`, `908c265d8733583fa1b52e2141e6cff4bb8b6c0b` | `cargo +1.98.0 test --workspace --all-features` passed with exit 0. | Added the immutable Prettier tool declaration and corrected formatter checker references. |
| OXY-A005 | `1a0545f0ca81584e09b140331c2166414d212317`, `93999fe7dfa135ea504e00e0543408657bca241c` | `cargo +1.98.0 test -p xtask contracts::native` passed with exit 0. | Added aggregate-command support and test-only authoritative-contract compilation modules. |
| OXY-A006 | `8b231502dc61e141d45a44df1770a13ad0e20ac5`, `5e387389a17b82be7928d3e3fc6d9279d4980329` | `cargo +1.98.0 test --workspace --all-features` passed with exit 0. | Split the evidence module into cohesive canonical, publication, and verification modules. |
| OXY-A007 | `8162b47b9ff972ad76bdee0c6640607ff728a4ac`, `39dd00c1da08481bcdde06ea5366c6395b67beb3` | `cargo +1.98.0 run -p xtask -- contracts validate` passed with exit 0. | Added aggregate native and readiness support needed for distinct family outcomes. |
| Epic A reconciliation | `ced1cd7` | Archived Epic A and reconciled its completion records. | Preserved the active-plan handoff and routed Stage 3 gaps to OXY-D001. |
| PR review rounds 1–4 | `e2d362e`, `923ad31`, `0f9aa53`, `f80e27a`, `13536a9`, `62019ad`, `09041ab`, `03ab783`, `fe3e533`, `4339a01`, `73b58e6`, and `chore: final review polish for the qualification foundation (PR review round 4)` | Full final quality gate passed. | Applied review-only polish without changing qualification behavior. |

#### Stage 3 revisions required — routed to OXY-D001

The [OXY-D001 inputs from Epic A](#oxy-d001-inputs-from-epics-a-and-c) must name these unresolved Stage 3 revisions:

- `.constitution/tech-spec/data-models/capability-traceability.schema.json` `mappings[].contractTests[]` identifies a contract test but has no physical file location.
- `.constitution/tech-spec/data-models/accessibility-map.schema.json` `reverseActions[].textLayoutBinding` has no text-layout generation value.
- `.constitution/tech-spec/data-models/specification-phase.schema.json` `promotionEvidence.layoutQualification`, `finalContractSet`, `targetMatrix`, `losingCandidateRemoval`, and `billOfMaterials` use generic evidence references instead of typed schemas.

### Original dependencies, scope, and execution notes

The following notes supplement the structured ticket records.

#### OXY-A001

The scope record included these qualifications.

- `crates/oxyflut-substrate-impeller/src/` beyond an empty package skeleton
- `crates/oxyflut-substrate-engine/src/` beyond an empty package skeleton
- `native/engine-bridge/` (don't implement the integrated candidate)
- `platform/` (don't implement operating-environment integration)

#### OXY-A002

The scope record included these qualifications.

- `.constitution/tech-spec/data-models/*.json` (binding inputs; don't redesign)
- `.constitution/tech-spec/contracts/*.json` (binding instances; don't weaken)

#### OXY-A003

The scope record included these qualifications.

- `.constitution/prd/` (binding input)
- `.constitution/architecture/` (binding input)
- `.constitution/tech-spec/contracts/capability-traceability.json` (don't add exceptions)

- **Assumption for OXY-D001 Stage 3 revision:** `no file location defined for contractTests identifiers`. Contract-test identifier syntax and the exact 52↔52 capability derivation are validated, but physical item resolution is deferred until candidate implementation.
- **Assumption for OXY-D001 Stage 3 revision:** `accessibility-map.schema.json` `reverseActions[].textLayoutBinding` carries no generation value. The immutable generation symbol binding is validated, while live-node generation comparison is deferred.

#### OXY-A004

The scope record included these qualifications.

- `.constitution/tech-spec/data-models/qualification-lock.schema.json` (don't weaken the gate)
- `.constitution/tech-spec/data-models/specification-phase.schema.json` (don't weaken promotion)

- **Assumption for OXY-D001 Stage 3 revision:** `specification-phase.schema.json` promotion artifacts `layoutQualification`, `finalContractSet`, `targetMatrix`, `losingCandidateRemoval`, and `billOfMaterials` have no typed Stage 3 schema; Phase 3B must type them before promotion can validate.

#### OXY-A008

The scope record included these qualifications.

- `.constitution/tech-spec/contracts/qualification-lock.json` (Stage 3 reconciliation owns active pins)

#### OXY-A005

The scope record included these qualifications.

- `native/engine-bridge/` (don't implement the bridge)
- `.constitution/tech-spec/contracts/oxyflut-substrate.h` (authoritative input)

## Epic B execution record

[Structured archive](../tasks/completed/EPIC-B-readiness-research.yaml)

Resolve the decisions that Stage 3 intentionally records as pre-implementation KUs. Spike tickets produce reports only; they don't edit active specifications or implement candidate code.

The August work orders for OXY-B001 through OXY-B006 used one focused day per spike. The corresponding ticket plans assigned three points each. The original SPK-F001 template allocated two focused days. The current planned spike carries three points and has no execution result.

The original total of 20 points counted the blocked OXY-B008 coordination record. The structured archive records 19 completed points and the deferred pass-log obligation separately.

### Completion

Epic B completed its 20 story points as research and coordination inputs only. No ticket edited an active specification, set a readiness flag, or started candidate work. Every outcome below cites the committed deliverable that carries it.

#### Ticket outcomes

- **OXY-B001** — `.constitution/spikes/SPK-B001.md`: chose the A/C mix (Option A for the documented interface availability rows, Option C for every behavior, mapping, timing-independence, routing, recovery, and evidence-publication row). Its decision register records 6 KK rows (B001-01, B001-03, B001-06, B001-09, B001-12 as KK not applicable, and B001-15) and 12 KU (gating) rows, and adds the D0 Stage 3 semantic-role registry as a prerequisite for the accessibility maps.
- **OXY-B002** — `.constitution/spikes/SPK-B002.md`: chose a per-row A / A+C / B / C mix, with Option A limited to the documented focused-host interface surface. Its decision table records 0 KK rows and 20 KU (gating) rows, so the Windows environment stays `ku-gating` and no allocation can collect scored evidence from this spike.
- **OXY-B003** — `.constitution/spikes/SPK-B003.md`: chose a mix of A, B, and C — freeze the source-level Wayland core, shell, scale, text-input, clipboard, and presentation floors; use the shared Ubuntu `libgtk-4-1` `4.22.2+ds-1ubuntu1` and `at-spi2-core` `2.60.0-1` package identities for both Linux reference rows while retaining the `gtk4` crate `v4_20` API-binding ceiling and AT-SPI 2.60.6 source floor as distinct constraints; adopt the DRM `drm:drm_vblank_event` design as prospective only; retain every reference-session and candidate-specific row. Table 1 records 8 KK rows and 13 KU (gating) rows.
- **OXY-B004** — `.constitution/spikes/SPK-B004.md`: chose Option A for the Ubuntu package and protocol contracts, "A plus C" for the AT-SPI maps and scalar conversion, and Option C for native X server behavior, independent timing, service routing, and recovery. Table 1 records 4 KK rows and 10 KU (gating) rows.
- **OXY-B005** — `.constitution/spikes/SPK-B005.md`: chose Option A for rows 1 through 5 and Option C for row 6, and chose the no-exclusion sample-validity Option B. Table 1 records 5 KK rows (rows 4 and 5 as KK not applicable) and 1 KU (gating) row. `2` is recorded as a derived probe threshold, not a frozen cap; `measurementPolicy.layoutVisitCap` stays `null`.
- **OXY-B006** — `.constitution/spikes/SPK-B006.md`: chose Option B, the predeclared synthetic shared patch `OXY-SYN-SEC-001`, with four frozen post-patch tests and an ingress-complete seed-corpus registry. Table 1 records 5 KK rows and 1 KU (gating) row.
- **OXY-B007** — `.constitution/reports/reference-hardware-access.md`: 2 CONFIRMED rows (Wayland x86-64 and X11 x86-64) and 2 BLOCKED rows (macOS arm64 and Windows x86-64); the answer table records 6 KK and 6 gating KU rows. Both confirmed rows are owner-attested non-reference access, not reference-environment conformance.
- **OXY-B008** — `.constitution/reports/qualification-assessors.md`: CLOSED AS BLOCKED. The ticket pass rule requires two distinct preserved confirmations and only assessor 1 is recorded, so its acceptance pass log remains unmet. The second-assessor confirmation is a named external input routed to OXY-D001; Assessor 2 is unnamed, and assessor 1's disclosed candidate-code and qualification-evidence authorship remains a gating conflict until Stage 1 approves and applies an authorship-independence policy.

#### OXY-B006 Deviations & Justifications

- **Touched Files:** `.constitution/spikes/SPK-B006.md`
- **Justification:** P1 resolved the engine pins for all three frozen Flutter lines and fetched their actual `pngrtran.c` files; both pins already contain the `08da33b` libpng postimage, so the candidate real patch has no remaining preimage and cannot rehearse remediation. The unpinned integrated fork also prevents proving a shared real-patch path. That triggers only the ticket's real-upstream-patch STOP condition, so the spike selected Option B, the predeclared synthetic patch `OXY-SYN-SEC-001`.

#### OXY-B007 Deviations & Justifications

- **Touched Files:** `.constitution/reports/reference-hardware-access.md`
- **Justification:** The ticket's STOP condition requires an environment with no accountable owner or access procedure to be recorded as blocked. The register records B007-Q01, B007-Q02, B007-Q05, B007-Q06, B007-Q09, and B007-Q10 as gating KUs and marks the macOS arm64 and Windows x86-64 rows BLOCKED; its `Spec edits required` section authorizes no Stage 3 edit. The confirmed Wayland and X11 rows are the single physical machine `thinkpadp14s`, an x86_64 NixOS 26.05 host with a Hyprland Wayland session and an Xwayland or Xvfb X11 path, not the Stage 3 Ubuntu 26.04 LTS reference. The same STOP condition forbids treating one machine as two independent hardware configurations, so B007-Q11 and B007-Q12 record no second-configuration score-4 evidence, and B007-Q07 and B007-Q08 record the reference-conformance gap.

#### OXY-B008 Deviations & Justifications

- **Touched Files:** `.constitution/reports/qualification-assessors.md`
- **Justification:** The `hitl_sil` pass log requires two distinct confirmations preserved before candidate implementation. The record preserves one confirmation (Oscar Y. <oscar@ocmasesorias.com>) with conflict disclosures and freezes the second-assessor confirmation, independence, evidence-access, and written-consensus procedures. Its Q4 row is the ticket's STOP condition. OXY-B008 is CLOSED AS BLOCKED: its acceptance pass log remains unmet, and the second-assessor confirmation is a named external input routed to OXY-D001 while Stage 1 owns approval and application of the authorship-independence policy. Its placement in `completed/` records that Epic B has no further in-scope work; it does not complete the assessor gate or permit setting `measurementPolicy.assessors`, `measurementPolicy.scoringAnchors`, or `candidateImplementationReady`.

#### EPIC-B closeout Deviations & Justifications

- **Touched Files:** `.constitution/tasks/critical-path.md`, `.constitution/tasks/changelog.md`, `.constitution/tasks/completed/EPIC-D-readiness-reconciliation.md`, and the `.constitution/tasks/active/EPIC-B-readiness-research.md` to `.constitution/tasks/completed/EPIC-B-readiness-research.md` rename.
- **Justification:** Step 5/6 constitution reconciliation records Epic B's completed research inputs, the remaining blocked external inputs, and the resulting OXY-D001 handoff. These closeout changes archive the epic and update task bookkeeping without editing active specifications or changing readiness.

#### Stage 3 revisions required — routed to OXY-D001

Every spike's `Spec edits required` or `Downstream impact` section, the hardware register's blocked rows, and the assessor record's blocked second assessor and authorship-independence decision are enumerated in [OXY-D001 inputs from Epic B](#oxy-d001-inputs-from-epic-b). No Epic B ticket applied any of them.

### Original dependencies, scope, and execution notes

The following notes supplement the structured ticket records.

#### OXY-B001

The scope record included these qualifications.

- `.constitution/tech-spec/` (report required changes; don't edit them in the spike)

#### OXY-B002

The scope record included these qualifications.

- `.constitution/tech-spec/` (report required changes; don't edit them in the spike)

#### OXY-B003

The scope record included these qualifications.

- `.constitution/tech-spec/` (report required changes; don't edit them in the spike)

#### OXY-B004

The scope record included these qualifications.

- `.constitution/tech-spec/` (report required changes; don't edit them in the spike)

#### OXY-B005

The scope record included these qualifications.

- `.constitution/tech-spec/` (report required changes; don't edit them in the spike)

#### OXY-B006

The scope record included these qualifications.

- `fuzz/` implementation
- `.constitution/tech-spec/` (report required changes; don't edit them in the spike)

#### OXY-B007

The scope record included these qualifications.

- `.constitution/tech-spec/contracts/qualification-lock.json` (don't mark readiness from an access promise)

#### OXY-B008

The scope record included these qualifications.

- `.constitution/tech-spec/contracts/qualification-lock.json` until both assessors accept the role

## Epic C execution record

[Structured archive](../tasks/completed/EPIC-C-lock-input-tooling.yaml)

Build the reusable tools and candidate-neutral templates needed to turn research and hardware observations into immutable pre-implementation lock inputs. This epic doesn't claim that any input is complete.

### Completion

Epic C completed its 21 story points without claiming that any staged input is complete or changing either readiness flag.

#### Ticket completion

| Ticket | Commits | Verification result | Deviations and assumptions |
| :-- | :-- | :-- | :-- |
| OXY-C001 | `a731182446550355898c6824ae25ee923346fb6d`, `316f93254ee500a76e1794aafde57d888b5f67fc`, `25dc154`, `ff9d6a8` | `cargo +1.98.0 test -p xtask external_contracts` passed with exit 0. | Extended shared format validation, split focused command tests, preserved authoritative SPDX CRLF bytes, and bound the published SPDX schema to its digest-verified publication source. |
| OXY-C002 | `2fb134ed3be6e10a353ada4ab14557a281d01d87`, `81ede6ff048b1e9b3c699545704d45bf6c9c4333`, `923ce71` | `cargo +1.98.0 run -p xtask -- baseline validate --input qualification/fixtures/baselines/complete.synthetic.json && cargo +1.98.0 test -p xtask baseline` passed with exit 0. | Reused the exact traceability authority and evidence writer to publish baseline drafts. |
| OXY-C003 | `383021aae1fd1a9842a4fe7fcda3e642b4162455`, `3831555703ab6c09ef2f355dedd6ca7fdf20ae04`, `ca0a25f`, `30ca7cf` | `cargo +1.98.0 run -p xtask -- measurement validate --input qualification/fixtures/measurements/complete.synthetic.json && cargo +1.98.0 run -p xtask -- measurement validate --input qualification/fixtures/sample-validity/complete.synthetic.json && cargo +1.98.0 test -p xtask measurement` passed with exit 0. | Added a nonauthoritative staged schema and shared registry entry; the missing raw-measurement declaration and sample-validity contract are routed below. |
| OXY-C004 | `fd32fb9565438aae4eeb47254c7dcece296acd23`, `3b0fc3ad18eaff0117ce67878315964e657c359b`, `b983d0d`, `ff9d6a8` | `cargo +1.98.0 test --workspace --all-features` passed with exit 0. | Added fixture-backed collector deserialization and a bounded projection-plus-inventory artifact pair, then bound same-card Linux GPU and driver identities plus explicit macOS and Windows package sets; the companion artifact needs a Stage 3 schema. |
| OXY-C005 | `05ee6f110e83c008c2252929f562c1a33e6fbed6`, `c0015f5bcf0c5e645275a08534ff71315a5ba484`, `f0d9b6b`, `2422a57`, `ff9d6a8` | `cargo +1.98.0 run -p xtask -- lock status --gate candidate-implementation` returned the required exit 2 for the valid, open committed lock. | Reused readiness and staged-toolchain validation; path-less measurement-policy inputs and staged tool paths are routed below. |
| Epic C reconciliation | `cfb3fb7` | Archived Epic C without changing either readiness flag. | Preserved the active-plan handoff and routed Stage 3 gaps to OXY-D001. |
| PR review round 1 | `25dc154`, `ca0a25f`, `b983d0d`, `923ce71`, `f0d9b6b`, `91e7b60`, `2422a57` | Targeted validation and the final review quality gate passed. | Applied review corrections without changing qualification readiness. |
| PR review round 2 | `30ca7cf`, `ff9d6a8`, `380d8b0` | Targeted validation and the final review quality gate passed. | Hardened schema serialization, external snapshot provenance, and environment lock collection, then reconciled review follow-ups without changing qualification readiness. |
| PR review round 3 | `ec115a2`, `1595b03`, `e1fc92d` | Targeted validation and the final review quality gate passed. | Corrected SLSA derivation, reference-environment validation, immutable artifacts, readiness reporting, and meter parsing without changing qualification readiness. |
| PR review round 4 | `1a5fbb2`, `119eacd`, `5ee7b8c` | Targeted validation and the final review quality gate passed. | Corrected Windows release normalization, bounded Linux protocol collection, immutable artifacts, readiness diagnostics, and meter parsing without changing qualification readiness. |
| PR review round 5 | `8d163ae`, `1234f60`, `7e79086` | Targeted validation and the final review quality gate passed. | Conservatively rejected truncated protocol responses, preserved pre-existing immutable artifacts after companion publication failures, and clarified immutable-publication results without changing qualification readiness. |
| PR review round 6 | `e5036d8`, `d024f02`, `00f4908`, `63eafb2` | Targeted validation and the final review quality gate passed. | Rejected unobservable Linux sessions and relative resolved tools, verified committed complete and readiness fixtures, scoped raw clocks per launch, narrowed the evidence writer surface, and aligned manifest-bound readiness fixtures without changing qualification readiness. |
| PR review round 6 (CI fix) | `ac14a9e`, `57bdc88` | The full suite passed with the default and alternate Rustup roots. | Replaced developer-home Rustup paths with manifest-relative fixture paths, resolved them through `pathRoot` in test loaders, refreshed immutable fixture bindings, and recorded the host-independent correction. |
| PR review round 7 | `df7a288` | Full final quality gate passed. | Preserved external snapshot bytes, rejected whitespace-only baseline fields, and reported oversized macOS and Windows observations as bounded missing values without changing qualification readiness. |
| PR review round 8 | `e9adbbe` | Full final quality gate passed. | Accepted Debian package-version tildes, typed bounded capture failures, enforced staged-proposal KU and resolved-tool invariants, and retained the fail-closed protocol capture rule without changing qualification readiness. |
| PR review round 9 | `28d8c5e` | Full final quality gate passed. | Classified unverifiable staged hosts as valid-but-open, skipped unreachable readiness toolchains, retained per-receipt macOS failures, documented all-schema format assertions, and added Windows and X11 collector polish without changing qualification readiness. |
| PR review round 10 | `a6179d0` | Full final quality gate passed. | Restored fail-closed contract validation for unverifiable hosts, retained typed open-gate reporting, evaluated promotion before host verification, narrowed readiness skips, and allowlisted Mesa-backed Linux drivers. |

#### Stage 3 revisions required — routed to OXY-D001

The [OXY-D001 inputs from Epic C](#oxy-d001-inputs-from-epics-a-and-c) must name these unresolved Stage 3 revisions:

- `.constitution/tech-spec/data-models/raw-measurement.schema.json` omits the `$schema` property, so raw-measurement instances cannot self-declare their schema.
- `.constitution/tech-spec/data-models/raw-measurement.schema.json` doesn't state that `samples[].monotonicNs` is non-decreasing per `(constraintId, launch)`.
- No Stage 3 schema defines `qualification-lock.schema.json#measurementPolicy.sampleValidityRules`; `qualification/schemas/sample-validity.schema.json` is the proposed staged schema and its digest is the proposed binding value.
- The proposed external-contract lock values in `qualification/schemas/external/proposed-external-contract-lock.json` await Stage 3 adoption.
- `xtask environment inspect` writes the `PATH.inventory.json` companion artifact, but no Stage 3 schema defines it and `qualification-lock.schema.json#referenceEnvironments` has no typed reference to it.
- Wayland interface-set completeness has no Stage 3 rule. The companion inventory retains a partial observed `protocolVersion`, which lock v5 cannot represent.
- `qualification-lock.schema.json#measurementPolicy.{scoringAnchors,assessors,fuzzCorpora,securityPatchRehearsal}` binds path-less digests; the repository convention `qualification/staged/<field>.json` is the proposed referent and needs Stage 3 typing.
- `qualification-lock.schema.json#resolvedTools` lacks the `pathRoot` field used by `qualification/tools/native-contract-toolchain.json` for rustup-home-relative tools.

### Original dependencies, scope, and execution notes

The following notes supplement the structured ticket records.

#### OXY-C001

Recorded upstream ticket dependencies were `OXY-A002`.

The scope record included these qualifications.

- `.constitution/tech-spec/contracts/external-contract-lock.json` (Stage 3 reconciliation owns active pins)

- **Format assertions:** Format assertions (`uri`, `date-time`) are enforced for all registry schemas, including `qualification-lock`, `external-contract-lock`, and `ci-invocation`.

#### OXY-C002

Recorded upstream ticket dependencies were `OXY-A003`, `OXY-A006`.

The scope record included these qualifications.

- `.constitution/tech-spec/data-models/capability-baseline.schema.json` (binding schema)

#### OXY-C003

Recorded upstream ticket dependencies were `OXY-A002`, `OXY-A006`.

- **Assumption for OXY-D001 Stage 3 revision:** `raw-measurement.schema.json` omits the `$schema` property that sibling schemas declare, so raw-measurement instances cannot self-declare their schema.
- **Assumption for OXY-D001 Stage 3 revision:** no Stage 3 schema exists for `measurementPolicy.sampleValidityRules`; the staged schema's digest is the proposed binding value.
- **Lead ruling for OXY-D001 Stage 3 revision:** the PRD launch and per-launch observation budgets belong to the measurement-harness contract. The staged sample-validity record deliberately doesn't bind them.
- **Lead ruling for OXY-D001 Stage 3 revision:** `monotonicNs` is non-decreasing per `(constraintId, launch)` because each launch uses its own monotonic clock. The raw-measurement schema must state this scope.
- **Lead ruling for OXY-D001 Stage 3 revision:** Template generation (`generate_templates`, `compute_comparison_bounds`) is intentionally library-only until the measurement-harness contract exists.

#### OXY-C004

Recorded upstream ticket dependencies were `OXY-A001`, `OXY-A006`.

The scope record included these qualifications.

- `.constitution/tech-spec/contracts/qualification-lock.json` (don't mark readiness automatically)

- **OXY-D001 input:** macOS `compositor`, `protocolVersion`, and `driverVersion`, plus Windows `compositor`, `session`, and `protocolVersion`, require a bounded manual capture because no authoritative content-free CLI provides them. Linux `protocolVersion` requires the same capture only when `wayland-info` or `xdpyinfo` is unavailable or unparseable. Output that exceeds the collector bound emits `missing { reason: inventory-exceeds-bound }` without parsing a partial response; otherwise the collectors emit `missing { reason: manual-capture }` rather than inferring a value.
- **Lead ruling:** The lead host cannot measure `wayland-info` or `xdpyinfo` output. Only those protocol sources use a provisional 256 KiB capture bound; every other command keeps `COMMAND_OUTPUT_LIMIT`. Truncated output remains fail-closed. OXY-D001 must confirm the bound against real Ubuntu 26.04 output sizes.
- **Exact-version rule:** The macOS operating-system pin matches `sw_vers -productVersion` exactly. A `26.5.1` host fails closed rather than matching the `macos-26.5` pin by prefix.
- **Session fail-closed rule:** Wayland and X11 collection rejects every missing session value before publishing either artifact.
- **Investigate ruling:** Linux `driverVersion` emits a Mesa package pairing only for allowlisted Mesa-backed kernel drivers: `amdgpu`, `i915`, `xe`, `nouveau`, and `radeon`. Other drivers emit `missing { reason: unsupported-by-source }`.
- **OXY-D001 input:** A partial Wayland interface observation remains in the companion inventory because lock v5 has no `protocolVersion` field. Stage 3 must define the required interface-set completeness rule before the lock can adopt this evidence.

#### OXY-C005

Recorded upstream ticket dependencies were `OXY-A004`, `OXY-A006`.

- **OXY-D001 input:** `qualification-lock.schema.json` binds `measurementPolicy.{scoringAnchors,assessors,fuzzCorpora,securityPatchRehearsal}` as path-less digests; the repository convention `qualification/staged/<field>.json` is proposed as their referent and should be typed by Stage 3.
- **External-lock decision:** The external lock has per-contract `epistemicStatus` values rather than one root status. When every active contract is `ku-gating`, readiness verifies the staged proposal. Otherwise, readiness verifies the active lock.
- CI run for `63eafb2` was red (developer-host rustup paths in readiness fixtures); corrected in `ac14a9e`; gates re-verified on a clean checkout via CI before archive claims are relied upon.
- A staged external-contract proposal may satisfy the typed `externalContractLock` reference only while the `external-distribution-schema-snapshots-and-verifiers` KU independently gates; OXY-D001 must adopt or replace the proposal before clearing that KU.

## Epic D execution record

[Structured archive](../tasks/completed/EPIC-D-readiness-reconciliation.yaml)

Close this Stage 4 iteration without crossing an unresolved upstream decision. This epic produces a reconciliation report and routes required changes back to Stage 3.

### Completion

- **Date:** 2026-08-29
- **Outcome:** OXY-D001 completed with `.constitution/reports/pre-implementation-readiness.md`; its 15 classification rows are 0 resolved KK, 9 retained KU, and 6 blocked external input. Both readiness flags remain false, and no specification edit was applied.

#### Ticket outcomes

- **OXY-D001** — `.constitution/reports/pre-implementation-readiness.md` consolidates the validator results, spike recommendations, hardware and assessor inputs, lock-input gaps, decisions, blocked external inputs, and the Stage 3 reconciliation checklist. `cargo run -q -p xtask -- lock status --gate candidate-implementation` exited 2 (valid but open); `cargo run -q -p xtask -- lock status --gate measurement` exited 2 (valid but open); `cargo run -q -p xtask -- contracts validate`, `cargo run -q -p xtask -- external-contracts verify`, `cargo run -q -p xtask -- evidence verify qualification/fixtures/evidence/positive-derived.json`, `cargo run -q -p xtask -- baseline validate --input qualification/fixtures/baselines/complete.synthetic.json`, `cargo run -q -p xtask -- measurement validate --input qualification/fixtures/measurements/complete.synthetic.json`, and `cargo run -q -p xtask -- measurement validate --input qualification/fixtures/sample-validity/complete.synthetic.json` each exited 0. Decisions adopt external-fixture sidecar validation, align the GTK and AT-SPI package rows, require `issuingFamily` and a cap-1 rejection fixture, assign baseline-validation ownership, retain Windows excerpt fixtures, and generalize migration fixtures; the Ubuntu capture bound, Tier 1 host inputs, Wayland interface-set completeness, and offline advisory policy remain deferred. The Stage 3 reconciliation checklist is the next action. Independently actionable now, subject to its stated order, are T1.1, T1.6, T2.5, T2.6.1, T2.6.2, and T3.5. Approval-dependent rows are T0.1-T0.4; the semantic-role branch T1.2-T1.3, T2.1-T2.2, T3.1-T3.1a, T5.4-T5.6, T7.1, and T8.1-T8.2; the layout branch T1.4-T1.5, T2.3-T2.4, T3.3-T3.4d, T4.1-T4.2, T5.1-T5.3, T6.1-T6.3, and T8.4; and T8.5. T2.6.3 and T7.2 remain blocked external inputs owned by OXY-B007; lock bindings in T3.3 remain open until the named hardware and assessor inputs arrive.

#### OXY-D001 Deviations & Justifications

- **Touched Files:** `.constitution/tasks/completed/EPIC-D-readiness-reconciliation.md`, `.constitution/tasks/critical-path.md`, and `.constitution/tasks/changelog.md`
- **Justification:** These three tasks-file edits are the execution skill's Step 6 closeout: archive Epic D, recompute the critical path, and update the changelog. They follow the identical Epic B closeout precedent in `.constitution/tasks/completed/EPIC-B-readiness-research.md`. Version v0.4.0 is a plan-bookkeeping bump that records completion and zero active points, not the next Stage 4 version for new work; that version follows Stage 3 reconciliation as this ticket states.

### Original dependencies, scope, and execution notes

The following notes supplement the structured ticket records.

#### OXY-D001

Recorded upstream ticket dependencies were `OXY-A007`, `OXY-B001`, `OXY-B002`, `OXY-B003`, `OXY-B004`, `OXY-B005`, `OXY-B006`, `OXY-B007`, `OXY-B008`, `OXY-C005`.

The scope record included these qualifications.

- `.constitution/tech-spec/` (name the required Stage 3 pass; don't perform it in this ticket)
- `.constitution/tasks/` (the next Stage 4 version follows upstream reconciliation)

### OXY-D001 Inputs from Epics A and C

The reconciliation report must name these Stage 3 revisions:

- `.constitution/tech-spec/data-models/capability-traceability.schema.json` `mappings[].contractTests[]` identifies a contract test but has no physical file location.
- `.constitution/tech-spec/data-models/accessibility-map.schema.json` `reverseActions[].textLayoutBinding` has no text-layout generation value.
- `.constitution/tech-spec/data-models/specification-phase.schema.json` `promotionEvidence.layoutQualification`, `finalContractSet`, `targetMatrix`, `losingCandidateRemoval`, and `billOfMaterials` use generic evidence references instead of typed schemas.
- `.constitution/tech-spec/data-models/raw-measurement.schema.json` omits the `$schema` property, so raw-measurement instances cannot self-declare their schema.
- `.constitution/tech-spec/data-models/raw-measurement.schema.json` doesn't state that `samples[].monotonicNs` is non-decreasing per `(constraintId, launch)`.
- No Stage 3 schema defines `qualification-lock.schema.json#measurementPolicy.sampleValidityRules`; `qualification/schemas/sample-validity.schema.json` is the proposed staged schema and its digest is the proposed binding value.
- The proposed external-contract lock values in `qualification/schemas/external/proposed-external-contract-lock.json` await Stage 3 adoption.
- `xtask environment inspect` writes the `PATH.inventory.json` companion artifact, but no Stage 3 schema defines it and `qualification-lock.schema.json#referenceEnvironments` has no typed reference to it.
- Wayland interface-set completeness has no Stage 3 rule. The companion inventory retains a partial observed `protocolVersion`, which lock v5 cannot represent.
- OXY-D001 must confirm the temporary 256 KiB capture bound for `wayland-info` and `xdpyinfo` against real Ubuntu 26.04 output sizes. Truncated output remains fail-closed.
- `qualification-lock.schema.json#measurementPolicy.{scoringAnchors,assessors,fuzzCorpora,securityPatchRehearsal}` binds path-less digests; the repository convention `qualification/staged/<field>.json` is the proposed referent and needs Stage 3 typing.
- `qualification-lock.schema.json#resolvedTools` deliberately has no `pathRoot`: campaign-host paths and tool records remain only in `qualification/staged/fuzz-corpora.json` `hostToolRecords` and bind through `measurementPolicy.fuzzCorpora`. The proposed `pathRoot` schema addition and campaign-host `resolvedTools` transformation are withdrawn because `xtask/src/toolchain/lock.rs` and `xtask/src/contracts/readiness.rs` reject them.
- Dependency advisory validation is deferred: `cargo deny --offline check advisories` and `cargo audit` can use a host-cached RustSec database, but the repository has no pinned vendored advisory database for CI. CI runs `cargo deny check licenses bans sources` until OXY-D001 records a pinned offline advisory database and its refresh policy.
- The staged native toolchain supports only `x86_64-unknown-linux-gnu`; other Tier 1 hosts are an OXY-D001 lock input.
- Platform and accessibility baselines are validated by `contracts validate`. Workload, scoring-anchor, corpus, and sample-validity baseline validation have no owning command; `measurement validate` covers sample-validity records only. Stage 3 and Stage 4 must assign owners for the remaining baseline validation.
- Template generation command surface remains deferred until the measurement-harness contract exists. The `generate_templates` and `compute_comparison_bounds` library APIs remain the interim interface.

### OXY-D001 Inputs from Epic B

The reconciliation report must name these Stage 3 revisions, retained gating known unknowns, and blocked external inputs. Each bullet cites the section of the Epic B deliverable that produces it.

- Reconcile the Wayland and X11 GTK protocol rows: [SPK-B003, `Spec edits required`](../spikes/SPK-OXY-B003.md#spec-edits-required) and [SPK-B004, `Spec edits required`](../spikes/SPK-OXY-B004.md#spec-edits-required) both propose the Ubuntu `libgtk-4-1` `4.22.2+ds-1ubuntu1` package identity. OXY-D001 must confirm that both rows remain aligned and keep the `gtk4` crate `v4_20` API-binding ceiling distinct from the reference package identity.
- Reconcile the Wayland and X11 AT-SPI protocol rows: [SPK-B003, `Spec edits required`](../spikes/SPK-OXY-B003.md#spec-edits-required) proposes the Ubuntu `at-spi2-core` `2.60.0-1` package identity for Wayland with cited upstream 2.60.6 XML source-floor evidence, and [SPK-B004, `Spec edits required`](../spikes/SPK-OXY-B004.md#spec-edits-required) proposes `at-spi2-core` `2.60.0-1` for X11. OXY-D001 must confirm that both rows remain aligned and keep the upstream 2.60.x XML source floor distinct from the reference package identity.
- Reconcile the Linux screen-reader selection: the Orca-to-AT-SPI statement remains a gating KU in both environments under [SPK-B004's bounded Orca documentation probe](../spikes/SPK-OXY-B004.md#question). SPK-B003's older Orca 47.2 and AT-SPI development-documentation citations are non-closing supporting evidence.
- Reconcile the whole `qualification/fixtures/external-contracts/` tree and its sidecar ownership. [SPK-B001's evidence preservation convention](../spikes/SPK-OXY-B001.md#evidence-preservation-convention) preserves canonical `.html` bytes in `macos/` with same-stem `.source.json` sidecars, including `qualification/fixtures/external-contracts/macos/s03-nsview-display-link.html` plus `qualification/fixtures/external-contracts/macos/s03-nsview-display-link.html.source.json` and `qualification/fixtures/external-contracts/macos/s20-nsworkspace-did-wake.html` plus `qualification/fixtures/external-contracts/macos/s20-nsworkspace-did-wake.html.source.json`. [SPK-B003, `Spec edits required`](../spikes/SPK-OXY-B003.md#spec-edits-required) is the sole authority for the 11 `wayland/` fixtures and [SPK-B004, `Spec edits required`](../spikes/SPK-OXY-B004.md#spec-edits-required) is the sole authority for the 15 `x11/` fixtures. These three directories follow the Epic C [`source.json` convention](../../qualification/schemas/external/README.md): `path` and `licenseSource.path` are upstream-repository-relative, and source-file sidecars use an SPDX-only `license`. Ubuntu package-page captures use `LicenseRef-page-copyright-notice`, `licenseSource` pointing at `https://ubuntu.com` and `legal/terms-and-policies/intellectual-property-policy`, `licenseUrl` `https://ubuntu.com/legal/terms-and-policies/intellectual-property-policy`, and the identical required `licenseNote`; every numbered edit quotes the commit-pinned `retrievalUrl` that its sidecar table records. [SPK-B002's 77 `windows/sNN-*.md` fixtures](../spikes/SPK-OXY-B002.md#spec-edits-required) are the recorded exemption: they retain an in-file provenance header and no sidecar because no Windows host can yet fetch the canonical bytes. When a Windows host exists, OXY-D001 must decide whether to convert those fixtures to canonical bytes with sidecars or accept the excerpt form. `qualification/fixtures/external-contracts/accessibility/candidate-neutral-role-registry.json` and `qualification/fixtures/external-contracts/accessibility/candidate-neutral-role-registry.json.sha256` ([SPK-B001, `Stage 3 semantic-role decision and P2R registry freeze`](../spikes/SPK-OXY-B001.md#stage-3-semantic-role-decision-and-p2r-registry-freeze)) are repository-generated artifacts outside the upstream-fixture convention. No validator owns external-fixture `source.json` sidecars: `xtask external-contracts verify` checks only the hard-coded `SNAPSHOTS` table under `qualification/schemas/external/`, while `digests::validate_workspace` walks only `.constitution/tech-spec/contracts/*.json`. OXY-D001 must decide whether to extend a validator to `qualification/fixtures/external-contracts/**/*.source.json` or to record manual enforcement as the accepted gap.
- Route new domain terms to the Stage 1 glossary at `.constitution/prd/glossary.md` before Stage 3 adopts them: `ordinary visit` and `attempted ordinary visits` ([SPK-B005, `Question`](../spikes/SPK-OXY-B005.md#question)); `layout prequalification suite` ([SPK-B005, `Layout prequalification additions inventory`](../spikes/SPK-OXY-B005.md#layout-prequalification-additions-inventory)); `second-configuration score-4 evidence` ([OXY-B007 access register, `Purpose and scope`](reference-hardware-access.md#purpose-and-scope)); `semantic-role registry` ([SPK-B001, `Stage 3 semantic-role decision and P2R registry freeze`](../spikes/SPK-OXY-B001.md#stage-3-semantic-role-decision-and-p2r-registry-freeze)); `authorship independence` ([OXY-B008 assessor record, `Independence rules`](qualification-assessors.md#independence-rules)); the `display-epoch equality tuple`, including its `targetModeSignature` component, as a refinement of the glossary's existing `Display epoch` entry ([SPK-B002, `B002-WIN-10 two-stream, two-display procedure`](../spikes/SPK-OXY-B002.md#b002-win-10-two-stream-two-display-procedure)); and `campaign host` (a toolchain host that runs fuzz/security campaigns and is explicitly not a qualification environment; basis of the `reference: false` exemption and the `campaign-host-tool-records` KU; [SPK-B006, `Instrumentation and campaign procedure`](../spikes/SPK-OXY-B006.md#instrumentation-and-campaign-procedure)).

Each spike specifies its KU delta in isolation. OXY-D001 must compose `KNOWN_UNKNOWN_BINDINGS` from all deltas (B002 +5, B003 +11, B004 +0, B005 +1, B006 -1). B004's 10 retained gates add no string because the existing `minimum-platform-and-protocol-versions`, `complete-ime-editing-geometry-and-accessibility-maps`, `independent-presentation-opportunity-sources`, and `capability-and-platform-baselines` strings already cover them. Update the three distinct exact-set assertions before running `test-all`: `xtask/src/commands/lock_tests.rs` `committed_candidate_gate_is_valid_but_open_with_the_exact_ku_set`, which derives from committed `qualification-lock.json`, applies all deltas and changes 13 to 29 (`13 + 5 + 11 + 0 + 1 - 1`); `xtask/src/commands/lock_tests.rs` `cleared_ku_without_evidence_remains_open_with_the_exact_remaining_ku_set` and `crates/oxyflut-qualification/src/readiness.rs` `clearing_a_ku_string_without_its_evidence_keeps_the_gate_open`, which derive from `qualification/fixtures/readiness/cleared-without-evidence.json`, apply only B005 +1 and B006 -1 and each remains 12 (`12 + 1 - 1`). OXY-D001 must also compose the final `schema_count` and `instance_count` pair for the `xtask/src/contracts/schema.rs` test assertions from the per-spike deltas: SPK-B001 +2 schemas and +1 contract instance, SPK-B005 +3 schemas, changing 18/6 today to 23/7; after all header edits, OXY-D001 also regenerates the generated-binding golden once because SPK-B001 is the only spike that touches the header.

**Stage 3 revisions required by each spike**

- `.constitution/spikes/SPK-B001.md`, [Spec edits required](../spikes/SPK-OXY-B001.md#spec-edits-required): four atomic macOS deployment-target retentions (`.constitution/tech-spec/stack.md` `Platform qualification pins` macOS row, `.constitution/tech-spec/contracts/platform-contracts.json` `environments.macos.minimumVersion` and `environments.macos.openQuestions`, and `.constitution/tech-spec/contracts/qualification-lock.json` `referenceEnvironments.macos-arm64.minimumVersion`), the accessibility-KU guard on `complete-ime-editing-geometry-and-accessibility-maps`, and the D0 semantic-role prerequisite that creates `.constitution/tech-spec/data-models/semantic-role-registry.schema.json`, `.constitution/tech-spec/data-models/semantic-role-registry-snapshot.schema.json`, `.constitution/tech-spec/contracts/semantic-role-registry.json`, and the two schema-fixture directories `qualification/fixtures/contracts/semantic-role-registry/` and `qualification/fixtures/contracts/semantic-role-registry-snapshot/`; migrates `.constitution/tech-spec/data-models/accessibility-map.schema.json` from `urn:oxyflut:schema:accessibility-map:5` to `:6` with keyed `forward.roles`; generates `SemanticRole` and `OXY_SEMANTICS_ROLE_*` constants in `oxyflut-public.rs`, `oxyflut-substrate.rs`, and `oxyflut-substrate.h`; advances `.constitution/tech-spec/contracts/oxyflut-substrate.h` `OXY_SUBSTRATE_ABI_VERSION` from `10u` to `11u`, mirrors ABI 11 in `qualification/fixtures/native/interface.json`, renames `xtask/src/contracts/native_tests.rs` `abi_seven_through_nine_fail_before_callbacks_install` to `abi_seven_through_ten_fail_before_callbacks_install` and changes its rejected range from `7..=9` to `7..=10`, and regenerates `qualification/fixtures/native/layout.x86_64-unknown-linux-gnu.json` through the macro-based `qualification/fixtures/native/layout-probe.c.in` after the header update with `"abiVersion":11`, reviewing every size, alignment, offset, and nullability value; regenerates `qualification/fixtures/generated-bindings/oxyflut-substrate.rs` and `qualification/fixtures/generated-bindings/oxyflut-substrate.rs.sha256` using the pinned bindgen and `sha256sum` commands after the header edit, reviews the generated ABI-11 constant and every `OXY_SEMANTICS_ROLE_*` constant, and requires `contracts validate` to byte-compare the golden and its digest sidecar; adds the `CAP-SEM-001` and `CAP-SEM-002` bindings in `.constitution/tech-spec/contracts/capability-traceability.json`; removes `"roles"` from `xtask/src/contracts/traceability/edges.rs` `REQUIRED_ACCESSIBILITY_CATEGORIES`; adds the `contracts/semantic-role-registry.json` physical contract edge for `CAP-SEM-001` and `CAP-SEM-002`; adds the generated `SemanticRole`, `OXY_SEMANTICS_ROLE_*`, and registry-pointer symbol edges for those capabilities; and records the breaking migration note in `.constitution/tech-spec/changelog.md`.
- `.constitution/spikes/SPK-B002.md`, [Spec edits required](../spikes/SPK-OXY-B002.md#spec-edits-required): the source-fixture capture procedure that must run before any Windows status promotion, then the ten numbered edits, which set `environments.windows.timing.{status,interactiveOpportunitySource,independentMeterSource,perDisplayAssociation,evidence}` and `environments.windows.recoveryBaseline.{status,path,sha256}` in `.constitution/tech-spec/contracts/platform-contracts.json`; append five new strings to both `.constitution/tech-spec/contracts/qualification-lock.json` known-unknown arrays; add five `KNOWN_UNKNOWN_BINDINGS` rows in `crates/oxyflut-qualification/src/readiness.rs`; update the exact `known_unknowns` set in `xtask/src/commands/lock_tests.rs`; and append a `Decision` paragraph to `.constitution/tech-spec/adrs/ADR-0005-platform-hosts.md`.
- `.constitution/spikes/SPK-B003.md`, [Spec edits required](../spikes/SPK-OXY-B003.md#spec-edits-required): the replacement `environments.wayland.protocols` array, including the `wl_display` and `wl_registry` rows, and the `environments.wayland.{minimumVersion,openQuestions,ime.numericNegotiation,timing.interactiveOpportunitySource,timing.independentMeterSource,timing.presentationFeedback,timing.perDisplayAssociation,accessibilityMaps,recoveryBaseline,allocations.focused,allocations.integrated}` values in `.constitution/tech-spec/contracts/platform-contracts.json`; the 30-evidence-object capture map; the replacement Wayland row in `.constitution/tech-spec/stack.md` `Platform qualification pins`; the eleven new strings, including `wayland-drm-vblank-calibration-acceptance-bound`, in `.constitution/tech-spec/contracts/qualification-lock.json`; the acceptance-bound prose belongs in the schema-defined `environments.wayland.timing.independentMeterSource` string field; eleven `KNOWN_UNKNOWN_BINDINGS` rows in `crates/oxyflut-qualification/src/readiness.rs`; the exact 24-element `known_unknowns` set in `xtask/src/commands/lock_tests.rs`; and the appended `Consequences` text in `.constitution/tech-spec/adrs/ADR-0005-platform-hosts.md`.
- `.constitution/spikes/SPK-B004.md`, [Spec edits required](../spikes/SPK-OXY-B004.md#spec-edits-required): the nine numbered edits that set the X11 row in `.constitution/tech-spec/stack.md` `Platform qualification pins`, set `environments.x11.reference`, the `GTK`, `X Present`, and `AT-SPI` protocol rows, `environments.x11.timing.presentationFeedback`, `environments.x11.timing.independentMeterSource`, and `environments.x11.ime.{evidence,status,numericNegotiation}` in `.constitution/tech-spec/contracts/platform-contracts.json`, retain `environments.x11.minimumVersion` and `environments.x11.status` as `ku-gating`, and set `referenceEnvironments.x11-linux-x86_64.operatingSystem` while retaining its `minimumVersion` and `systemPackageLockDigest` as `null` in `.constitution/tech-spec/contracts/qualification-lock.json`. Edit 1 retains the `minimum X server and protocol versions are gating KUs` clause in `.constitution/tech-spec/stack.md`.
- `.constitution/spikes/SPK-B005.md`, [Spec edits required](../spikes/SPK-OXY-B005.md#spec-edits-required): the new layout contracts and the atomic qualification-lock v5-to-v6 migration described in the layout bullet below.
- `.constitution/spikes/SPK-B006.md`, [Spec edits required](../spikes/SPK-OXY-B006.md#spec-edits-required): create `qualification/staged/fuzz-corpora.json` and `qualification/staged/security-patch-rehearsal.json` from the canonical bytes and bind their digests in `.constitution/tech-spec/contracts/qualification-lock.json` `measurementPolicy.fuzzCorpora` and `measurementPolicy.securityPatchRehearsal`; use a `licenses` array for every corpus set and `maxLenBytes` for every ingress; retain campaign-host tool records only in `qualification/staged/fuzz-corpora.json` `instrumentation.campaignToolchain.hostToolRecords`, bound through `measurementPolicy.fuzzCorpora`. Non-reference campaign-host tool records with `reference: false` are an explicit exemption from the register's prohibition on adding `thinkpadp14s` hardware, GPU, driver, or access information to the qualification lock because they identify a toolchain rather than a qualification environment; each new campaign host re-binds `measurementPolicy.fuzzCorpora`. The proposed `resolvedTools` transformation and `pathRoot` schema edit are withdrawn because `xtask/src/toolchain/lock.rs` and `xtask/src/contracts/readiness.rs` reject them; after admission passes, remove `fuzz-corpora` and `security-patch-rehearsal` and add `campaign-host-tool-records` to both known-unknown arrays (a net reduction of one); replace their two `KNOWN_UNKNOWN_BINDINGS` rows in `crates/oxyflut-qualification/src/readiness.rs` with `campaign-host-tool-records`, bound to `measurementPolicy.fuzzCorpora` with evidence path `qualification/staged/fuzz-corpora.json` and upstream owner `OXY-D001`; remove the two policy KUs and add `campaign-host-tool-records` to all four KU arrays in `qualification/fixtures/readiness/invalid.json` and `qualification/fixtures/readiness/cleared-without-evidence.json`; and update the exact KU sets in `xtask/src/commands/lock_tests.rs`. The enumerated `known_unknowns` vectors are lexicographic, so `campaign-host-tool-records` sorts first.

**Gating known unknowns each spike retained**

- SPK-B001 `Decision register`: 12 gating KUs against 6 KK rows — the macOS deployment target, the input method editor transcript, the numeric and sensitive-field policy, both allocation accessibility maps, timing-observer independence, display migration, both allocations' service routing, both allocations' recovery injection, and immutable evidence publication.
- SPK-B002 `Question` table: 20 gating KUs and 0 KK rows — the minimum Windows build, SDK installation, Win32 and TSF interface fixtures, ACP UTF-16 conversion, input scopes, UI Automation provider baseline and maps, integrated inventory, per-output timing and variable refresh, acknowledgement source, service routing, topology and resize inputs, DXGI device-loss signals, device-loss, resize, topology, and surface-loss recovery, and immutable evidence.
- SPK-B003 Table 1: 13 gating KUs against 8 KK rows — the Ubuntu compositor session and package lock, the GTK release floor on the reference, the Linux screen-reader selection gate, the IME operation-unit transcript, the AT-SPI scalar-to-`TextIndex::Logical` representation, the AT-SPI text, caret, selection, and editable transcript, both allocation accessibility maps, the independent presentation-opportunity meter, both allocations' service routing, and both allocations' recovery injection.
- SPK-B004 Table 1: 10 gating KUs against 4 KK rows — the native X server and extension floor, the IBus GTK transcript, the Orca version-pinned assistive-technology documentation, both allocation AT-SPI maps, the independent timing meter and per-output association, both allocations' interface inventory and service routing, and both allocations' recovery injection.
- SPK-B005 Table 1 row 6: 1 gating KU against 5 KK rows — `measurementPolicy.layoutVisitCap` stays `null` and `layout-visit-cap` stays in both known-unknown arrays until the bounded 48-tuple timing probe supplies schema-valid evidence under `CON-PERF-001`. The 48-tuple probe is gated on [the blocked macOS arm64 and Windows x86-64 hardware rows `B007-Q01` and `B007-Q02`](reference-hardware-access.md#answers), which are listed below under `Hardware register blocked rows`; it isn't actionable until both rows are unblocked.
- SPK-B006 Table 1 row 1: 1 gating KU against 5 KK rows — no disclosed upstream engine patch applies to every frozen Flutter line and both consumption paths, because the candidate `08da33b` libpng fix is already incorporated by all three resolved engine pins.

**Hardware register blocked rows**

- `.constitution/reports/reference-hardware-access.md`, `Answers` and `Reference conformance and feasibility`: macOS arm64 and Windows x86-64 are BLOCKED — B007-Q01, B007-Q02, B007-Q05, B007-Q06, B007-Q09, and B007-Q10 have no named owner, access procedure, reference comparison, or distinct second configuration. `Spec edits required` authorizes no Stage 3 edit, and the register explicitly forbids adding `thinkpadp14s` to the qualification lock. Non-reference campaign-host tool records with `reference: false` at `qualification/staged/fuzz-corpora.json` `instrumentation.campaignToolchain.hostToolRecords` are an explicit exemption because they identify a toolchain, not a qualification environment, and carry no GPU, driver, or access data; each new campaign host re-binds `measurementPolicy.fuzzCorpora`.
- `.constitution/reports/reference-hardware-access.md`, `Reference conformance and feasibility`: the CONFIRMED Wayland x86-64 and X11 x86-64 rows are one non-reference NixOS 26.05 machine and supply no second-configuration score-4 evidence, so `hardware-gpu-driver-and-system-package-locks` remains an open lock input.

**Assessor record and authorship-independence governance**

- `.constitution/reports/qualification-assessors.md`, `Question` row Q4 and `Second-assessor confirmation procedure`: no distinct second human is named, available, or confirmed. This is the OXY-B008 stop condition and a blocked external input, not a technical gap. `measurementPolicy.assessors` stays `null` and `scoring-anchors-and-two-assessors` stays in both known-unknown arrays.
- `.constitution/reports/qualification-assessors.md`, `Assessor 1 independence determination` and `Spec edits required`: Stage 1 must first approve and apply the exact `.constitution/prd/constraints.md` `Substrate selection policy` sentence forbidding a candidate's implementation or evidence author from serving as its independent scorer; only afterward may Stage 3 update the conforming qualification contracts. Until then assessor 1's disclosed authorship is a gating conflict whose only representable mitigation is whole-candidate replacement.
- `.constitution/reports/qualification-assessors.md`, `Schema representability and recusal` and `Spec edits required`: the per-criterion recusal option is a blocked future Stage 3 full qualification-evidence v5-to-v6 migration inventory, not a standalone schema edit. It changes `.constitution/tech-spec/data-models/qualification-evidence.schema.json` root `assessors`, `$defs.assessorScore`, `$defs.score.properties.assessorScores`, `$defs.score.required`, and `properties.recusedAssessorIds`; advances its identity and `schemaVersion`; updates supersession, direct-schema and production-readiness fixture corpora and their digest dependents; and adds migration, semantic-validator, Rust-identity, README, and changelog changes. The gated evidence-schema migration also requires the ADR digest-regeneration cascade: first rewrite the ADR's selected-evidence citation, then rehash the ADR and propagate its final digest through `acceptedAdr0010` and every production-3b negative phase fixture while preserving each declared negative condition. It requires Stage 1 approval first.
- `.constitution/reports/qualification-assessors.md`, `Question` row Q2: the scoring anchors are unfrozen, so `measurementPolicy.scoringAnchors` stays `null` and the anchor workshop needs two accepted assessors before it can run.

**Layout-visit contracts, schemas, and version migration proposed by SPK-B005**

- `.constitution/spikes/SPK-B005.md`, `Durable corpus bytes` and `Layout prequalification additions inventory`: create `qualification/staged/layout-visit-corpus.json` with SHA-256 `4972e43333984047b5a1d84200d5b89a29c5b59e47c5aca8773379320f2c6c84`, `qualification/staged/layout-visit-counting-rules.json` with SHA-256 `6cd0d7c7b06587525d9127f15cceecdd6f9c21b8a62be93c70c9b3756ca459c2`, `.constitution/tech-spec/data-models/layout-qualification-record.schema.json` with SHA-256 `09d96af49384e47ee6154f386af2ef771985516a61c843d561835654283bd7b1`, `.constitution/tech-spec/data-models/layout-prequalification-run.schema.json` with SHA-256 `76dfee7dfcdfdd49e2d67afdf83ab43c29dbb6513652a8023b0869a7d59293e2`, and `.constitution/tech-spec/data-models/layout-prequalification-suite.schema.json` with SHA-256 `27e3a876f3b8d5e88ad43089a9eff0c7ce225a6d9cece5fcd789f7759c05c924`.
- `.constitution/spikes/SPK-B005.md`, [Counting-rules interpretation and Stage 3 validator requirements](../spikes/SPK-OXY-B005.md#counting-rules-interpretation-and-stage-3-validator-requirements): treat the `text` family as nonordinary, `policyCaps` as the normative per-family bound, and the model's global `CAP=2` only as a candidate bound. The validator must derive a cap from `policyCaps[family]` only when `family` isn't in `nonOrdinaryFamilies`; for a fixture whose `family` is in `nonOrdinaryFamilies`, its ordinary child-layout-event cap source is the issuing ordinary policy family, `policyCaps[issuingFamily]`. Route the required `issuingFamily` corpus-schema field to OXY-D001: when the corpus and counting-rules blocks next re-freeze, it must add the field for every nonordinary fixture and reject an absent field or a value absent from `policyCaps`. Before binding, OXY-D001 must decide whether to add a cap-1 rejection fixture; adding that fixture or the required `issuingFamily` field re-freezes the four canonical blocks.
- `.constitution/spikes/SPK-B005.md`, [Spec edits required](../spikes/SPK-OXY-B005.md#spec-edits-required): add `layoutVisitCorpus`, `layoutQualificationRecordSchema`, `layoutPrequalificationRunSchema`, `layoutPrequalificationSuiteSchema`, `layoutVisitCountingRules`, and `layoutPrequalificationIdentities` to `$defs.measurementPolicy` and `$defs.resolvedMeasurementPolicy` in `.constitution/tech-spec/data-models/qualification-lock.schema.json`; migrate `.constitution/tech-spec/contracts/qualification-lock.json` `schemaVersion` from `5.0.0` to `6.0.0` with those six bound fields; retain the frozen `qualification-lock-v6-changelog-entry` in `.constitution/tech-spec/changelog.md` as the v5-to-v6 migration note; add `qualification/fixtures/contracts/migration/qualification-lock-v5-to-v6.input.json` and `qualification/fixtures/contracts/migration/qualification-lock-v5-to-v6.expected.json`; and extend `xtask/src/contracts/schema.rs` `validate_migration_fixture` with a matching contract test that derives v6 and byte-compares the expected fixture. `sampleValidityRules` and `layoutVisitCap` stay `null`, both readiness flags stay `false`, and `layout-visit-cap` stays in the known-unknown arrays.
- `.constitution/spikes/SPK-B005.md`, `Version migration inventory`: 56 active-version-dependent paths under `xtask/` and `qualification/` must move from `"0.15.0"` to `"0.16.0"`, classified `R`, `R+D`, and `R+N`, together with `.constitution/tech-spec/guidelines.md` (both `v0.15.0` literals and the layout-prequalification validation-command row), `.constitution/tech-spec/stack.md` `Version` bullet and its Scope guard's sole `v0.15.0` reference, and the `specificationVersion` fields in `specification-phase.json`, `platform-contracts.json`, and `capability-traceability.json`, plus the `v0.16.0` entry prepended to `.constitution/tech-spec/changelog.md`.
- `.constitution/spikes/SPK-B005.md`, [Spec edits required](../spikes/SPK-OXY-B005.md#spec-edits-required): the public and qualification contract changes — `LayoutResult.attempted_ordinary_visits` and its migration note in `oxyflut-public.rs`, `LayoutTransactionCounters` and `CandidateProbe::run_layout_fixture` in `oxyflut-qualification.rs`, the `urn:oxyflut:schema:qualification-lock:6` identifier in `xtask`, the new `layout-prequalification validate` command, and the new validator and schema fixture sets.
- `.constitution/spikes/SPK-B005.md`, `Next bounded probe` and `Sample-validity policy`: the unscored 48-tuple prequalification probe profile (2 candidates x 4 environments x 6 passing fixtures, 20 launches, 300 warmup and 500 measured frames) and the no-exclusion sample-validity rule that requires `measurementPolicy.sampleValidityRules` to be exactly `null` for this probe. Stage 3 must also append the unscored-probe allowance to the `.constitution/tech-spec/stack.md` Scope guard.
- Route `.constitution/prd/constraints.md` `Performance and resource constraints` paragraph beginning "The numeric common-case node-visit limit" to Stage 1: replace its gating condition with "The numeric common-case node-visit limit for CAP-LAY-001 remains a gating known unknown until the prequalification lock binds candidate and environment identities and the 48-tuple timing probe supplies schema-valid evidence under CON-PERF-001 on unblocked reference hardware." The corpus is created by the SPK-B005 Stage 3 edits, so its existence cannot remain the condition.
- Route `.constitution/architecture/risks.md` `ARC-R02` `Mitigation or follow-up` to Stage 2: record the corpus and Table 4 finite per-policy visit-cap freeze as partially discharged; retain the numeric global layout-visit cap as the remaining gating condition until the prequalification lock binds candidate and environment identities and the 48-tuple timing probe supplies schema-valid evidence under CON-PERF-001 on unblocked reference hardware.

**Fuzz-corpus and security-patch staged inputs and toolchain pin from SPK-B006**

- `.constitution/spikes/SPK-B006.md`, `Canonical staged inputs`: `qualification/staged/fuzz-corpora.json` has SHA-256 `59f239e1e9dffbca7eb9d15be6cb69139435a74d4d86b0c6d8e0ddcc1b93b80d` (15,991 bytes) and `qualification/staged/security-patch-rehearsal.json` has SHA-256 `82037d5fd08495aee0ff2a2c2e7e8a4b9ade4c2f76b65f966586a5872667d9bd` (2,000 bytes). Both staged artifacts pin `LC_ALL=C` and bind `measurementPolicy.fuzzCorpora` and `measurementPolicy.securityPatchRehearsal`, whose current values are `null`.
- `.constitution/spikes/SPK-B006.md`, `Recommendation` and `Synthetic patch and expected result`: the shared rehearsal is the predeclared synthetic patch `OXY-SYN-SEC-001` with the four frozen post-patch tests `checked_rgba_bytes_accepts_4096_by_4096_rgba`, `checked_rgba_bytes_rejects_4097_by_4096_rgba`, `checked_rgba_bytes_rejects_u32_max_square_without_decoder_or_adapter_call`, and `asset_decode_replays_image_registry`, which the qualification scaffold does not yet define.
- `.constitution/spikes/SPK-B006.md`, `Instrumentation and campaign procedure` and [Spec edits required](../spikes/SPK-OXY-B006.md#spec-edits-required): the campaign toolchain pin is the dated `nightly-2026-08-12` selector resolving commit `3d6c19bb9ab4798ecfb2ee943df01a811720fc27`, with `cargo-fuzz` 0.13.2, GNU Time 1.10 CPU accounting, a 5-second timeout, cumulative process CPU across resumed shards, an executable-hash preflight, and `LC_ALL=C` pinned in `runCommand` and the applicable preflight steps. The rolling `nightly` record is inadmissible. For each actual campaign host, Stage 3 must retain the selected tool record only in `qualification/staged/fuzz-corpora.json` `instrumentation.campaignToolchain.hostToolRecords`, bound through `measurementPolicy.fuzzCorpora`; non-reference campaign-host tool records with `reference: false` are an explicit exemption from the register's prohibition because they identify a toolchain rather than a qualification environment, and each new campaign host re-binds `measurementPolicy.fuzzCorpora`; the proposed `resolvedTools` transformation and `pathRoot` schema edit are withdrawn because `xtask/src/toolchain/lock.rs` and `xtask/src/contracts/readiness.rs` reject them. After staged-input admission, replace `fuzz-corpora` and `security-patch-rehearsal` with `campaign-host-tool-records`, whose `KNOWN_UNKNOWN_BINDINGS` row binds `measurementPolicy.fuzzCorpora` to `qualification/staged/fuzz-corpora.json` with upstream owner `OXY-D001`; retain it until every campaign host that produced evidence has a complete selected record. Leave `resolved-tool-digests` as OXY-A008's separate `resolvedTools` gate.
- `.constitution/spikes/SPK-B006.md`, `Frozen corpus sources`: all eight architecture ingress categories map to five immutable source sets with 18 SHA-256-verified seed byte streams and six retained license notices, including both Apache-2.0 and MIT notices for `image` and the `Unicode-3.0` identifier for the Unicode 16.0.0 snapshot.
