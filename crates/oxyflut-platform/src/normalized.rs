use crate::{
    DisplayId, FocusDirection, FrameInstant, ImeQuery, ImeQueryResult, ImeTransaction, KeyEvent,
    OwnerIdentity, PlatformRequestId, PointerEvent, PollState, ScrollDelta, Size, ViewMetrics,
};

/// One validated callback in serialized intake order.
///
/// `sequence` is assigned by the bounded queue and is unique within one
/// [`crate::CallbackDrain`] instance. `monotonic_ns` is the host timestamp
/// validated against the owner generation's matching clock series before
/// intake. Timestamp-bearing nested values, such as [`PointerEvent`] and
/// [`FrameInstant`], carry the same timestamp.
#[derive(Clone, Debug, PartialEq)]
pub struct NormalizedCallback {
    /// Exact owner generation that submitted the callback.
    pub owner: OwnerIdentity,
    /// Serialized queue order assigned at intake.
    pub sequence: u64,
    /// Validated host monotonic timestamp in nanoseconds.
    pub monotonic_ns: u64,
    /// Normalized event payload.
    pub event: NormalizedEvent,
}

/// Selects one normalized callback family.
#[derive(Clone, Debug, PartialEq)]
pub enum NormalizedEvent {
    /// Window notification.
    Window(WindowEvent),
    /// Display notification.
    Display(DisplayEvent),
    /// Input notification.
    Input(InputEvent),
    /// Lifecycle notification.
    Lifecycle(LifecycleEvent),
    /// Presentation feedback.
    PresentationFeedback(PresentationFeedback),
}

/// One normalized window callback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WindowEvent {
    /// Window metrics changed.
    MetricsChanged(ViewMetrics),
    /// The window system requested close.
    CloseRequested,
}

/// One normalized display callback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DisplayEvent {
    /// A display became available to the owner.
    Attached {
        /// Normalized opaque display identity.
        display: DisplayId,
        /// Display extent in logical pixels.
        logical_size: Size,
        /// Physical pixels per logical pixel.
        device_pixel_ratio: f32,
    },
    /// Display metrics changed.
    MetricsChanged {
        /// Normalized opaque display identity.
        display: DisplayId,
        /// Display extent in logical pixels.
        logical_size: Size,
        /// Physical pixels per logical pixel.
        device_pixel_ratio: f32,
    },
    /// A display became unavailable.
    Detached {
        /// Normalized opaque display identity.
        display: DisplayId,
    },
}

/// One normalized input callback.
#[derive(Clone, Debug, PartialEq)]
pub enum InputEvent {
    /// Pointer or touch input.
    Pointer(PointerEvent),
    /// Keyboard input. The validated event timestamp is carried by
    /// [`NormalizedCallback::monotonic_ns`].
    Key(KeyEvent),
    /// Scroll input.
    Scroll(ScrollDelta),
    /// Focus traversal input.
    Focus(FocusDirection),
    /// Input-method transaction.
    ImeTransaction(ImeTransaction),
    /// Input-method query.
    ImeQuery(ImeQuery),
    /// Input-method query acknowledgement.
    ImeQueryResult {
        /// Generation of the query being acknowledged.
        query_generation: u64,
        /// Bounded query result.
        result: ImeQueryResult,
    },
}

/// One normalized lifecycle callback.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LifecycleEvent {
    /// The owner started.
    Started,
    /// The owner resumed active operation.
    Resumed,
    /// The owner paused active operation.
    Paused,
    /// The owner's logical text direction changed.
    TextDirectionChanged {
        /// New logical text direction.
        direction: crate::TextDirection,
    },
    /// The owner is terminating.
    Terminating,
}

/// One normalized presentation-feedback callback.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PresentationFeedback {
    /// A display-synchronized opportunity occurred.
    Opportunity(FrameInstant),
    /// An asynchronous presentation submission changed state.
    SubmissionState {
        /// Operating-system request identity.
        request: PlatformRequestId,
        /// Current asynchronous operation state.
        state: PollState,
        /// Display-synchronized instant for the feedback.
        instant: FrameInstant,
    },
    /// A submitted frame was presented.
    Presented {
        /// Operating-system request identity.
        request: PlatformRequestId,
        /// Display-synchronized instant for the feedback.
        instant: FrameInstant,
    },
    /// Presentation resources were invalidated. The invalidation timestamp is
    /// carried by [`NormalizedCallback::monotonic_ns`].
    ResourcesInvalidated,
}
