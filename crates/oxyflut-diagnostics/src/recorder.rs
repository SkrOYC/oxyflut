use crate::correlation::{CorrelationEngine, CorrelationStamp, DiagnosticContext};
use crate::counters::{AtomicDiagnosticDropCounts, DiagnosticDropCounts};
use crate::error::{DiagnosticEmitError, OxyError};
use crate::record::DiagnosticRecordBuilder;
use crate::registry::{DiagnosticEvent, DiagnosticValue, MAX_DIAGNOSTIC_FIELDS};
use crate::sampling::SamplingPolicy;
use crate::sinks::{LocalDiagnosticSinkDropCounts, SinkDropCounts};
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

/// Describes the nonblocking result of one valid diagnostic emission attempt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticEmission {
    /// The bounded sink accepted ownership of the encoded record.
    Emitted,
    /// Deterministic sampling excluded the valid record before queue admission.
    SampledOut,
    /// The bounded sink queue was full.
    QueueFull,
    /// The sink was unavailable or destination I/O had failed.
    SinkFailed,
}

/// Coordinates registry validation, monotonic correlation, deterministic sampling, and bounded emission.
///
/// Validation failures are returned to the producer and counted. Sampling and destination loss are
/// represented as outcomes so a failed diagnostic path cannot fail frame processing.
pub struct DiagnosticRecorder<S: LocalDiagnosticSinkDropCounts> {
    sink: S,
    sink_drop_baseline: SinkDropCounts,
    correlation: CorrelationEngine,
    sampling_policy: SamplingPolicy,
    sampling_positions: Mutex<BTreeMap<DiagnosticEvent, u32>>,
    drop_counts: AtomicDiagnosticDropCounts,
}

impl<S: LocalDiagnosticSinkDropCounts> DiagnosticRecorder<S> {
    /// Creates a recorder that admits every valid event.
    pub fn new(sink: S) -> Self {
        Self::with_sampling_policy(sink, SamplingPolicy::new())
    }

    /// Creates a recorder with one deterministic sampling policy.
    pub fn with_sampling_policy(sink: S, sampling_policy: SamplingPolicy) -> Self {
        let sink_drop_baseline = sink.drop_counts();
        Self {
            sink,
            sink_drop_baseline,
            correlation: CorrelationEngine::new(),
            sampling_policy,
            sampling_positions: Mutex::new(BTreeMap::new()),
            drop_counts: AtomicDiagnosticDropCounts::default(),
        }
    }

    /// Returns the bounded sink used by this recorder.
    pub const fn sink(&self) -> &S {
        &self.sink
    }

    /// Returns the correlation engine that owns bounded-lifetime identifiers for this recorder.
    pub const fn correlation(&self) -> &CorrelationEngine {
        &self.correlation
    }

    /// Returns a snapshot of distinct diagnostic loss counters.
    ///
    /// Queue-full and sink-failure loss is derived from the sink's own exactly-once drop counters
    /// relative to the baseline captured when this recorder took ownership. This counts records
    /// accepted into the queue and later discarded by asynchronous destination failure exactly
    /// once, and avoids double-counting synchronous rejections the sink already counted.
    pub fn drop_counts(&self) -> DiagnosticDropCounts {
        let mut counts = self.drop_counts.snapshot();
        let sink_counts = self.sink.drop_counts();
        counts.queue_full = sink_counts
            .queue_full
            .saturating_sub(self.sink_drop_baseline.queue_full);
        counts.sink_failures = sink_counts
            .sink_failures
            .saturating_sub(self.sink_drop_baseline.sink_failures);
        counts
    }

    /// Stamps, validates, correlates, samples, encodes, and attempts to emit one event using the
    /// recorder's monotonic clock.
    ///
    /// The engine-stamped timestamp is generated and reserved atomically inside the correlation-state
    /// lock, so concurrent producers can never reject one another as nonmonotonic.
    ///
    /// # Errors
    ///
    /// Returns the same validation failures as [`Self::emit`].
    pub fn emit_now(
        &self,
        event: DiagnosticEvent,
        context: DiagnosticContext,
        fields: &[(&str, DiagnosticValue)],
    ) -> Result<DiagnosticEmission, DiagnosticEmitError> {
        let builder = self.validated_builder(event, fields)?;
        let stamp = match self
            .correlation
            .validate_context_now(context, event.declaration().scope())
        {
            Ok(stamp) => stamp,
            Err(rejection) => return Err(self.correlation_error(rejection)),
        };
        self.emit_validated(event, builder, stamp)
    }

    /// Validates, correlates, samples, encodes, and attempts to emit one event without blocking.
    ///
    /// Contract violations are rejected before correlation. Correlation violations are rejected before
    /// sampling. A full or failed sink produces a loss outcome rather than a producer fatal error.
    ///
    /// # Errors
    ///
    /// Returns [`DiagnosticEmitError::Contract`] or [`DiagnosticEmitError::Correlation`] for invalid input.
    pub fn emit(
        &self,
        event: DiagnosticEvent,
        context: DiagnosticContext,
        monotonic_ns: u64,
        fields: &[(&str, DiagnosticValue)],
    ) -> Result<DiagnosticEmission, DiagnosticEmitError> {
        let builder = self.validated_builder(event, fields)?;
        let stamp = match self.correlation.validate_context(
            context,
            event.declaration().scope(),
            monotonic_ns,
        ) {
            Ok(stamp) => stamp,
            Err(rejection) => return Err(self.correlation_error(rejection)),
        };
        self.emit_validated(event, builder, stamp)
    }

    fn validated_builder(
        &self,
        event: DiagnosticEvent,
        fields: &[(&str, DiagnosticValue)],
    ) -> Result<DiagnosticRecordBuilder, DiagnosticEmitError> {
        let mut builder = DiagnosticRecordBuilder::new(event);
        if fields.len() > MAX_DIAGNOSTIC_FIELDS {
            return Err(self.contract_error(crate::error::ContractViolation::TooManyFields));
        }
        for (name, value) in fields {
            if let Err(violation) = builder.insert_field(name, *value) {
                return Err(self.contract_error(violation));
            }
        }
        Ok(builder)
    }

    fn emit_validated(
        &self,
        event: DiagnosticEvent,
        builder: DiagnosticRecordBuilder,
        stamp: CorrelationStamp,
    ) -> Result<DiagnosticEmission, DiagnosticEmitError> {
        if !self.admits_for_sampling(event) {
            self.drop_counts.increment_sampled_out();
            return Ok(DiagnosticEmission::SampledOut);
        }
        let record = match builder.build(stamp) {
            Ok(record) => record,
            Err(violation) => return Err(self.contract_error(violation)),
        };
        match self.sink.try_emit(record.as_bytes()) {
            Ok(()) => Ok(DiagnosticEmission::Emitted),
            Err(error) => {
                // The sink counts every rejected record exactly once per the sink contract, so the
                // recorder does not increment its own counters here: merging recorder-local counts
                // with the sink snapshot in `drop_counts` would double-count synchronous rejections.
                if error == OxyError::ResourceLimit {
                    Ok(DiagnosticEmission::QueueFull)
                } else {
                    Ok(DiagnosticEmission::SinkFailed)
                }
            }
        }
    }

    fn correlation_error(
        &self,
        rejection: crate::error::CorrelationRejection,
    ) -> DiagnosticEmitError {
        self.drop_counts.increment_correlation_errors();
        DiagnosticEmitError::Correlation(rejection)
    }

    fn contract_error(&self, violation: crate::error::ContractViolation) -> DiagnosticEmitError {
        self.drop_counts.increment_contract_errors();
        DiagnosticEmitError::Contract(violation)
    }

    fn admits_for_sampling(&self, event: DiagnosticEvent) -> bool {
        let rate = self.sampling_policy.rate_for(event);
        if rate.numerator() == rate.denominator().get() {
            return true;
        }
        if rate.numerator() == 0 {
            return false;
        }
        let mut positions = lock_positions(&self.sampling_positions);
        let position = positions.entry(event).or_insert(0);
        let current = *position;
        let next = if current.saturating_add(1) == rate.denominator().get() {
            0
        } else {
            current.saturating_add(1)
        };
        *position = next;
        current < rate.numerator()
    }
}

fn lock_positions(
    positions: &Mutex<BTreeMap<DiagnosticEvent, u32>>,
) -> MutexGuard<'_, BTreeMap<DiagnosticEvent, u32>> {
    match positions.lock() {
        Ok(positions) => positions,
        Err(poisoned) => poisoned.into_inner(),
    }
}
