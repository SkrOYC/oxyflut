# Production rendering substrate

- **Status:** proposed
- **Date:** 2026-08-26

## Context

The focused standalone SDK candidate and integrated engine candidate are concrete enough to build, but neither has passed the complete P0 and nonfunctional gates. The declared qualification sequence starts with the integrated candidate and starts Tier 1 environments with Wayland. Selecting either candidate without evidence would contradict CAP-SUB-001 through CAP-SUB-004.

## Proposed decision

Keep both candidates at Trial during Phase 3A. Qualify the integrated candidate first under the shared contracts, qualification lock, Tier 1 matrix, security gates, upgrade rehearsal, and weighted selection policy. Build and qualify the focused candidate only if the integrated candidate fails hard-gate eligibility in the first Tier 1 environment. Apply the identical frozen suite to every substrate candidate that enters qualification.

## Acceptance conditions

Phase 3B can accept this ADR only when:

- Complete first-environment evidence can produce a provisional selection after the first Tier 1 environment passes.
- At least one candidate is eligible under every hard gate in every Tier 1 environment before final acceptance.
- The zero-candidate, one-candidate, or two-candidate rule produces the final selection only after all four Tier 1 environments pass.
- The selected candidate passes the frozen common-case layout visit cap.
- The selection decision cites the immutable evidence of every candidate that entered. When two candidates are eligible, it recomputes the two-assessor consensus totals and applies the score margin or maintenance tie-break exactly.
- Every promotion reference validates against its cited immutable measurement-ready snapshot and the same Stage 3 version. The final snapshot and all entered environment evidence must share the verified qualification-lock lineage defined in [Environment-sequenced qualification readiness](ADR-0011-environment-sequenced-readiness.md#provisional-selection-artifact).
- Complete platform, input method editor, accessibility, timing, recovery, distribution, and security baselines contain no gating P0 KU.
- The losing candidate is removed from production dependencies, commands, artifacts, and contract variants.

## Consequences while proposed

- Stage 3A isn't production-ready.
- Stage 4 can plan qualification and shared-runtime work, but a provisional selection permits only adapter work in the next Tier 1 environment.
- Neither candidate is described as the production architecture.
- The integrated approach replaces the application runtime while retaining selected engine subsystems. Starling is an example of this. It provides feasibility evidence for runtime substitution.
