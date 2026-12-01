---
job: JOB-02
capabilities: [CAP-008, CAP-009, CAP-010, CAP-011, CAP-012, CAP-013, CAP-014]
boundaries:
  [
    BND-01,
    BND-02,
    BND-03,
    BND-04,
    BND-07,
    BND-08,
    BND-09,
    BND-10,
    BND-11,
    BND-13,
  ]
view: sequence
certainty: assumed
assumption: Safe layout and recording operations can enforce measured visit, resource, and frame limits while preserving retained component identity.
---

# Create custom controls

An extension author supplies a layout policy and drawing operations through the application surface. The control participates in scrolling, layout, painting, and resource ownership in the same way as a built-in component.

```mermaid
sequenceDiagram
    actor Author as Extension author
    participant Surface as Application surface
    participant Layout as Layout and viewport
    participant Runtime as Component runtime
    participant Scene as Scene composition
    participant Views as View coordinator
    participant Port as Rendering-substrate boundary
    Author->>Surface: Register the policy and drawing operations
    Surface->>Layout: Validate the policy and pass parent constraints
    Layout->>Runtime: Materialize only the visible range
    Runtime-->>Layout: Return participating children
    Layout->>Scene: Supply placed geometry within the visit budget
    Surface->>Scene: Record vectors, pictures, and owned textures
    Scene->>Views: Supply retained scene and combined damage
    Views->>Port: Submit the scene for this view
```

Ordinary and custom layout policies measure participating children under parent constraints. The layout owner records the visit count for the verification harness. The custom policy receives safe child operations. A virtualized viewport derives its visible range from geometry and offset and recycles offscreen elements in a bounded pool.

Platform integration normalizes wheel, precision-pointer, and touch input. Interaction and focus delivers scroll intent to the view's scrolling policy. The environment baseline determines momentum and boundary behavior. An accepted offset invalidates that view once.

Scene composition validates paths, shapes, gradients, transforms, clips, filters, images, and reusable pictures. It validates the runtime and generation of each texture. It retains opacity, clipping, transforms, and effects that read existing scene content. It reuses matching subtrees, records changed layers, and combines their damage. The asset manager retains textures through submitted use.

## Failure path

- Invalid constraints or a visit-cap overrun reject the layout result and identify the gating failure. A custom policy that violates ownership or attempts reentry stops at the safe interface. If visibility cannot be bounded or the reusable pool is full, layout reports a resource error and leaves offscreen items unmaterialized.
- Stale input, a wrong-view target, or an invalid offset cancels momentum and preserves the last valid position.
- Invalid geometry or resource ownership rejects a drawing command before a partial picture can enter the scene. A stale, released, or cross-runtime texture fails before submission. Ambiguous layer identity, bounds, or effect order requires rebuilding the affected subtree or failing the scene.
