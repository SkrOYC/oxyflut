---
id: ADR-0004
status: accepted
date: 2026-08-26
certainty: settled
evidence:
  kind: ruling
  ref: ".constitution/reports/2026-08-09-interview-prd.md#cross-language-safety-contract"
  date: 2026-08-25
  note: "The owner approved the language-neutral native boundary and retention policy. The concrete common Rust and integrated C surfaces were adopted in 4bc8c6f."
---

# Substrate adapter and engine C ABI

## Context

Both substrate candidates cross a Rust and C or C++ boundary, but forcing both through another shared C wrapper would distort the focused candidate. Candidate symmetry requires one Rust ownership, callback, error, view, frame, scene, paragraph, bidirectional input method editor, semantics, and recovery contract.

## Decision

Both adapters implement `qualification/contracts/oxyflut-substrate.rs`. The focused adapter calls generated bindings for the pinned standalone C SDK. The integrated adapter uses `qualification/contracts/oxyflut-substrate.h` as its engine bridge.

The C ABI uses fixed-width integers, opaque handles, explicit retain and release operations, versioned structures, callback user data, structured status values, one exported `OxySubstrateGetApi` negotiation symbol, `OXY_CALL` on every function pointer, and no language-runtime layout. The header is the authoritative raw ABI; the Rust `sys` layer is generated from it and layout-checked against the same C compiler used for the bridge.

Borrowed callback data remains valid only during the callback unless the contract explicitly transfers ownership. Scene submission takes an internal retained reference through presentation acknowledgement or terminal view teardown. Callback user data remains live until `begin_shutdown` disables production and `drain` completes. Semantics actions carry a request generation and receive exactly one typed acknowledgement. Panics and C++ exceptions cannot cross the ABI.

## Alternatives considered

A second common C wrapper around the standalone SDK would distort the qualification comparison. Keep the common adapter contract in Rust and use the integrated C ABI only for the engine bridge.

## Consequences

- The focused adapter translates the standalone SDK into the common Rust trait without an extra C hop.
- The integrated adapter implements the C ABI in the engine fork and wraps it with the common Rust trait.
- Any ABI change requires layout tests, generated-binding diffs, and an ABI version change.
- Phase 3B can remove the losing adapter but cannot weaken the accepted ownership contract without a superseding ADR.
