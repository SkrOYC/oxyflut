---
job: JOB-06
capabilities: [CAP-023, CAP-039, CAP-040, CAP-041, CAP-042]
boundaries:
  [
    BND-01,
    BND-02,
    BND-03,
    BND-04,
    BND-06,
    BND-07,
    BND-09,
    BND-10,
    BND-11,
    BND-13,
  ]
view: sequence
certainty: assumed
assumption: The harness can exercise actual public interfaces with a controlled clock, return pixels without a display connection, and measure supported faults independently.
---

# Verify an interface headlessly

A test author supplies a frozen clock, input script, expected structure, and reference rendering. The harness creates a headless view with a live owner, runs the application through its public interfaces, and preserves the observations needed to reproduce a difference.

```mermaid
sequenceDiagram
    actor Author as Test author
    participant Test as Test and verification harness
    participant Host as Platform integration
    participant Views as View coordinator
    participant Scene as Scene composition
    participant Port as Rendering-substrate boundary
    Author->>Test: Supply script, baselines, and expected snapshots
    Test->>Host: Inject ordered pointer, touch, keyboard, and gesture input
    Test->>Views: Advance the headless frame instant
    Views->>Scene: Request the deterministic scene
    Scene-->>Views: Return immutable content for this view
    Views->>Port: Render to a surfaceless target
    Port-->>Views: Return owned pixels
    Views-->>Test: Return pixels and view-scoped observations
    Test->>Test: Compare structure, pixels, and event trace
```

A controlled headless frame instant never counts as a presentation opportunity. The harness captures routed events and deterministic snapshots from the component runtime, layout, and semantics. For each supported recoverable lifecycle or graphics fault, it injects the fault into the appropriate host or substrate mechanism. It observes the event independently, verifies preserved state and resource ownership, and checks valid output against the recovery deadline. Platform-specific fault checks use the applicable reference environment.

The harness renders each frozen scene 20 times in the pinned reference environment. It checks encoded output byte for byte or applies the explicitly approved invariant. For another platform or rendering family, it uses that platform's baseline and frozen threshold or perceptual metric. It preserves raw images and measurements with the comparison.

## Failure path

- Creating or contacting a visible or hidden window, compositor, interactive display service, drawable, swapchain, or presentation call fails the surfaceless case. The harness releases the headless view.
- Divergent virtual time, event order, owner identity, or event count fails the script and preserves the trace. Missing, unstable, or mismatched layout or semantics snapshots fail with the exact structural difference.
- A supported fault that cannot be induced leaves a gating evidence gap. An unsupported event requires a cited absence in the capability baseline. Unapproved byte differences, invariant violations, exceeded thresholds, unfrozen environments, or missing raw output fail rendering comparison.
