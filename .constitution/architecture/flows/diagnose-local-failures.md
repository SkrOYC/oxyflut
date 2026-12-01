---
job: JOB-05
capabilities: [CAP-045, CAP-046, CAP-047, CAP-048]
boundaries: [BND-02, BND-09, BND-10, BND-11, BND-12]
view: sequence
certainty: assumed
assumption: Bounded diagnostic admission and independent timing can identify the failing view or frame within the diagnostic overhead meter.
---

# Diagnose local failures

An application developer inspects a local record to determine which runtime, view, and frame experienced a lifecycle or presentation failure. Each production boundary can report events without waiting for a sink.

```mermaid
sequenceDiagram
    participant Views as View coordinator
    participant Port as Rendering-substrate boundary
    participant Diag as Local diagnostics
    participant Sink as User-controlled local sink
    Views->>Diag: Emit a view-scoped frame event
    Port->>Diag: Emit a mechanism result for the same frame
    Diag->>Diag: Check registry, classify fields, and validate context
    Diag->>Diag: Stamp monotonic time and apply sampling and capacity
    opt Admitted record and trusted local sink
        Diag->>Sink: Deliver bounded record
        Sink-->>Diag: Return bounded acknowledgement
    end
```

Stable event names and schema versions identify the fields a consumer can read. The registry assigns each field a privacy class before buffering. Component, platform, view, and substrate records carry bounded-lifetime runtime, view, and frame identifiers where applicable. Teardown expires the generation. The developer can correlate timing and outcome categories across producers while text, clipboard, input method, and semantics content remain private.

## Failure path

An unknown version, unstable name, or unclassified field drops the record and increments the contract-error counter. A missing, stale, or cross-runtime correlation context increments the correlation-error counter. Sampling rejection increments the sampled-out counter. A full buffer or sink failure increments the dropped-record counter. An undeclared, remote, unavailable, or slow destination receives no records. Producers continue processing within the existing buffer cap.
