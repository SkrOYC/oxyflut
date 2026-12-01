# Product qualification policy

P0 capabilities block release on every Tier 1 environment unless the capability explicitly limits its scope. Every substrate candidate that enters qualification must pass the same complete frozen suite, including the capability baseline, applicable quality constraints, and hard gates. A plan, an unresolved gating item, or a failed score-3 anchor makes a candidate ineligible. The qualification sequence determines when to test each candidate and environment. [Capabilities](capabilities.yaml) · [Quality constraints](constraints.yaml) · [Hard rejection gates and scoring anchors](../reports/2026-08-09-interview-prd.md#hard-rejection-gates)

## Environment and candidate entry

Qualify the integrated candidate first on Wayland. Build and qualify the focused candidate only if the integrated candidate fails hard-gate eligibility there. An untriggered candidate keeps its build recipe and receives no score.

Qualify Wayland, X11, macOS, and Windows in that order. Apply readiness gates to each environment on pinned reference hardware the project controls. An environment without accountable reference hardware stays blocked. A later environment's missing hardware permits work to continue on an earlier environment that meets its gates.

Complete evidence from the first Tier 1 environment supports a provisional selection and work on the next environment. Selection becomes final only after all four Tier 1 environments pass. A provisional selection cannot satisfy the desktop release requirement (CAP-036, formerly CAP-PLT-001), authorize production planning, or discard the alternative candidate.

## Readiness and layout

Before measurement, freeze the reference application, environments, hardware, workloads, tools, sample-validity rules, and raw-result format. Candidate-independent application work can proceed while the rendering choice is open. Each environment requires its own candidate-implementation readiness before candidate-specific work and its own measurement readiness before collecting comparable evidence.

The numeric common-case node-visit cap for bounded layout (CAP-008, formerly CAP-LAY-001) gates candidate implementation. Establish the cap by passing the null-substrate suite on the Linux Wayland reference session. Bind all six passing corpus fixtures and the reference identities to an immutable prequalification lock. Every entered candidate and environment must then demonstrate bounded layout and pass the application-owned layout and paint-submission meter (NFC-01, formerly CON-PERF-001), including applicable paint-submission time. [Technical readiness gates and layout-cap prequalification](../tech-spec/adrs/ADR-0011-environment-sequenced-readiness.md#layout-cap-prequalification)

## Eligibility and scoring

Freeze the scoring anchors before either candidate implementation begins. If neither candidate is eligible, reopen substrate research and retain every P0 requirement. Select a sole eligible candidate subject to the provisional-to-final rule. When two candidates are eligible, compare their evidence using the following weights.

| Criterion                                       | Weight |
| ----------------------------------------------- | -----: |
| Demonstrated P0 platform coverage               |     30 |
| Two-transition upgrade-maintenance cost         |     20 |
| Performance, startup, memory, and artifact size |     15 |
| Boundary safety, security, and privacy          |     15 |
| Distribution, licensing, and provenance         |     10 |
| Testing, diagnostics, and operational clarity   |     10 |

Two assessors independently assign each criterion an integer score of 3, 4, or 5 from cited evidence. Anyone who authored a candidate's implementation or qualification evidence is ineligible to score that candidate independently. The assessors must record one consensus score for each disagreement. Multiply each consensus score by its weight, divide by 5, and sum the results for a score out of 100. [Score anchors](../reports/2026-08-09-interview-prd.md#scored-selection)

When the difference is at least 5 points, select the higher-scoring candidate. When it is less than 5 points, select the candidate with the lower measured upgrade-maintenance cost. Equal or inconclusive maintenance evidence keeps the choice open. These rules govern the candidate decision (CAP-049 through CAP-052, formerly CAP-SUB-001 through CAP-SUB-004).
