---
decision: deferred
date: 2026-08-29
ruling: "PR #5, PRD qualification sequence (3b7c9c0, clarified in fcd38ad)"
revisit_when: A product revision changes the sequential fallback policy.
---

# Parallel candidate qualification

The integrated candidate enters the frozen suite first. Its failure of hard-gate eligibility in Wayland triggers sequential qualification of the focused candidate. Evaluating both candidates concurrently requires a product revision. [Product qualification policy](../qualification-policy.md)
