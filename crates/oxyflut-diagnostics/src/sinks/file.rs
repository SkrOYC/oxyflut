use crate::error::OxyError;
use crate::sinks::{LocalDiagnosticSink, SinkDropCounts, validate_record_bytes};
use std::collections::VecDeque;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, TryLockError};
use std::thread::{Builder, JoinHandle};

/// The maximum size of the active newline-delimited diagnostic file before rotation.
///
/// One rotated backup is retained, so file destination storage remains bounded to twice this size
/// plus filesystem metadata.
pub const MAX_DIAGNOSTIC_FILE_BYTES: u64 = 1024 * 1024;

struct FileSinkState {
    queued: VecDeque<Vec<u8>>,
    closing: bool,
    failed: bool,
}

struct FileSinkShared {
    capacity: usize,
    state: Mutex<FileSinkState>,
    available: Condvar,
    queue_full: AtomicU64,
    sink_failures: AtomicU64,
}

/// A bounded asynchronous machine-local newline-delimited JSON file sink.
///
/// Producers only copy bytes into the bounded queue. A worker performs file writes and rotation after
/// releasing the queue lock. Momentary queue-lock contention is treated as sink unavailability rather
/// than blocking the producer.
pub struct FileDiagnosticSink {
    shared: Arc<FileSinkShared>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl FileDiagnosticSink {
    pub(crate) fn open(path: PathBuf, capacity: usize) -> Result<Self, OxyError> {
        let file = open_append(&path).map_err(|_| OxyError::SubstrateFailure)?;
        let shared = Arc::new(FileSinkShared {
            capacity,
            state: Mutex::new(FileSinkState {
                queued: VecDeque::new(),
                closing: false,
                failed: false,
            }),
            available: Condvar::new(),
            queue_full: AtomicU64::new(0),
            sink_failures: AtomicU64::new(0),
        });
        let worker_shared = Arc::clone(&shared);
        let worker_path = path.clone();
        let worker = Builder::new()
            .name("oxyflut-diagnostics-file-sink".to_owned())
            .spawn(move || run_file_worker(worker_shared, worker_path, file))
            .map_err(|_| OxyError::SubstrateFailure)?;
        Ok(Self {
            shared,
            worker: Mutex::new(Some(worker)),
        })
    }

    /// Returns the bounded queued-record capacity.
    pub fn capacity(&self) -> usize {
        self.shared.capacity
    }

    /// Returns destination-side loss counters.
    pub fn drop_counts(&self) -> SinkDropCounts {
        SinkDropCounts {
            queue_full: self.shared.queue_full.load(Ordering::Relaxed),
            sink_failures: self.shared.sink_failures.load(Ordering::Relaxed),
        }
    }

    /// Returns whether destination I/O has permanently failed for this sink.
    ///
    /// A momentarily locked queue reports `false` to inspection rather than waiting.
    pub fn is_failed(&self) -> bool {
        match try_lock_state(&self.shared) {
            Ok(state) => state.failed,
            Err(_) => false,
        }
    }

    fn emit_for_contract(&self, record: &[u8]) -> Result<(), OxyError> {
        validate_record_bytes(record)?;
        let mut state = match try_lock_state(&self.shared) {
            Ok(state) => state,
            Err(error) => {
                increment(&self.shared.sink_failures);
                return Err(error);
            }
        };
        if state.failed || state.closing {
            increment(&self.shared.sink_failures);
            return Err(OxyError::SubstrateFailure);
        }
        if state.queued.len() >= self.shared.capacity {
            increment(&self.shared.queue_full);
            return Err(OxyError::ResourceLimit);
        }
        state.queued.push_back(record.to_vec());
        drop(state);
        self.shared.available.notify_one();
        Ok(())
    }
}

impl LocalDiagnosticSink for FileDiagnosticSink {
    fn try_emit(&self, record: &[u8]) -> Result<(), OxyError> {
        self.emit_for_contract(record)
    }

    fn dropped_records(&self) -> u64 {
        self.drop_counts().total()
    }
}

impl crate::sinks::LocalDiagnosticSinkDropCounts for FileDiagnosticSink {
    fn drop_counts(&self) -> SinkDropCounts {
        FileDiagnosticSink::drop_counts(self)
    }
}

impl Drop for FileDiagnosticSink {
    fn drop(&mut self) {
        {
            let mut state = lock_state(&self.shared);
            state.closing = true;
        }
        self.shared.available.notify_one();
        let worker = match self.worker.lock() {
            Ok(mut worker) => worker.take(),
            Err(poisoned) => poisoned.into_inner().take(),
        };
        if let Some(worker) = worker {
            let _ = worker.join();
        }
    }
}

fn try_lock_state(shared: &FileSinkShared) -> Result<MutexGuard<'_, FileSinkState>, OxyError> {
    match shared.state.try_lock() {
        Ok(state) => Ok(state),
        Err(TryLockError::WouldBlock) => Err(OxyError::SubstrateFailure),
        Err(TryLockError::Poisoned(poisoned)) => Ok(poisoned.into_inner()),
    }
}

fn lock_state(shared: &FileSinkShared) -> MutexGuard<'_, FileSinkState> {
    match shared.state.lock() {
        Ok(state) => state,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn wait_for_work<'a>(
    shared: &'a FileSinkShared,
    state: MutexGuard<'a, FileSinkState>,
) -> MutexGuard<'a, FileSinkState> {
    match shared.available.wait(state) {
        Ok(state) => state,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn run_file_worker(shared: Arc<FileSinkShared>, path: PathBuf, file: File) {
    let mut file = Some(file);
    let mut written_bytes = match file.as_ref().and_then(|open| open.metadata().ok()) {
        Some(metadata) => metadata.len(),
        None => {
            mark_failed(&shared, 0);
            return;
        }
    };
    loop {
        let batch = {
            let mut state = lock_state(&shared);
            while state.queued.is_empty() && !state.closing && !state.failed {
                state = wait_for_work(&shared, state);
            }
            if state.queued.is_empty() && (state.closing || state.failed) {
                return;
            }
            std::mem::take(&mut state.queued)
        };
        let batch_len = batch.len();
        let mut written_records = 0_usize;
        let mut write_failed = false;
        for record in &batch {
            let record_bytes = usize_to_u64(record.len()).saturating_add(1);
            if written_bytes.saturating_add(record_bytes) > MAX_DIAGNOSTIC_FILE_BYTES {
                drop(file.take());
                match rotate_file(&path) {
                    Ok(rotated) => {
                        file = Some(rotated);
                        written_bytes = 0;
                    }
                    Err(_) => {
                        write_failed = true;
                        break;
                    }
                }
            }
            let write_result = match file.as_mut() {
                Some(open) => open.write_all(record).and_then(|()| open.write_all(b"\n")),
                None => Err(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "diagnostic file is closed",
                )),
            };
            if write_result.is_err() {
                write_failed = true;
                break;
            }
            written_bytes = written_bytes.saturating_add(record_bytes);
            written_records = written_records.saturating_add(1);
        }
        if write_failed {
            let dropped_batch_records = batch_len.saturating_sub(written_records);
            mark_failed(&shared, usize_to_u64(dropped_batch_records));
            return;
        }
    }
}

fn mark_failed(shared: &FileSinkShared, dropped_batch_records: u64) {
    let mut state = lock_state(shared);
    state.failed = true;
    let queued_records = usize_to_u64(state.queued.len());
    state.queued.clear();
    // The failure counter is updated while the state mutex is still held, so mutex
    // release/acquire ordering guarantees that any producer acquiring the mutex and observing
    // `failed == true` also observes the drops accounted for this failure transition. The update
    // remains exactly-once per failure and covers both the unwritten remainder of the failed
    // batch and every discarded queued record. The atomic update does not block, so producer
    // behavior is unchanged.
    add_saturating(
        &shared.sink_failures,
        dropped_batch_records.saturating_add(queued_records),
    );
}

fn rotate_file(path: &Path) -> std::io::Result<File> {
    let file_name = path.file_name().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "diagnostic file has no file name",
        )
    })?;
    let mut backup_name = file_name.to_os_string();
    backup_name.push(".1");
    let backup_path = path.with_file_name(backup_name);
    match fs::remove_file(&backup_path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    fs::rename(path, &backup_path)?;
    open_append(path)
}

fn open_append(path: &Path) -> std::io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

fn increment(counter: &AtomicU64) {
    add_saturating(counter, 1);
}

fn add_saturating(counter: &AtomicU64, amount: u64) {
    let _ = counter.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
        Some(current.saturating_add(amount))
    });
}

fn usize_to_u64(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_shared(capacity: usize) -> Arc<FileSinkShared> {
        Arc::new(FileSinkShared {
            capacity,
            state: Mutex::new(FileSinkState {
                queued: VecDeque::new(),
                closing: false,
                failed: false,
            }),
            available: Condvar::new(),
            queue_full: AtomicU64::new(0),
            sink_failures: AtomicU64::new(0),
        })
    }

    #[test]
    fn mark_failed_counts_failed_batch_remainder_and_discarded_queue_exactly_once() {
        let shared = empty_shared(8);
        {
            let mut state = lock_state(&shared);
            state.queued.push_back(vec![1]);
            state.queued.push_back(vec![2]);
            state.queued.push_back(vec![3]);
        }
        mark_failed(&shared, 2);
        assert_eq!(shared.sink_failures.load(Ordering::Relaxed), 5);
        let state = lock_state(&shared);
        assert!(state.failed);
        assert!(state.queued.is_empty());
    }

    #[test]
    fn failure_transition_never_exposes_zero_sink_failure_drops() {
        // Invariant: a producer acquiring the state mutex and observing `failed == true` must
        // never observe zero sink-failure drops for the failure transition. The counter update
        // is performed before the mutex release that publishes the failure flag, so release/acquire
        // ordering makes the assertion hold by construction on every iteration rather than by
        // timing. The loop still drives many real concurrent transitions because no deterministic
        // witness exists for the adversarial preemption the original ordering permitted: the old
        // race window was a preempted worker thread between mutex release and counter increment,
        // which cannot be forced without instrumenting the production code.
        for _ in 0..1_000 {
            let shared = empty_shared(8);
            let worker_shared = Arc::clone(&shared);
            let worker = std::thread::spawn(move || {
                mark_failed(&worker_shared, 1);
            });
            loop {
                match try_lock_state(&shared) {
                    Ok(state) => {
                        if state.failed {
                            assert!(
                                shared.sink_failures.load(Ordering::Relaxed) > 0,
                                "observed failure flag with zero sink-failure drops"
                            );
                            break;
                        }
                    }
                    Err(_) => std::thread::yield_now(),
                }
            }
            assert!(worker.join().is_ok(), "mark_failed worker panicked");
        }
    }
}
