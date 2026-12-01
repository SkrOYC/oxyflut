mod admission;
mod file;
mod memory;

pub use admission::{APPLICATION_LOCAL_DIAGNOSTIC_FILE_NAME, LocalDiagnosticAdmission};
pub use file::{FileDiagnosticSink, MAX_DIAGNOSTIC_FILE_BYTES};
pub use memory::MemoryDiagnosticSink;

use crate::error::OxyError;

/// The conservative byte bound for one schema version `3.0.0` record.
///
/// The fixed schema admits at most thirty-two registry-named scalar fields, so this bound keeps
/// every concrete queue finite in both record count and retained bytes without rejecting a valid record.
pub const MAX_DIAGNOSTIC_RECORD_BYTES: usize = 4096;

/// Selects one built-in machine-local destination admitted by explicit user policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocalDiagnosticDestination {
    /// A machine-local file selected by the user through the host.
    UserSelectedMachineLocalFile,
    /// An application-local file enabled by the user.
    UserEnabledApplicationLocalFile,
    /// An in-process bounded buffer enabled by the user.
    UserEnabledMemoryBuffer,
}

/// Admits only a closed machine-local diagnostic destination.
pub trait LocalDiagnosticSinkAdmission {
    /// Concrete admitted sink type.
    type Sink: LocalDiagnosticSink;

    /// Opens one user-controlled destination with a nonzero bounded queue.
    ///
    /// The host verifies that file destinations are machine-local before this call. Remote, undeclared,
    /// or unverifiable destinations fail before a sink is created.
    ///
    /// # Errors
    ///
    /// Returns an error when the destination is undeclared, invalid, unverifiable, or cannot be opened.
    fn open_local(
        &mut self,
        destination: LocalDiagnosticDestination,
        max_queued_records: std::num::NonZeroU32,
    ) -> Result<Self::Sink, OxyError>;
}

/// Receives privacy-classified local diagnostic records without blocking producers.
pub trait LocalDiagnosticSink {
    /// Attempts to copy one schema-valid record into the bounded queue without waiting for destination I/O.
    ///
    /// `Ok` acknowledges queue ownership only. A full, unavailable, or failed sink returns promptly and
    /// increments the drop counter without exposing the record elsewhere.
    ///
    /// # Errors
    ///
    /// Returns promptly with [`OxyError::ResourceLimit`] when full or another error when unavailable.
    fn try_emit(&self, record: &[u8]) -> Result<(), OxyError>;

    /// Returns the number of records dropped since creation.
    fn dropped_records(&self) -> u64;
}

/// Exposes categorized destination-side loss counters for crate-local sink implementations.
///
/// This crate-local extension of [`LocalDiagnosticSink`] is separate from the pinned downstream
/// sink contract: downstream sinks implement only `try_emit` and `dropped_records`, while the
/// categorized counters are required only of the built-in sinks that [`crate::DiagnosticRecorder`]
/// depends on for exactly-once loss accounting.
pub trait LocalDiagnosticSinkDropCounts: LocalDiagnosticSink {
    /// Returns distinct destination-side loss counters since creation.
    ///
    /// Implementations must count every record rejected by [`LocalDiagnosticSink::try_emit`]
    /// exactly once in the matching category, and must also count every accepted record later
    /// discarded before durable persistence exactly once. Recorders derive their queue-full and
    /// sink-failure loss counters from this snapshot, so an uncounted rejection or a
    /// double-counted drop corrupts recorder accounting.
    fn drop_counts(&self) -> SinkDropCounts;
}

/// Snapshots destination-side loss counters for one concrete sink.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SinkDropCounts {
    /// Records rejected because the bounded queue already held its configured capacity.
    pub queue_full: u64,
    /// Records rejected or discarded because the sink was unavailable or destination I/O failed.
    pub sink_failures: u64,
}

impl SinkDropCounts {
    /// Returns the total number of records dropped by the sink.
    pub fn total(self) -> u64 {
        self.queue_full.saturating_add(self.sink_failures)
    }
}

/// The concrete machine-local sink admitted by [`LocalDiagnosticAdmission`].
pub enum MachineLocalDiagnosticSink {
    /// A bounded asynchronous append to a machine-local newline-delimited JSON file.
    File(FileDiagnosticSink),
    /// A bounded in-process memory buffer.
    Memory(MemoryDiagnosticSink),
}

impl MachineLocalDiagnosticSink {
    /// Returns destination-side loss counters.
    pub fn drop_counts(&self) -> SinkDropCounts {
        match self {
            Self::File(sink) => sink.drop_counts(),
            Self::Memory(sink) => sink.drop_counts(),
        }
    }
}

impl LocalDiagnosticSink for MachineLocalDiagnosticSink {
    fn try_emit(&self, record: &[u8]) -> Result<(), OxyError> {
        match self {
            Self::File(sink) => sink.try_emit(record),
            Self::Memory(sink) => sink.try_emit(record),
        }
    }

    fn dropped_records(&self) -> u64 {
        self.drop_counts().total()
    }
}

impl LocalDiagnosticSinkDropCounts for MachineLocalDiagnosticSink {
    fn drop_counts(&self) -> SinkDropCounts {
        match self {
            Self::File(sink) => sink.drop_counts(),
            Self::Memory(sink) => sink.drop_counts(),
        }
    }
}

pub(crate) fn capacity_from_nonzero(
    max_queued_records: std::num::NonZeroU32,
) -> Result<usize, OxyError> {
    usize::try_from(max_queued_records.get()).map_err(|_| OxyError::ResourceLimit)
}

pub(crate) fn validate_record_bytes(record: &[u8]) -> Result<(), OxyError> {
    if record.is_empty() || record.len() > MAX_DIAGNOSTIC_RECORD_BYTES {
        return Err(OxyError::InvalidInput);
    }
    Ok(())
}
