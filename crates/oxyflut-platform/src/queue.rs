use std::collections::{HashMap, VecDeque};
use std::marker::PhantomData;
use std::num::NonZeroUsize;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::normalize::normalize_family;
use crate::{
    InputEvent, NormalizedCallback, NormalizedEvent, OwnerGeneration, OwnerIdentity, OxyError,
    PresentationFeedback, RawCallback, RuntimeId, ViewId,
};

/// Receives raw host or candidate callbacks without exposing owner policy.
///
/// Candidate adapters can hold and clone the concrete [`CallbackIntake`], or
/// receive it through this trait. The trait surface intentionally contains
/// only raw submission: it has no owner-registration method, no teardown
/// method, no drain method, and no access to application state. Those policy
/// operations live exclusively on [`CallbackDrain`].
///
/// Submission validates and copies bounded payloads into the intake queue. It
/// never invokes the drain callback or other application code inline. When the
/// submission is accepted, the host wakeup hook is invoked at most once while
/// a wakeup is pending and always after the queue lock has been released.
///
/// Validation rejects:
///
/// - unknown owners, generation mismatches, and owners that have begun
///   teardown with [`OxyError::StaleOwner`];
/// - nonfinite coordinates, scroll deltas, sizes, or device-pixel ratios;
/// - negative sizes and non-positive device-pixel ratios;
/// - decreasing host monotonic timestamps within the same clock series of one
///   owner generation;
/// - non-increasing input-method generations within the transaction or query
///   stream of one owner generation;
/// - text ranges whose endpoints use different units or whose end precedes
///   the start;
/// - input-method text longer than [`crate::MAX_IME_TEXT_BYTES`] bytes or
///   segment lists longer than [`crate::MAX_IME_SEGMENTS`];
/// - nonfinite rectangle origins, negative rectangle extents, or nonfinite
///   rectangle extents.
///
/// The independent clock-series watermarks are window, display, input,
/// lifecycle, presentation opportunity, and presentation state. Pointer,
/// keyboard, scroll, focus, and input-method callbacks share the input series.
/// Opportunities form the presentation-opportunity series. Submission-state,
/// presented, and resource-invalidation feedback form the presentation-state
/// series: the first two can carry retrospective scanout times, and resource
/// invalidation belongs to the same pipeline-state domain. Those presentation
/// series are independent because pipelined compositors legitimately
/// interleave a later opportunity target with an earlier scanout. Equal host
/// timestamps are valid nondecreasing input. Only an accepted callback
/// advances a watermark; rejection leaves every watermark unchanged.
/// Transaction and query generations must strictly increase. All validation
/// failures are [`OxyError::InvalidInput`] except owner failure and queue
/// saturation.
/// Saturation returns [`OxyError::ResourceLimit`] and never grows the queue or
/// runs work inline.
pub trait CandidateCallbackIntake: Send + Sync {
    /// Submits one unvalidated callback for normalization and serialized intake.
    fn submit_raw(&self, callback: RawCallback) -> Result<(), OxyError>;
}

/// Cloneable multi-producer intake handle bound to one owner generation.
///
/// The handle is `Send + Sync`. Cloning it creates another producer for the
/// same runtime, view, and owner generation; it does not transfer owner
/// registration, teardown, drain, or application-state authority.
pub struct CallbackIntake {
    shared: Arc<Shared>,
    owner: OwnerIdentity,
}

impl Clone for CallbackIntake {
    fn clone(&self) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
            owner: self.owner,
        }
    }
}

impl std::fmt::Debug for CallbackIntake {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CallbackIntake")
            .field("owner", &self.owner)
            .finish_non_exhaustive()
    }
}

impl CallbackIntake {
    /// Returns the exact owner generation carried by this producer.
    pub fn owner(&self) -> OwnerIdentity {
        self.owner
    }

    /// Submits one unvalidated callback through the normalization pipeline.
    ///
    /// The validation rules are the contract documented on
    /// [`CandidateCallbackIntake::submit_raw`]. This method is nonblocking. It
    /// returns after bounded payload validation and queue insertion, with at
    /// most one coalesced host wakeup requested outside the queue lock.
    pub fn submit(&self, callback: RawCallback) -> Result<(), OxyError> {
        let monotonic_ns = callback.monotonic_ns;
        let key = OwnerKey::from(self.owner);
        self.validate_live_owner(key)?;
        let event = normalize_family(callback.family, monotonic_ns)?;
        let mut wake_host = false;

        {
            let mut state = lock_state(&self.shared.state);
            {
                let Some(record) = state.owners.get(&key) else {
                    return Err(OxyError::StaleOwner);
                };
                if record.generation != self.owner.generation || record.closing {
                    return Err(OxyError::StaleOwner);
                }
                validate_ordering(record, monotonic_ns, &event)?;
            }

            if state.queue.len() >= self.shared.capacity {
                return Err(OxyError::ResourceLimit);
            }
            let sequence = state.next_sequence;
            let Some(next_sequence) = sequence.checked_add(1) else {
                return Err(OxyError::ResourceLimit);
            };

            let Some(record) = state.owners.get_mut(&key) else {
                return Err(OxyError::StaleOwner);
            };
            accept_ordering(record, monotonic_ns, &event);
            state.next_sequence = next_sequence;
            state.queue.push_back(NormalizedCallback {
                owner: self.owner,
                sequence,
                monotonic_ns,
                event,
            });
            if !state.wakeup_pending {
                state.wakeup_pending = true;
                wake_host = true;
            }
        }

        if wake_host {
            (self.shared.wakeup_hook)();
        }
        Ok(())
    }

    fn validate_live_owner(&self, key: OwnerKey) -> Result<(), OxyError> {
        let state = lock_state(&self.shared.state);
        let Some(record) = state.owners.get(&key) else {
            return Err(OxyError::StaleOwner);
        };
        if record.generation != self.owner.generation || record.closing {
            return Err(OxyError::StaleOwner);
        }
        Ok(())
    }
}

impl CandidateCallbackIntake for CallbackIntake {
    fn submit_raw(&self, callback: RawCallback) -> Result<(), OxyError> {
        self.submit(callback)
    }
}

/// Application-executor owner of one bounded callback-intake queue.
///
/// This value is deliberately neither `Send` nor `Sync` and cannot be cloned.
/// Owner registration, owner teardown, and normalized-event draining are
/// application-executor policy operations. [`CallbackDrain::drain`] takes
/// `&mut self`, so the borrow checker prevents a nested drain of the same
/// queue while an application mutation is active.
pub struct CallbackDrain {
    shared: Arc<Shared>,
    next_owner_generation: u64,
    not_send_sync: PhantomData<*const ()>,
}

impl std::fmt::Debug for CallbackDrain {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CallbackDrain")
            .finish_non_exhaustive()
    }
}

impl CallbackDrain {
    /// Creates an empty bounded callback-intake queue.
    ///
    /// `capacity` is fixed for the lifetime of the queue. `wakeup_hook` is
    /// host-installed, must be nonblocking, and is invoked outside the queue
    /// lock only when no wakeup is already pending.
    pub fn new(capacity: NonZeroUsize, wakeup_hook: impl Fn() + Send + Sync + 'static) -> Self {
        let wakeup_hook: Arc<dyn Fn() + Send + Sync + 'static> = Arc::new(wakeup_hook);
        Self {
            shared: Arc::new(Shared {
                state: Mutex::new(SharedState {
                    queue: VecDeque::with_capacity(capacity.get()),
                    owners: HashMap::new(),
                    wakeup_pending: false,
                    next_sequence: 0,
                }),
                capacity: capacity.get(),
                wakeup_hook,
            }),
            next_owner_generation: 1,
            not_send_sync: PhantomData,
        }
    }

    /// Registers one runtime-view owner and returns its bound producer.
    ///
    /// Registering a runtime-view pair that is already active returns
    /// [`OxyError::InvalidInput`]. After teardown begins, the pair may be
    /// registered again; replacement creates a fresh generation and makes every
    /// earlier producer stale. Registration itself is application-executor
    /// policy and is unavailable through [`CandidateCallbackIntake`].
    pub fn register_owner(
        &mut self,
        runtime: RuntimeId,
        view: ViewId,
    ) -> Result<CallbackIntake, OxyError> {
        let key = OwnerKey { runtime, view };
        let mut state = lock_state(&self.shared.state);
        if let Some(record) = state.owners.get(&key)
            && !record.closing
        {
            return Err(OxyError::InvalidInput);
        }

        let generation = OwnerGeneration::new(self.next_owner_generation);
        let Some(next_generation) = self.next_owner_generation.checked_add(1) else {
            return Err(OxyError::ResourceLimit);
        };
        self.next_owner_generation = next_generation;
        state.owners.insert(key, OwnerRecord::new(generation));
        let owner = OwnerIdentity {
            runtime,
            view,
            generation,
        };
        Ok(CallbackIntake {
            shared: Arc::clone(&self.shared),
            owner,
        })
    }

    /// Marks the exact owner generation as closing.
    ///
    /// New submissions through that generation are rejected with
    /// [`OxyError::StaleOwner`]. Entries already copied into the queue are
    /// revalidated at drain time and dropped rather than delivered. The
    /// operation is idempotent for a generation that is already closing.
    pub fn begin_teardown(&mut self, owner: OwnerIdentity) -> Result<(), OxyError> {
        let key = OwnerKey::from(owner);
        let mut state = lock_state(&self.shared.state);
        let Some(record) = state.owners.get_mut(&key) else {
            return Err(OxyError::StaleOwner);
        };
        if record.generation != owner.generation {
            return Err(OxyError::StaleOwner);
        }
        record.closing = true;
        Ok(())
    }

    /// Removes a closing owner registration after callback quiescence.
    ///
    /// The exact generation must already be closing. Removal makes later
    /// submissions through its producer fail as unknown-owner submissions with
    /// [`OxyError::StaleOwner`]. Attempting to finish an active generation
    /// returns [`OxyError::InvalidInput`].
    pub fn finish_teardown(&mut self, owner: OwnerIdentity) -> Result<(), OxyError> {
        let key = OwnerKey::from(owner);
        let mut state = lock_state(&self.shared.state);
        let Some(record) = state.owners.get(&key) else {
            return Err(OxyError::StaleOwner);
        };
        if record.generation != owner.generation {
            return Err(OxyError::StaleOwner);
        }
        if !record.closing {
            return Err(OxyError::InvalidInput);
        }
        state.owners.remove(&key);
        Ok(())
    }

    /// Drains the callbacks present at one nonreentrant event-loop checkpoint.
    ///
    /// The queue is atomically detached before any delivery, so callbacks
    /// submitted by the delivery closure remain queued for a later checkpoint.
    /// No queue lock is held while `deliver` runs. Every detached entry is
    /// revalidated against the current owner generation and closing state;
    /// stale or closing-owner entries are dropped and counted in
    /// [`DrainReport::rejected`].
    pub fn drain<F>(&mut self, mut deliver: F) -> DrainReport
    where
        F: FnMut(NormalizedCallback),
    {
        let batch = {
            let mut state = lock_state(&self.shared.state);
            state.wakeup_pending = false;
            std::mem::take(&mut state.queue)
        };

        let mut report = DrainReport::default();
        for callback in batch {
            let deliverable = {
                let state = lock_state(&self.shared.state);
                let key = OwnerKey::from(callback.owner);
                match state.owners.get(&key) {
                    Some(record) => {
                        record.generation == callback.owner.generation && !record.closing
                    }
                    None => false,
                }
            };
            if deliverable {
                report.delivered = report.delivered.saturating_add(1);
                deliver(callback);
            } else {
                report.rejected = report.rejected.saturating_add(1);
            }
        }
        report
    }

    /// Returns the number of normalized callbacks currently retained.
    pub fn queued_len(&self) -> usize {
        lock_state(&self.shared.state).queue.len()
    }
}

/// Counts the outcome of one nonreentrant drain checkpoint.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DrainReport {
    /// Entries delivered to the application checkpoint.
    pub delivered: usize,
    /// Entries dropped because owner validation no longer accepted them.
    pub rejected: usize,
}

struct Shared {
    state: Mutex<SharedState>,
    capacity: usize,
    wakeup_hook: Arc<dyn Fn() + Send + Sync + 'static>,
}

struct SharedState {
    queue: VecDeque<NormalizedCallback>,
    owners: HashMap<OwnerKey, OwnerRecord>,
    wakeup_pending: bool,
    next_sequence: u64,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct OwnerKey {
    runtime: RuntimeId,
    view: ViewId,
}

impl From<OwnerIdentity> for OwnerKey {
    fn from(owner: OwnerIdentity) -> Self {
        Self {
            runtime: owner.runtime,
            view: owner.view,
        }
    }
}

struct OwnerRecord {
    generation: OwnerGeneration,
    closing: bool,
    monotonic_watermarks: MonotonicWatermarks,
    last_ime_transaction_generation: Option<u64>,
    last_ime_query_generation: Option<u64>,
}

impl OwnerRecord {
    fn new(generation: OwnerGeneration) -> Self {
        Self {
            generation,
            closing: false,
            monotonic_watermarks: MonotonicWatermarks::default(),
            last_ime_transaction_generation: None,
            last_ime_query_generation: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ClockSeries {
    Window,
    Display,
    Input,
    Lifecycle,
    PresentationOpportunity,
    PresentationState,
}

#[derive(Clone, Copy, Debug, Default)]
struct MonotonicWatermarks {
    window: Option<u64>,
    display: Option<u64>,
    input: Option<u64>,
    lifecycle: Option<u64>,
    presentation_opportunity: Option<u64>,
    presentation_state: Option<u64>,
}

impl MonotonicWatermarks {
    fn get(&self, series: ClockSeries) -> Option<u64> {
        match series {
            ClockSeries::Window => self.window,
            ClockSeries::Display => self.display,
            ClockSeries::Input => self.input,
            ClockSeries::Lifecycle => self.lifecycle,
            ClockSeries::PresentationOpportunity => self.presentation_opportunity,
            ClockSeries::PresentationState => self.presentation_state,
        }
    }

    fn advance(&mut self, series: ClockSeries, monotonic_ns: u64) {
        match series {
            ClockSeries::Window => self.window = Some(monotonic_ns),
            ClockSeries::Display => self.display = Some(monotonic_ns),
            ClockSeries::Input => self.input = Some(monotonic_ns),
            ClockSeries::Lifecycle => self.lifecycle = Some(monotonic_ns),
            ClockSeries::PresentationOpportunity => {
                self.presentation_opportunity = Some(monotonic_ns);
            }
            ClockSeries::PresentationState => self.presentation_state = Some(monotonic_ns),
        }
    }
}

fn clock_series(event: &NormalizedEvent) -> ClockSeries {
    match event {
        NormalizedEvent::Window(_) => ClockSeries::Window,
        NormalizedEvent::Display(_) => ClockSeries::Display,
        NormalizedEvent::Input(_) => ClockSeries::Input,
        NormalizedEvent::Lifecycle(_) => ClockSeries::Lifecycle,
        NormalizedEvent::PresentationFeedback(PresentationFeedback::Opportunity(_)) => {
            ClockSeries::PresentationOpportunity
        }
        NormalizedEvent::PresentationFeedback(PresentationFeedback::SubmissionState { .. })
        | NormalizedEvent::PresentationFeedback(PresentationFeedback::Presented { .. })
        | NormalizedEvent::PresentationFeedback(PresentationFeedback::ResourcesInvalidated) => {
            ClockSeries::PresentationState
        }
    }
}

fn validate_ordering(
    record: &OwnerRecord,
    monotonic_ns: u64,
    event: &NormalizedEvent,
) -> Result<(), OxyError> {
    let series = clock_series(event);
    if let Some(last_monotonic_ns) = record.monotonic_watermarks.get(series)
        && monotonic_ns < last_monotonic_ns
    {
        return Err(OxyError::InvalidInput);
    }

    if let Some(generation) = ime_transaction_generation(event)
        && let Some(last_generation) = record.last_ime_transaction_generation
        && generation <= last_generation
    {
        return Err(OxyError::InvalidInput);
    }

    if let Some(generation) = ime_query_generation(event)
        && let Some(last_generation) = record.last_ime_query_generation
        && generation <= last_generation
    {
        return Err(OxyError::InvalidInput);
    }

    Ok(())
}

fn accept_ordering(record: &mut OwnerRecord, monotonic_ns: u64, event: &NormalizedEvent) {
    record
        .monotonic_watermarks
        .advance(clock_series(event), monotonic_ns);
    if let Some(generation) = ime_transaction_generation(event) {
        record.last_ime_transaction_generation = Some(generation);
    }
    if let Some(generation) = ime_query_generation(event) {
        record.last_ime_query_generation = Some(generation);
    }
}

fn ime_transaction_generation(event: &NormalizedEvent) -> Option<u64> {
    match event {
        NormalizedEvent::Input(InputEvent::ImeTransaction(transaction)) => {
            Some(transaction.generation)
        }
        NormalizedEvent::Window(_)
        | NormalizedEvent::Display(_)
        | NormalizedEvent::Input(InputEvent::Pointer(_))
        | NormalizedEvent::Input(InputEvent::Key(_))
        | NormalizedEvent::Input(InputEvent::Scroll(_))
        | NormalizedEvent::Input(InputEvent::Focus(_))
        | NormalizedEvent::Input(InputEvent::ImeQuery(_))
        | NormalizedEvent::Input(InputEvent::ImeQueryResult { .. })
        | NormalizedEvent::Lifecycle(_)
        | NormalizedEvent::PresentationFeedback(_) => None,
    }
}

fn ime_query_generation(event: &NormalizedEvent) -> Option<u64> {
    match event {
        NormalizedEvent::Input(InputEvent::ImeQuery(query)) => Some(query.generation),
        NormalizedEvent::Window(_)
        | NormalizedEvent::Display(_)
        | NormalizedEvent::Input(InputEvent::Pointer(_))
        | NormalizedEvent::Input(InputEvent::Key(_))
        | NormalizedEvent::Input(InputEvent::Scroll(_))
        | NormalizedEvent::Input(InputEvent::Focus(_))
        | NormalizedEvent::Input(InputEvent::ImeTransaction(_))
        | NormalizedEvent::Input(InputEvent::ImeQueryResult { .. })
        | NormalizedEvent::Lifecycle(_)
        | NormalizedEvent::PresentationFeedback(_) => None,
    }
}

fn lock_state(state: &Mutex<SharedState>) -> MutexGuard<'_, SharedState> {
    match state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
