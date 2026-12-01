---
job: JOB-04
capabilities: [CAP-019, CAP-020, CAP-021, CAP-022, CAP-024]
boundaries: [BND-01, BND-02, BND-07, BND-08, BND-09, BND-10, BND-11, BND-13]
view: state
certainty: assumed
assumption: Each host and substrate allocation can expose independently observable timing, feedback, and resource recovery for each view.
---

# Run independent windows

An application user can animate one window, leave another idle, move either between displays, or resume after a display fault. The view coordinator gives each window its own metrics, input and focus targets, semantics identity, display epoch, pending work, lifecycle, and teardown state.

```mermaid
stateDiagram-v2
    [*] --> Idle: create a scoped view
    Idle --> Pending: first invalidation
    Pending --> Pending: coalesce further invalidations
    Pending --> Submitted: eligible opportunity on this display
    Submitted --> Idle: valid presentation feedback
    Submitted --> Pending: bounded retry
    Idle --> Recovering: surface or device event
    Pending --> Recovering: resize, resume, or topology change
    Submitted --> Recovering: presentation resources invalidated
    Recovering --> Pending: rebind affected resources
    Recovering --> Terminal: attempt, deadline, or memory limit
    Idle --> Closing: close view
    Pending --> Closing: close view
    Submitted --> Closing: close view
    Recovering --> Closing: close view
    Terminal --> Closing: release resources
    Closing --> [*]: callbacks quiesced and release acknowledged
```

Platform integration serializes opportunities, display changes, and presentation feedback from direct or candidate transport. The view coordinator combines invalidations until one eligible opportunity for that display. It supplies the opportunity's timestamp to the component runtime, accepts the resulting immutable scene, and commands the substrate to submit it. Acknowledgement clears the pending frame unless further work arrived. A move or refresh-rate change starts a display epoch for the affected view. An idle peer produces zero frames until its own invalidation.

During recovery the coordinator pauses ordinary submission, preserves runtime and component state, and recreates only invalidated resources. The recovery clock stops at acknowledged valid output. The harness uses independent observations to check pacing and recovery.

| Event | Start of measurement | Deadline |
| --- | --- | --- |
| Resize | Later of the final resize event and resource availability | Two destination-display refresh intervals |
| Surface loss | External surface-loss event | 250 ms |
| Resume or topology change | Operating-system event | 500 ms |
| Recoverable graphics-device loss | External device-loss event | 2 seconds |

## Failure path

- Missing, stale, or cross-runtime view identities reject callbacks, invalidations, and completions. Operations on a closing view cannot target another view. Invalid timing identity, monotonic order, ownership, or feedback records a missed or failed frame for that view. A failed submission retains at most one retry.
- Using another display's clock, exceeding the display-adoption bound, rendering an idle peer, or lacking independent evidence fails pacing qualification.
- Three failed recreation attempts, a missed deadline, or transient graphics memory above twice steady state produce a structured terminal error with evidence. Superseded resources require release acknowledgement within 500 ms after success or terminal failure. Failure to meet that bound also fails recovery. Teardown rejects new work, detaches callbacks, drains or rejects late completions, and releases graphics-affine resources before retiring the view.
