---
id: ADR-0010
status: proposed
date: 2026-08-26
certainty: open
decision: OD-01
evidence:
  kind: ruling
  ref: ".constitution/reports/2026-08-09-interview-prd.md#substrate-decision-gates"
  date: 2026-08-25
  note: "The ruling establishes the selection process. Applying it requires immutable qualification evidence and a final decision."
---

# Production rendering substrate

## Context

The focused standalone SDK candidate and integrated engine candidate are concrete enough to build, but neither has passed the complete P0 and nonfunctional gates. The declared qualification sequence starts with the integrated candidate and starts Tier 1 environments with Wayland. Selecting either candidate without evidence would contradict CAP-049 through CAP-052.

## Decision pending qualification

OD-01 tracks the final rendering-substrate decision. The approved qualification sequence supplies the interim rule.

Keep both candidates at Trial during Phase 3A. Qualify the integrated candidate first under the shared contracts, qualification lock, Tier 1 matrix, security gates, upgrade rehearsal, and weighted selection policy. Build and qualify the focused candidate only if the integrated candidate fails hard-gate eligibility in the first Tier 1 environment. Apply the identical frozen suite to every substrate candidate that enters qualification.

## Acceptance conditions

Phase 3B can accept this ADR only when:

- Complete first-environment evidence can produce a provisional selection after the first Tier 1 environment passes.
- At least one candidate is eligible under every hard gate in every Tier 1 environment before final acceptance.
- The zero-candidate, one-candidate, or two-candidate rule produces the final selection only after all four Tier 1 environments pass.
- The selected candidate passes the frozen common-case layout visit cap.
- The selection decision cites the immutable evidence of every candidate that entered. When two candidates are eligible, it recomputes the two-assessor consensus totals and applies the score margin or maintenance tie-break exactly.
- Every promotion reference validates against its cited immutable measurement-ready snapshot and the same product `specificationVersion`. The final snapshot and all entered environment evidence must share the verified qualification-lock lineage. [Environment-sequenced qualification readiness](ADR-0011-environment-sequenced-readiness.md#provisional-selection-artifact)
- Complete platform, input method editor, accessibility, timing, recovery, distribution, and security baselines contain no gating P0 KU.
- The losing candidate is removed from production dependencies, commands, artifacts, and contract variants.

## Alternatives considered

The integrated engine fork supplies retained engine subsystems and a language-neutral runtime controller. The standalone Impeller SDK supplies focused drawing and text with host integration owned in Rust. Compare the candidates only under the approved entry and evidence rules.

## Consequences while proposed

- Production promotion requires complete qualification and an adopted substrate decision.
- Stage 4 can plan qualification and shared-runtime work, but a provisional selection permits only adapter work in the next Tier 1 environment.
- Neither candidate is described as the production architecture.
- The integrated approach replaces the application runtime while retaining selected engine subsystems. Starling is an example of this. It provides feasibility evidence for runtime substitution.
