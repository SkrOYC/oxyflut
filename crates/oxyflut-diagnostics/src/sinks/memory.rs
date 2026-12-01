use crate::error::OxyError;
use crate::sinks::{SinkDropCounts, validate_record_bytes};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, TryLockError};

/// A bounded in-process diagnostic record buffer enabled by explicit user policy.
///
/// Records are retained oldest-first for in-process inspection. Momentary buffer-lock contention is
/// treated as sink unavailability rather than blocking the producer.
pub struct MemoryDiagnosticSink {
    capacity: usize,
    records: Mutex<VecDeque<Vec<u8>>>,
    queue_full: AtomicU64,
    sink_failures: AtomicU64,
}

impl MemoryDiagnosticSink {
    pub(crate) fn new(capacity: usize) -> Self {
        Self {
            capacity,
            records: Mutex::new(VecDeque::new()),
            queue_full: AtomicU64::new(0),
            sink_failures: AtomicU64::new(0),
        }
    }

    /// Returns the bounded record capacity.
    pub const fn capacity(&self) -> usize {
        self.capacity
    }

    /// Returns the current queued record count without waiting for the buffer lock.
    ///
    /// # Errors
    ///
    /// Returns [`OxyError::SubstrateFailure`] when the buffer is momentarily unavailable.
    pub fn len(&self) -> Result<usize, OxyError> {
        Ok(self.try_lock_records()?.len())
    }

    /// Returns whether the buffer currently contains no records without waiting for the buffer lock.
    ///
    /// # Errors
    ///
    /// Returns [`OxyError::SubstrateFailure`] when the buffer is momentarily unavailable.
    pub fn is_empty(&self) -> Result<bool, OxyError> {
        Ok(self.len()? == 0)
    }

    /// Removes and returns the oldest queued record without waiting for the buffer lock.
    ///
    /// # Errors
    ///
    /// Returns [`OxyError::SubstrateFailure`] when the buffer is momentarily unavailable.
    pub fn try_pop_record(&self) -> Result<Option<Vec<u8>>, OxyError> {
        Ok(self.try_lock_records()?.pop_front())
    }

    /// Copies all queued records in oldest-first order without waiting for the buffer lock.
    ///
    /// # Errors
    ///
    /// Returns [`OxyError::SubstrateFailure`] when the buffer is momentarily unavailable.
    pub fn snapshot_records(&self) -> Result<Vec<Vec<u8>>, OxyError> {
        Ok(self.try_lock_records()?.iter().cloned().collect())
    }

    /// Returns destination-side loss counters.
    pub fn drop_counts(&self) -> SinkDropCounts {
        SinkDropCounts {
            queue_full: self.queue_full.load(Ordering::Relaxed),
            sink_failures: self.sink_failures.load(Ordering::Relaxed),
        }
    }

    pub(crate) fn emit_for_contract(&self, record: &[u8]) -> Result<(), OxyError> {
        validate_record_bytes(record)?;
        let mut records = match self.try_lock_records() {
            Ok(records) => records,
            Err(error) => {
                increment(&self.sink_failures);
                return Err(error);
            }
        };
        if records.len() >= self.capacity {
            increment(&self.queue_full);
            return Err(OxyError::ResourceLimit);
        }
        records.push_back(record.to_vec());
        Ok(())
    }

    fn try_lock_records(&self) -> Result<MutexGuard<'_, VecDeque<Vec<u8>>>, OxyError> {
        match self.records.try_lock() {
            Ok(records) => Ok(records),
            Err(TryLockError::WouldBlock) => Err(OxyError::SubstrateFailure),
            Err(TryLockError::Poisoned(_)) => Err(OxyError::SubstrateFailure),
        }
    }
}

impl crate::sinks::LocalDiagnosticSink for MemoryDiagnosticSink {
    fn try_emit(&self, record: &[u8]) -> Result<(), OxyError> {
        self.emit_for_contract(record)
    }

    fn dropped_records(&self) -> u64 {
        self.drop_counts().total()
    }
}

impl crate::sinks::LocalDiagnosticSinkDropCounts for MemoryDiagnosticSink {
    fn drop_counts(&self) -> SinkDropCounts {
        MemoryDiagnosticSink::drop_counts(self)
    }
}

fn increment(counter: &AtomicU64) {
    let _ = counter.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
        Some(current.saturating_add(1))
    });
}
