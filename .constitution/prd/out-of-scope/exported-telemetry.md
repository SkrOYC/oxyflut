---
decision: deferred
date: 2026-08-26
ruling: ".constitution/reports/2026-08-09-interview-prd.md#diagnostics-and-telemetry-requirements (Diagnostics and telemetry requirements)"
revisit_when: "A product revision and privacy review establish consent, retention, identity, transport, and operational requirements."
---

# Exported telemetry

P0 diagnostics write only to machine-local, user-controlled sinks within the application trust boundary. Exporting records to another machine or across another declared trust boundary requires consent, retention, identity, transport, and operational policies. Local diagnostic records can be defined independently of an exporter. [Product ruling](../../reports/2026-08-09-interview-prd.md#diagnostics-and-telemetry-requirements)
