---
id: ADR-0003
status: accepted
date: 2026-08-26
certainty: settled
evidence:
  kind: ruling
  ref: ".constitution/reports/2026-08-09-interview-prd.md#r-01-primary-actor-and-encapsulation-boundary"
  date: 2026-08-25
  note: "The safe public boundary is a product ruling. The owner adopted the application contract and pre-1.0 compatibility policy in 4bc8c6f."
---

# Public Rust compatibility

## Context

Application developers need a safe Library/SDK surface that hides candidate handles and logical-boundary implementation details.

## Decision

Use the contract in `qualification/contracts/oxyflut-public.rs` as the qualification public-surface baseline. Public types use strong identifiers, structured errors, explicit ownership, and no raw pointers. Before v1.0.0, breaking changes require a changelog entry and fixture migration. After v1.0.0, public compatibility follows semantic versioning.

## Alternatives considered

Exposing the C or C++ handles to applications would violate the approved application boundary. Keep candidate-specific interfaces below the public Rust contract.

## Consequences

- Candidate adapters cannot add candidate-specific public types.
- Qualification can refine the contract before Phase 3B, but every change must update traceability and contract tests.
- Phase 3B freezes the first production compatibility baseline.
