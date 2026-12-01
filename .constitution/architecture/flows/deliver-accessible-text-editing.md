---
job: JOB-03
capabilities:
  [
    CAP-027,
    CAP-028,
    CAP-029,
    CAP-030,
    CAP-031,
    CAP-032,
    CAP-033,
    CAP-034,
    CAP-035,
  ]
boundaries:
  [
    BND-01,
    BND-02,
    BND-03,
    BND-04,
    BND-05,
    BND-06,
    BND-07,
    BND-08,
    BND-09,
    BND-10,
  ]
view: sequence
certainty: assumed
assumption: Platform text and accessibility services can round-trip focus, geometry, text units, and node identity through a single acknowledged editing generation.
---

# Deliver accessible text editing

A keyboard or assistive-technology user focuses an editor, navigates or changes its text, and receives the resulting geometry, selection, and accessibility updates for the same view.

```mermaid
sequenceDiagram
    actor User as Keyboard or assistive-technology user
    participant Host as Platform integration
    participant Focus as Interaction and focus
    participant Edit as Text and editing
    participant Runtime as Component runtime
    participant Sem as Semantics
    User->>Host: Request focus and send a key or composition event
    Host->>Focus: Normalize scope and target
    Focus->>Runtime: Route the key to the live focused component
    Host->>Edit: Supply focused composition and surrounding-text request
    Edit-->>Host: Return converted ranges and candidate geometry
    Host->>Edit: Commit replacement or cancel composition
    Runtime->>Sem: Supply changes for the affected nodes
    Edit->>Sem: Supply text ranges from the same shaped lines
    Sem->>Host: Publish role-specific properties and actions
    Host->>Sem: Deliver a native action with view and node identity
    Sem->>Runtime: Invoke the live component
    Runtime-->>Sem: Acknowledge the action
    Sem-->>Host: Return the result for the original target
```

Pointer, programmatic, or accessibility requests select a target in the active focus scope. Forward, reverse, and directional traversal update the visible focus indicator. Runtime-registered fonts remain owned through use. Text and editing shapes styled bidirectional runs using the view's locale, direction, and fallback fonts. Carets, boundaries, affinity, selection rectangles, and accessibility ranges use the same shaping result as the scene. Locale changes update text, mirrored layout where required, and semantic language and direction together.

An edit validates ownership and text units before insertion, replacement, grapheme or word deletion, selection by keyboard or pointer, undo, or redo. The transaction updates bounded history, layout, and the view's invalidation. A focused input method editor can exchange preedit metadata, actions, surrounding text, replacement ranges, and candidate geometry. Commit or cancellation returns the session to idle after acknowledgement. Focus transfer or lifecycle reset cancels composition. Sensitive fields keep private content out of diagnostics.

A copy or cut supplies an owned selection to the private clipboard service. Paste validates the returned content before editing. A successful cut or paste commits the text, history, and selection together. Semantics applies per-view inserts, changes, and removals using component declarations and layout geometry. It maps applicable role properties, relationships, states, values, geometry, ranges, traversal order, and actions, and retains the last acknowledged tree.

## Failure path

- Hidden, disabled, stale, or out-of-scope focus targets receive the defined traversal fallback or a rejection. Malformed fonts, early release, and missing required fallback reject partial runs. Invalid locale or direction retains the last valid view context.
- Invalid text units, ambiguous affinity, stale geometry or selection, and unavailable history return errors while preserving prior text and selection. Invalid composition order, focus, index conversion, replacement ranges, or candidate geometry leaves the last acknowledged composition state intact.
- Clipboard permission, format, size, focus, or selection-generation failures leave text and clipboard ownership unchanged. Error reporting excludes raw content.
- Duplicate nodes, invalid relationships, stale geometry, or missing required mappings reject the affected semantics update. Invalid action payloads or stale runtime, view, or node identities receive the specified error. No other node receives the action.
