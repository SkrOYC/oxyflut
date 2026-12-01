---
job: JOB-01
capabilities:
  [
    CAP-001,
    CAP-002,
    CAP-003,
    CAP-004,
    CAP-005,
    CAP-006,
    CAP-007,
    CAP-015,
    CAP-016,
    CAP-017,
    CAP-018,
    CAP-025,
    CAP-026,
    CAP-037,
    CAP-038,
  ]
boundaries:
  [
    BND-01,
    BND-02,
    BND-03,
    BND-04,
    BND-06,
    BND-07,
    BND-08,
    BND-09,
    BND-10,
    BND-11,
  ]
view: sequence
certainty: assumed
assumption: Owner-scoped state, input, resource, and service operations can complete or cancel consistently in one application runtime.
---

# Build a desktop interface

An application developer creates components, binds them to state, and updates them from input or operating-system services. The runtime owns each component and its subscriptions. A view or resource generation identifies the intended recipient of every asynchronous result.

```mermaid
sequenceDiagram
    actor App as Application developer
    participant Surface as Application surface
    participant Runtime as Component runtime
    participant Assets as Asset and resource manager
    participant Port as Rendering-substrate boundary
    participant Host as Platform integration
    participant Input as Interaction and focus
    App->>Surface: Declare keyed components, state, derived values, and effects
    Surface->>Runtime: Create owner-scoped records
    Surface->>Assets: Request an image for a component generation
    Assets->>Port: Realize validated pixels on the graphics domain
    Port-->>Assets: Return the owned resource generation
    Host->>Input: Deliver normalized contacts to the target view
    Input->>Runtime: Route the winning gesture along the eligible hit path
    Runtime->>Runtime: Commit the outer batch and reconcile affected components
    Surface->>Host: Request a dialog or platform message for the owner
    Host-->>Surface: Return its scoped result or failure
    Runtime->>Assets: Cancel or release resources as the component closes
    Assets->>Port: Release after outstanding use
    Port-->>Assets: Acknowledge release
```

A derived read reuses a valid cache entry or computes a value while capturing dependencies. Nested state batches merge into the outer batch. Its commit invalidates the affected owners once and runs their lifecycle-bound effects after publication. Keyed reconciliation creates new components, moves matching ones with their state, focus, scroll position, and reusable render state, and retires missing ones. Only dependent layout, paint, or semantics work becomes dirty.

The asset manager admits load and decode requests to bounded worker queues. A cache hit retains a live decoded entry. On a miss, the worker validates bytes, checks the decoded size limit, and publishes a complete result only for a live owner. The scene uses a generation-scoped texture handle. The manager tracks realization, upload, submitted use, and release acknowledgement.

Platform integration serializes window, display, cursor, and lifecycle callbacks. It dispatches view events to the view coordinator and routes normalized pointer or touch positions to interaction and focus. Hit testing prunes unrelated bounds and chooses the frontmost eligible path. Gesture arbitration grants the contact stream to one recognizer or a compatible team and cancels losing claims. Dialog and platform-message results return to their requesting owner through the same normalization boundary.

## Failure path

- An absent owner prevents creation or mutation. A failed computation or dependency cycle leaves the last valid cache intact. A failed batch discards all uncommitted changes. Reentrant or stale effects cannot modify the committed state.
- Ambiguous dependency ownership or duplicate or unstable keys reject reconciliation before state moves. Closing an owner cancels effects and worker jobs, removes subscriptions, and waits for resource release before retiring its identity. Repeated teardown is safe. A late result fails its generation check.
- Queue saturation, source failure, malformed data, a size or allocation limit, and cancellation have distinct outcomes. A failed decode publishes no partial pixels. The cache evicts only unretained entries. If insertion still exceeds its cap, the manager returns the owned result or an allocation error. A failed realization, submission, or release retains ownership for cleanup and identifies the failed stage.
- Invalid coordinates, transforms, view identity, or tree generation reject the input. Ambiguous gestures, closing owners, and out-of-order contacts cancel all claims. Platform integration rejects invalid callback order or capabilities, oversized responses, and ambiguous or closed service routes without delivering them to another view.
