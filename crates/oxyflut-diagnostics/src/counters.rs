use std::sync::atomic::{AtomicU64, Ordering};

/// Registry reason `1` for a `diagnostics.dropped` event: the bounded queue was full.
pub const DIAGNOSTICS_DROPPED_REASON_QUEUE_FULL: i64 = 1;

/// Registry reason `2` for a `diagnostics.dropped` event: the sink was unavailable or failed.
pub const DIAGNOSTICS_DROPPED_REASON_SINK_FAILURE: i64 = 2;

/// Registry reason `3` for a `diagnostics.dropped` event: sampling excluded the record.
pub const DIAGNOSTICS_DROPPED_REASON_SAMPLED_OUT: i64 = 3;

/// Snapshots distinct loss counters for one diagnostic recorder.
///
/// When a producer chooses to report these counters through the registry event
/// `diagnostics.dropped`, queue-full loss uses reason `1`, sink failure uses reason `2`,
/// and sampled-out loss uses reason `3`. Contract and correlation failures remain distinct
/// validation counters rather than being reclassified as sink loss.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DiagnosticDropCounts {
    /// Records rejected for schema, registry, field, version, or identifier-format violations.
    pub contract_errors: u64,
    /// Records rejected for stale, missing, cross-runtime, or nonmonotonic correlation.
    pub correlation_errors: u64,
    /// Valid records excluded by the configured deterministic sampling policy.
    pub sampled_out: u64,
    /// Valid records rejected because the bounded sink queue was full.
    pub queue_full: u64,
    /// Valid records rejected because the sink was unavailable or destination I/O failed.
    pub sink_failures: u64,
}

impl DiagnosticDropCounts {
    /// Returns the total number of validated or rejected records that were not emitted.
    pub fn total_unemitted(self) -> u64 {
        self.contract_errors
            .saturating_add(self.correlation_errors)
            .saturating_add(self.sampled_out)
            .saturating_add(self.queue_full)
            .saturating_add(self.sink_failures)
    }
}

#[derive(Debug, Default)]
pub(crate) struct AtomicDiagnosticDropCounts {
    contract_errors: AtomicU64,
    correlation_errors: AtomicU64,
    sampled_out: AtomicU64,
    queue_full: AtomicU64,
    sink_failures: AtomicU64,
}

impl AtomicDiagnosticDropCounts {
    pub(crate) fn increment_contract_errors(&self) {
        increment(&self.contract_errors);
    }

    pub(crate) fn increment_correlation_errors(&self) {
        increment(&self.correlation_errors);
    }

    pub(crate) fn increment_sampled_out(&self) {
        increment(&self.sampled_out);
    }

    pub(crate) fn increment_queue_full(&self) {
        increment(&self.queue_full);
    }

    pub(crate) fn increment_sink_failures(&self) {
        increment(&self.sink_failures);
    }

    pub(crate) fn snapshot(&self) -> DiagnosticDropCounts {
        DiagnosticDropCounts {
            contract_errors: self.contract_errors.load(Ordering::Relaxed),
            correlation_errors: self.correlation_errors.load(Ordering::Relaxed),
            sampled_out: self.sampled_out.load(Ordering::Relaxed),
            queue_full: self.queue_full.load(Ordering::Relaxed),
            sink_failures: self.sink_failures.load(Ordering::Relaxed),
        }
    }
}

fn increment(counter: &AtomicU64) {
    let _ = counter.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
        Some(current.saturating_add(1))
    });
}
