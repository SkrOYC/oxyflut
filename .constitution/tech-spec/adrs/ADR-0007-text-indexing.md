---
id: ADR-0007
status: accepted
date: 2026-08-26
certainty: settled
evidence:
  kind: ruling
  ref: "4bc8c6f"
  date: 2026-08-26
  note: "The owner adopted the explicit text index and layout-generation contract."
---

# Text indexing and geometry

## Context

Editing, input method editor transactions, platform services, rendering, and accessibility use different text index units. Silent conversion errors corrupt selections and candidate geometry.

## Decision

The Rust editing model stores Unicode scalar text and exposes strong index types for UTF-8 bytes, UTF-16 code units, grapheme boundaries, and logical text positions. Conversion functions validate boundaries and return structured errors. Rendering geometry and semantics ranges reference one immutable text-layout generation.

## Consequences

- Bare integer indices cannot cross public, platform, or substrate boundaries.
- Candidate adapters must prove round-trip conversions with the shared multilingual corpus.
- Phase 3B freezes the production index contract after every substrate candidate that enters qualification completes the geometry probe.
