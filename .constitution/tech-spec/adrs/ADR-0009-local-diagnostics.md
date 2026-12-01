---
id: ADR-0009
status: accepted
date: 2026-08-26
certainty: settled
evidence:
  kind: ruling
  ref: ".constitution/reports/2026-08-09-interview-prd.md#diagnostics-and-telemetry-requirements"
  date: 2026-08-25
  note: "The owner ruled on machine-local diagnostic sinks and the privacy boundary. The concrete registry and records were adopted in 4bc8c6f."
---

# Local diagnostics

## Context

P0 requires bounded, privacy-safe, machine-local diagnostics and explicitly excludes an exporter.

## Decision

Use `qualification/data-models/diagnostic-event.schema.json` for durable diagnostic files and the Rust contract for in-process records. Emission is one-way and nonblocking. Records contain monotonic timestamps, bounded-lifetime runtime, view, and frame identifiers, stable names, and dropped-record counters. The versioned diagnostic registry is the sole privacy-classification authority; event files cannot override its event or field classifications.

## Alternatives considered

An exporter would cross the product trust boundary. The product decision keeps the qualified design limited to bounded machine-local sinks.

## Consequences

- Private clipboard, editing, input method editor, accessibility, file-path, and platform-message content cannot enter records.
- Sink failure increments loss counters and cannot fail frame processing.
- Adding an exporter requires a Stage 1 Evolution pass and a new security and privacy decision.
