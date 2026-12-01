use crate::error::OxyError;
use crate::registry::DiagnosticEvent;
use std::collections::BTreeMap;
use std::num::NonZeroU32;

/// Defines deterministic admission as `numerator` records in every `denominator` record window.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SamplingRate {
    numerator: u32,
    denominator: NonZeroU32,
}

impl SamplingRate {
    /// Creates a bounded deterministic sampling rate.
    ///
    /// # Errors
    ///
    /// Returns [`OxyError::InvalidInput`] when `numerator` exceeds `denominator`.
    pub fn new(numerator: u32, denominator: NonZeroU32) -> Result<Self, OxyError> {
        if numerator > denominator.get() {
            return Err(OxyError::InvalidInput);
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    /// Returns a rate that admits every record.
    pub fn admit_all() -> Self {
        Self {
            numerator: 1,
            denominator: NonZeroU32::MIN,
        }
    }

    /// Returns a rate that samples out every record.
    pub fn admit_none() -> Self {
        Self {
            numerator: 0,
            denominator: NonZeroU32::MIN,
        }
    }

    /// Returns the number of admitted positions in each denominator-sized window.
    pub const fn numerator(self) -> u32 {
        self.numerator
    }

    /// Returns the nonzero deterministic window size.
    pub const fn denominator(self) -> NonZeroU32 {
        self.denominator
    }
}

/// Assigns deterministic sampling rates to registry events.
#[derive(Clone, Debug, Default)]
pub struct SamplingPolicy {
    rates: BTreeMap<DiagnosticEvent, SamplingRate>,
}

impl SamplingPolicy {
    /// Creates a policy that admits every event.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets an exact event rate, replacing any prior rate for that event.
    pub fn set_rate(&mut self, event: DiagnosticEvent, rate: SamplingRate) {
        self.rates.insert(event, rate);
    }

    /// Restores unconditional admission for one event.
    pub fn admit_all_for(&mut self, event: DiagnosticEvent) {
        self.rates.remove(&event);
    }

    /// Returns the configured rate or unconditional admission when no override exists.
    pub fn rate_for(&self, event: DiagnosticEvent) -> SamplingRate {
        self.rates
            .get(&event)
            .copied()
            .unwrap_or_else(SamplingRate::admit_all)
    }
}
