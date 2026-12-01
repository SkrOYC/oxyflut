---
id: ADR-0008
status: accepted
date: 2026-08-26
certainty: settled
evidence:
  kind: ruling
  ref: "4bc8c6f"
  date: 2026-08-26
  note: "The owner adopted explicitly versioned, locally validated JSON evidence and immutable source provenance."
---

# Durable evidence formats

## Context

Qualification creates durable diagnostic records, artifact manifests, ingress inventories, environment locks, and candidate decisions. These shapes need validation and migration without adding a database.

## Decision

Use JSON encoded as UTF-8 and validated against the Draft 2020-12 schemas in `qualification/data-models/`. Canonical hashing and provenance follow the stricter PRD distribution contract. Preserve original evidence and create a new derived artifact during migration.

## Alternatives considered

The qualification evidence needs local validation, reproducible hashing, and retained source bytes. A database or remote evidence service would add operational dependencies to a file-based qualification workflow.

## Consequences

- Network schema resolution is disabled.
- Schema identifiers and versions are explicit.
- Breaking schema changes require a major schema version and a migration note.
- No database or remote evidence service is introduced.
