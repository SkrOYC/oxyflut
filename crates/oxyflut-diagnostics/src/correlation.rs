use crate::error::CorrelationRejection;
use crate::ids::{FrameId, RuntimeId, ScopedDiagnosticId, ViewId};
use crate::registry::DiagnosticScope;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

static NEXT_ENGINE_SCOPE: AtomicU64 = AtomicU64::new(1);
static NEXT_ENTITY_GENERATION: AtomicU64 = AtomicU64::new(1);

#[derive(Debug)]
struct RuntimeMembership {}

#[derive(Debug)]
struct ViewMembership {
    runtime_generation: u64,
}

#[derive(Debug)]
struct FrameMembership {
    runtime_generation: u64,
    view_generation: u64,
}

#[derive(Debug)]
struct CorrelationState {
    engine_scope: u64,
    last_monotonic_ns: Option<u64>,
    runtimes: BTreeMap<u64, RuntimeMembership>,
    views: BTreeMap<u64, ViewMembership>,
    frames: BTreeMap<u64, FrameMembership>,
}

/// Owns bounded-lifetime runtime, view, and frame generations and one monotonic diagnostic clock.
#[derive(Debug)]
pub struct CorrelationEngine {
    state: Mutex<CorrelationState>,
    monotonic_origin: Instant,
}

impl CorrelationEngine {
    /// Creates an independent correlation scope.
    pub fn new() -> Self {
        let engine_scope = next_unique(&NEXT_ENGINE_SCOPE).unwrap_or(u64::MAX);
        Self {
            state: Mutex::new(CorrelationState {
                engine_scope,
                last_monotonic_ns: None,
                runtimes: BTreeMap::new(),
                views: BTreeMap::new(),
                frames: BTreeMap::new(),
            }),
            monotonic_origin: Instant::now(),
        }
    }

    /// Opens a live runtime generation.
    ///
    /// # Errors
    ///
    /// Returns an error when the bounded generation space or correlation state is unavailable.
    pub fn open_runtime(&self) -> Result<RuntimeId, CorrelationRejection> {
        let generation = next_unique(&NEXT_ENTITY_GENERATION)?;
        let mut state = self.lock_state()?;
        state.runtimes.insert(generation, RuntimeMembership {});
        Ok(RuntimeId::from_generation(generation))
    }

    /// Expires one runtime generation and every view and frame it owns.
    ///
    /// # Errors
    ///
    /// Returns [`CorrelationRejection::StaleRuntime`] when the identifier is already expired or unknown.
    pub fn close_runtime(&self, runtime: RuntimeId) -> Result<(), CorrelationRejection> {
        let generation = runtime.generation();
        let mut state = self.lock_state()?;
        if state.runtimes.remove(&generation).is_none() {
            return Err(CorrelationRejection::StaleRuntime);
        }
        state
            .views
            .retain(|_, view| view.runtime_generation != generation);
        state
            .frames
            .retain(|_, frame| frame.runtime_generation != generation);
        Ok(())
    }

    /// Opens a live view generation owned by `runtime`.
    ///
    /// # Errors
    ///
    /// Returns an error when the runtime is stale, the generation space is exhausted, or state is unavailable.
    pub fn open_view(&self, runtime: RuntimeId) -> Result<ViewId, CorrelationRejection> {
        let generation = next_unique(&NEXT_ENTITY_GENERATION)?;
        let runtime_generation = runtime.generation();
        let mut state = self.lock_state()?;
        if !state.runtimes.contains_key(&runtime_generation) {
            return Err(CorrelationRejection::StaleRuntime);
        }
        state
            .views
            .insert(generation, ViewMembership { runtime_generation });
        Ok(ViewId::from_generation(generation))
    }

    /// Expires one view generation and every frame it owns.
    ///
    /// # Errors
    ///
    /// Returns [`CorrelationRejection::StaleView`] when the identifier is already expired or unknown.
    pub fn close_view(&self, view: ViewId) -> Result<(), CorrelationRejection> {
        let generation = view.generation();
        let mut state = self.lock_state()?;
        if state.views.remove(&generation).is_none() {
            return Err(CorrelationRejection::StaleView);
        }
        state
            .frames
            .retain(|_, frame| frame.view_generation != generation);
        Ok(())
    }

    /// Opens a live frame generation owned by `view`.
    ///
    /// # Errors
    ///
    /// Returns an error when the view is stale, the generation space is exhausted, or state is unavailable.
    pub fn begin_frame(&self, view: ViewId) -> Result<FrameId, CorrelationRejection> {
        let generation = next_unique(&NEXT_ENTITY_GENERATION)?;
        let view_generation = view.generation();
        let mut state = self.lock_state()?;
        let Some(view_membership) = state.views.get(&view_generation) else {
            return Err(CorrelationRejection::StaleView);
        };
        let runtime_generation = view_membership.runtime_generation;
        state.frames.insert(
            generation,
            FrameMembership {
                runtime_generation,
                view_generation,
            },
        );
        Ok(FrameId::from_generation(generation))
    }

    /// Expires one frame generation.
    ///
    /// # Errors
    ///
    /// Returns [`CorrelationRejection::StaleFrame`] when the identifier is already expired or unknown.
    pub fn end_frame(&self, frame: FrameId) -> Result<(), CorrelationRejection> {
        let generation = frame.generation();
        let mut state = self.lock_state()?;
        if state.frames.remove(&generation).is_none() {
            return Err(CorrelationRejection::StaleFrame);
        }
        Ok(())
    }

    /// Returns nanoseconds elapsed on this engine's monotonic clock.
    ///
    /// Values saturate at [`u64::MAX`] rather than wrapping after the representable duration.
    pub fn monotonic_ns_now(&self) -> u64 {
        u64::try_from(self.monotonic_origin.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }

    /// Stamps and validates one context using the engine's current monotonic clock value.
    ///
    /// The clock is read while the correlation-state lock is held, so engine-stamped timestamp
    /// generation and reservation are atomic: concurrent callers are serialized by the lock and
    /// can never reject one another as nonmonotonic.
    ///
    /// # Errors
    ///
    /// Returns the same bounded-lifetime failures as [`Self::validate_context`]. Engine-stamped
    /// timestamps cannot produce [`CorrelationRejection::NonMonotonicTimestamp`] because every
    /// clock read is serialized after the previous reservation.
    pub fn validate_context_now(
        &self,
        context: DiagnosticContext,
        scope: DiagnosticScope,
    ) -> Result<CorrelationStamp, CorrelationRejection> {
        let mut state = self.lock_state()?;
        let monotonic_ns = self.monotonic_ns_now();
        reserve_stamp(&mut state, context, scope, monotonic_ns)
    }

    /// Validates and reserves one nondecreasing monotonic timestamp for a context and event scope.
    ///
    /// A successful call returns scoped identifiers suitable for schema serialization. The timestamp is
    /// reserved even when the resulting record is later sampled out or dropped by a bounded sink.
    ///
    /// # Errors
    ///
    /// Returns a precise rejection for stale, missing, mismatched, cross-runtime, or nonmonotonic input.
    pub fn validate_context(
        &self,
        context: DiagnosticContext,
        scope: DiagnosticScope,
        monotonic_ns: u64,
    ) -> Result<CorrelationStamp, CorrelationRejection> {
        let mut state = self.lock_state()?;
        reserve_stamp(&mut state, context, scope, monotonic_ns)
    }

    fn lock_state(&self) -> Result<MutexGuard<'_, CorrelationState>, CorrelationRejection> {
        self.state
            .lock()
            .map_err(|_| CorrelationRejection::StateUnavailable)
    }
}

impl Default for CorrelationEngine {
    fn default() -> Self {
        Self::new()
    }
}

fn next_unique(counter: &AtomicU64) -> Result<u64, CorrelationRejection> {
    counter
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
            current.checked_add(1)
        })
        .map_err(|_| CorrelationRejection::IdentifierGenerationExhausted)
}

fn reserve_stamp(
    state: &mut CorrelationState,
    context: DiagnosticContext,
    scope: DiagnosticScope,
    monotonic_ns: u64,
) -> Result<CorrelationStamp, CorrelationRejection> {
    validate_membership(state, context, scope)?;
    if let Some(previous) = state.last_monotonic_ns
        && monotonic_ns < previous
    {
        return Err(CorrelationRejection::NonMonotonicTimestamp);
    }
    state.last_monotonic_ns = Some(monotonic_ns);
    let runtime_id = ScopedDiagnosticId::new(state.engine_scope, context.runtime.generation());
    let view_id = context
        .view
        .map(|view| ScopedDiagnosticId::new(state.engine_scope, view.generation()));
    let frame_id = context
        .frame
        .map(|frame| ScopedDiagnosticId::new(state.engine_scope, frame.generation()));
    Ok(CorrelationStamp {
        scope,
        monotonic_ns,
        runtime_id,
        view_id,
        frame_id,
    })
}

fn validate_membership(
    state: &CorrelationState,
    context: DiagnosticContext,
    scope: DiagnosticScope,
) -> Result<(), CorrelationRejection> {
    match scope {
        DiagnosticScope::Runtime => validate_runtime_scope(state, context),
        DiagnosticScope::View => validate_view_scope(state, context),
        DiagnosticScope::Frame => validate_frame_scope(state, context),
    }
}

fn validate_runtime_scope(
    state: &CorrelationState,
    context: DiagnosticContext,
) -> Result<(), CorrelationRejection> {
    if context.view.is_some() || context.frame.is_some() {
        return Err(CorrelationRejection::UnexpectedViewOrFrame);
    }
    if !state.runtimes.contains_key(&context.runtime.generation()) {
        return Err(CorrelationRejection::StaleRuntime);
    }
    Ok(())
}

fn validate_view_scope(
    state: &CorrelationState,
    context: DiagnosticContext,
) -> Result<(), CorrelationRejection> {
    if context.frame.is_some() {
        return Err(CorrelationRejection::UnexpectedFrame);
    }
    let Some(view) = context.view else {
        return Err(CorrelationRejection::MissingView);
    };
    let Some(view_membership) = state.views.get(&view.generation()) else {
        return Err(CorrelationRejection::StaleView);
    };
    if view_membership.runtime_generation != context.runtime.generation() {
        return Err(CorrelationRejection::CrossRuntimeView);
    }
    if !state.runtimes.contains_key(&context.runtime.generation()) {
        return Err(CorrelationRejection::StaleRuntime);
    }
    Ok(())
}

fn validate_frame_scope(
    state: &CorrelationState,
    context: DiagnosticContext,
) -> Result<(), CorrelationRejection> {
    let Some(view) = context.view else {
        return Err(CorrelationRejection::MissingView);
    };
    let Some(frame) = context.frame else {
        return Err(CorrelationRejection::MissingFrame);
    };
    let Some(view_membership) = state.views.get(&view.generation()) else {
        return Err(CorrelationRejection::StaleView);
    };
    let Some(frame_membership) = state.frames.get(&frame.generation()) else {
        return Err(CorrelationRejection::StaleFrame);
    };
    if view_membership.runtime_generation != context.runtime.generation() {
        return Err(CorrelationRejection::CrossRuntimeView);
    }
    if frame_membership.runtime_generation != context.runtime.generation()
        || frame_membership.view_generation != view.generation()
    {
        return Err(CorrelationRejection::CrossRuntimeFrame);
    }
    if !state.runtimes.contains_key(&context.runtime.generation()) {
        return Err(CorrelationRejection::StaleRuntime);
    }
    Ok(())
}

/// Carries the runtime, view, and frame identifiers required by one event scope.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DiagnosticContext {
    runtime: RuntimeId,
    view: Option<ViewId>,
    frame: Option<FrameId>,
}

impl DiagnosticContext {
    /// Creates a runtime-scoped context.
    pub const fn runtime(runtime: RuntimeId) -> Self {
        Self {
            runtime,
            view: None,
            frame: None,
        }
    }

    /// Creates a view-scoped context.
    pub const fn view(runtime: RuntimeId, view: ViewId) -> Self {
        Self {
            runtime,
            view: Some(view),
            frame: None,
        }
    }

    /// Creates a frame-scoped context.
    pub const fn frame(runtime: RuntimeId, view: ViewId, frame: FrameId) -> Self {
        Self {
            runtime,
            view: Some(view),
            frame: Some(frame),
        }
    }

    /// Returns the runtime identifier supplied in the context.
    pub const fn runtime_id(self) -> RuntimeId {
        self.runtime
    }

    /// Returns the optional view identifier supplied in the context.
    pub const fn view_id(self) -> Option<ViewId> {
        self.view
    }

    /// Returns the optional frame identifier supplied in the context.
    pub const fn frame_id(self) -> Option<FrameId> {
        self.frame
    }
}

/// A validated monotonic timestamp and schema-scoped identifier set.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CorrelationStamp {
    scope: DiagnosticScope,
    monotonic_ns: u64,
    runtime_id: ScopedDiagnosticId,
    view_id: Option<ScopedDiagnosticId>,
    frame_id: Option<ScopedDiagnosticId>,
}

impl CorrelationStamp {
    /// Returns the validated event scope.
    pub const fn scope(self) -> DiagnosticScope {
        self.scope
    }

    /// Returns the reserved nondecreasing monotonic timestamp in nanoseconds.
    pub const fn monotonic_ns(self) -> u64 {
        self.monotonic_ns
    }

    /// Returns the scoped runtime identifier.
    pub const fn runtime_id(self) -> ScopedDiagnosticId {
        self.runtime_id
    }

    /// Returns the scoped view identifier when the event is view- or frame-scoped.
    pub const fn view_id(self) -> Option<ScopedDiagnosticId> {
        self.view_id
    }

    /// Returns the scoped frame identifier when the event is frame-scoped.
    pub const fn frame_id(self) -> Option<ScopedDiagnosticId> {
        self.frame_id
    }
}
