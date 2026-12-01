---
job: JOB-07
capabilities: [CAP-036, CAP-043, CAP-044, CAP-049, CAP-050, CAP-051, CAP-052]
boundaries: [BND-08, BND-09, BND-10, BND-11, BND-12, BND-13, BND-14]
view: state
certainty: open
decision: OD-01
---

# Qualify a rendering substrate

A release maintainer submits a candidate and frozen inputs. Release qualification admits only independently verifiable artifacts and comparable evidence for the full P0 suite and applicable constraints. OD-01 tracks the production choice until the required environments pass.

```mermaid
stateDiagram-v2
    [*] --> IntegratedWayland: freeze the evidence suite
    IntegratedWayland --> Provisional: all first-environment hard gates pass
    IntegratedWayland --> FocusedWayland: first-environment hard gate fails
    FocusedWayland --> Provisional: all first-environment hard gates pass
    FocusedWayland --> Reopen: no eligible candidate
    Provisional --> X11: run the same suite
    X11 --> MacOS: X11 passes
    MacOS --> Windows: macOS passes
    Windows --> Final: Windows passes and all rows are eligible
    X11 --> Reversed: provisional candidate becomes ineligible
    MacOS --> Reversed: provisional candidate becomes ineligible
    Windows --> Reversed: provisional candidate becomes ineligible
    Reversed --> Reopen: no eligible candidate
    Final --> [*]: record final selection and admit production release
```

The harness freezes complete P0 scenarios and applicable safety, security, privacy, performance, recovery, diagnostics, distribution, licensing, provenance, and upgrade meters. It starts with the integrated candidate on Wayland. The focused candidate enters only after an integrated hard-gate failure on that first environment and must run the same suite. A first-environment pass is provisional. X11, macOS, and Windows follow in that order. All four environment rows must pass before final selection and production promotion.

Before testing a candidate, the maintainer expands the architecture's [ingress register](../resilience.md#trust-boundaries-and-ingress) with its implemented parsers, callbacks, and trust crossings. Each entry identifies the source, owner, threat, payload and resource limits, privacy class, failure containment, and mitigation checks. Every claimed absence requires cited baseline evidence. The harness keeps externally observed timing, resource lifetimes, fault results, and raw measurements separate from candidate explanations.

The artifact producer builds unsigned content and metadata from frozen source and dependencies. An independent verifier checks reproducibility. Release qualification checks licenses, notices, and provenance before signing and packaging. It requires independent per-environment verification of installation and signed content. Every eligibility record binds the candidate, artifact, suite, and environment.

Zero eligible candidates reopen substrate research. One selects the eligible candidate at the applicable provisional or final gate. If two are eligible, the frozen assessors score the weighted criteria independently from cited evidence and record consensus for disagreements. A difference of at least five weighted points selects the higher score. A smaller gap selects the candidate with lower measured upgrade-maintenance cost. The [qualification policy](../../prd/qualification-policy.md) owns the weights and evidence requirements.

## Failure path

A missing, failed, incomparable, or unresolved gating item makes the candidate ineligible. A plan, score, candidate-only meter, missing mitigation, unjustified absence, or incomplete ingress inventory cannot establish a pass. A build, hash, reproducibility, attribution, license, provenance, signing, installation, or independent-verification failure rejects the artifact and its candidate. Later adverse environment evidence reverses the provisional selection and blocks production promotion. Inconsistent eligibility records or missing, equal, or inconclusive maintenance evidence keep the decision open.
