//! Bounded, privacy-classified machine-local diagnostics.
//!
//! This crate implements diagnostic record schema `3.0.0` and diagnostic event registry `2.0.0`
//! using only the Rust standard library. It provides registry validation, deterministic JSON encoding,
//! monotonic bounded-lifetime correlation, deterministic sampling, distinct loss counters, and bounded
//! user-controlled machine-local sinks. The scalar value model intentionally has no string, byte, or path
//! representation, so private text, clipboard, input-method, accessibility, path, and platform-message
//! bodies cannot be encoded in a diagnostic record.

mod correlation;
mod counters;
mod error;
mod ids;
mod record;
mod recorder;
mod registry;
mod sampling;
mod sinks;

pub use correlation::{CorrelationEngine, CorrelationStamp, DiagnosticContext};
pub use counters::{
    DIAGNOSTICS_DROPPED_REASON_QUEUE_FULL, DIAGNOSTICS_DROPPED_REASON_SAMPLED_OUT,
    DIAGNOSTICS_DROPPED_REASON_SINK_FAILURE, DiagnosticDropCounts,
};
pub use error::{ContractViolation, CorrelationRejection, DiagnosticEmitError, OxyError};
pub use ids::{FrameId, RuntimeId, ScopedDiagnosticId, ViewId};
pub use record::{DiagnosticRecord, DiagnosticRecordBuilder};
pub use recorder::{DiagnosticEmission, DiagnosticRecorder};
pub use registry::{
    DIAGNOSTIC_REGISTRY_VERSION, DIAGNOSTIC_SCHEMA_VERSION, DiagnosticEvent,
    DiagnosticEventDeclaration, DiagnosticFieldDeclaration, DiagnosticPrivacyClass,
    DiagnosticScope, DiagnosticValue, DiagnosticValueKind, FiniteDiagnosticNumber,
    MAX_DIAGNOSTIC_FIELDS,
};
pub use sampling::{SamplingPolicy, SamplingRate};
pub use sinks::{
    APPLICATION_LOCAL_DIAGNOSTIC_FILE_NAME, FileDiagnosticSink, LocalDiagnosticAdmission,
    LocalDiagnosticDestination, LocalDiagnosticSink, LocalDiagnosticSinkAdmission,
    LocalDiagnosticSinkDropCounts, MAX_DIAGNOSTIC_FILE_BYTES, MAX_DIAGNOSTIC_RECORD_BYTES,
    MachineLocalDiagnosticSink, MemoryDiagnosticSink, SinkDropCounts,
};
