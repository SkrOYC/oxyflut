# Logical boundaries

Oxyflut runs inside the application process. A separate qualification process drives scenarios and verifies evidence. The [boundary catalog](boundaries.yaml) identifies the owner, inputs, outputs, dependencies, trust status, and evidence for each boundary.

## Structure

The diagrams group exchanges by purpose. Each arrow names the protocol category recorded in the catalog. Request-response edges include the return path.

### Application and rendering

An application declares owned state and work through the public surface. Layout, text, and scene composition share results within the process. Only the substrate port receives graphics-affine commands.

```mermaid
flowchart LR
    App["Application or extension"]
    Surface["Application surface"]
    Runtime["Component runtime"]
    Views["View coordinator"]
    Layout["Layout and viewport"]
    Scene["Scene composition"]
    Text["Text and editing"]
    Assets["Asset and resource manager"]
    Sem["Semantics"]
    Source["Asset source"]
    Port["Rendering-substrate boundary"]
    App -->|in-process| Surface
    Surface -->|in-process| Runtime
    Surface -->|in-process| Views
    Surface -->|in-process| Layout
    Surface -->|in-process| Scene
    Surface -->|in-process| Text
    Surface -->|in-process| Assets
    Runtime -->|in-process| Layout
    Runtime -->|in-process| Sem
    Runtime -->|in-process| Text
    Runtime -->|in-process| Scene
    Runtime -->|event| Assets
    Runtime -->|event| Views
    Layout -->|in-process| Runtime
    Layout -->|in-process| Text
    Layout -->|in-process| Scene
    Layout -->|in-process| Sem
    Layout -->|event| Views
    Text -->|in-process| Scene
    Text -->|in-process| Sem
    Text -->|in-process| Assets
    Text -->|event| Views
    Assets -->|request-response| Source
    Assets -->|in-process| Scene
    Assets -->|in-process| Port
    Port -->|event| Assets
    Scene -->|event| Assets
    Scene -->|in-process| Views
    Views -->|in-process| Runtime
    Views -->|in-process| Port
    Port -->|event| Views
```

### Host callbacks and service routing

The focused allocation receives host events directly. The integrated allocation can transport host events and service responses through the selected substrate. Both routes enter Platform integration before they change canonical product state.

```mermaid
flowchart LR
    Surface["Application surface"]
    Platform["Platform integration"]
    OS["Operating environment"]
    Engine["Selected rendering substrate"]
    Port["Rendering-substrate boundary"]
    Views["View coordinator"]
    Input["Interaction and focus"]
    Layout["Layout and viewport"]
    Runtime["Component runtime"]
    Text["Text and editing"]
    Sem["Semantics"]
    Surface -->|in-process| Platform
    OS -->|event| Platform
    Platform -->|request-response| OS
    OS -->|event| Engine
    Port -->|in-process| Engine
    Engine -->|event| Port
    Port -->|event| Platform
    Platform -->|in-process| Port
    Platform -->|event| Views
    Platform -->|event| Input
    Input -->|in-process| Layout
    Input -->|event| Runtime
    Platform -->|event| Text
    Text -->|request-response| Platform
    Platform -->|event| Sem
    Sem -->|request-response| Platform
    Sem -->|in-process| Runtime
```

### Local diagnostics

Each producer emits a one-way event. The sink acknowledges delivery within the local diagnostics boundary. Sink latency and failures cannot control producers.

```mermaid
flowchart LR
    Surface["Application surface"]
    Diag["Local diagnostics"]
    Runtime["Component runtime"]
    Layout["Layout and viewport"]
    Input["Interaction and focus"]
    Text["Text and editing"]
    Sem["Semantics"]
    Scene["Scene composition"]
    Assets["Asset and resource manager"]
    Views["View coordinator"]
    Platform["Platform integration"]
    Port["Rendering-substrate boundary"]
    Sink["User-controlled local sink"]
    Surface -->|event| Diag
    Runtime -->|event| Diag
    Layout -->|event| Diag
    Input -->|event| Diag
    Text -->|event| Diag
    Sem -->|event| Diag
    Scene -->|event| Diag
    Assets -->|event| Diag
    Views -->|event| Diag
    Platform -->|event| Diag
    Port -->|event| Diag
    Diag -->|request-response| Sink
```

### Qualification and release

The harness drives product behavior and observes the operating environment independently. Release qualification receives evidence and verifies the identity and scope of each handoff.

```mermaid
flowchart LR
    Harness["Test and verification harness"]
    Surface["Application surface"]
    Views["View coordinator"]
    Platform["Platform integration"]
    Layout["Layout and viewport"]
    Sem["Semantics"]
    OS["Operating environment"]
    Port["Rendering-substrate boundary"]
    Release["Release qualification"]
    Producer["Artifact producer"]
    Verifier["Independent verifier"]
    Harness -->|in-process| Surface
    Harness -->|in-process| Views
    Harness -->|event| Platform
    Harness -->|in-process| Layout
    Harness -->|in-process| Sem
    Harness -->|request-response| OS
    Harness -->|in-process| Port
    Harness -->|file-handoff| Release
    Release -->|request-response| Producer
    Producer -->|file-handoff| Release
    Release -->|request-response| Verifier
    Verifier -->|file-handoff| Release
```

## Candidate responsibility allocation

The logical boundaries don't change between substrate candidates. Qualification starts with the integrated allocation on Wayland. The focused allocation enters only if the integrated candidate fails a hard gate there. The matrix identifies the owner of each policy and the mechanism each candidate supplies.

| Concern | Canonical owner | Focused drawing-and-text allocation | Integrated allocation |
| :-- | :-- | :-- | :-- |
| Operating-environment callback serialization | Platform integration | Receives callbacks directly. | Receives candidate callbacks and normalizes them before product logic. |
| Presentation-opportunity policy | View coordinator | Consumes timing from Platform integration and commands the candidate. | Consumes normalized candidate timing and commands the candidate's frame mechanism. |
| Scene and resource submission | Scene composition and Asset and resource manager | Calls focused candidate mechanisms. | Calls integrated candidate mechanisms through the same ownership contract. |
| Presentation feedback | View coordinator | Receives normalized operating-environment feedback. | Receives normalized candidate-transported feedback. |
| Recovery decision and attempt cap | View coordinator | Commands focused surface or device mechanisms. | Commands integrated recovery mechanisms. |
| Resource recreation and release | Rendering-substrate boundary | Executes focused resource mechanisms. | Executes integrated resource mechanisms. |
| System service routing | Platform integration | Calls the operating environment directly. | Uses direct or candidate transport, then normalizes one result. |
| Teardown order | View coordinator | Stops views, drains callbacks, and releases candidate resources. | Stops views, disables candidate callbacks, drains work, and releases integrated resources. |
| Secondary application runtime | Release qualification | Must be absent from production. | Must be absent from production even when transport mechanisms are retained. |

Callback normalization precedes every product state change. A candidate callback cannot mutate a component, view, editor, or semantics tree directly. Using different candidate families across Tier 1 environments requires a product and architecture revision. The final allocation depends on OD-01.

## Logical execution domains

The host event-loop domain serializes operating-environment and candidate callbacks in Platform integration. If a callback arrives during a product-state mutation, Platform integration queues the normalized event instead of reentering the owner.

The application domain owns component, layout, interaction, text, semantics, scene, and View coordinator policy. The asynchronous worker domain performs cancelable asset loading and decoding with owner identities. The graphics-affine domain performs substrate resource, submission, presentation, recovery, and release mechanisms. Only owned commands and immutable data cross into worker or graphics-affine domains.

Teardown marks the application runtime or view as closing, rejects new work, disables or detaches external callbacks, cancels worker jobs, drains or rejects late completions, releases graphics-affine resources, and then removes canonical state. Allocation failure evicts eligible cache entries, coalesces optional work, and returns a structured error before violating a memory cap.
