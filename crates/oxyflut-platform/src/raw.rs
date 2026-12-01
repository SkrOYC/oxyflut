use std::time::Duration;

use crate::{
    FocusDirection, ImeAction, ImeQueryKind, ImeTextSegment, KeyAction, Point, PointerPhase, Rect,
    ScrollSource, Selection, TextRange,
};

/// One unvalidated callback payload and its host monotonic timestamp.
///
/// The timestamp is validated as a nondecreasing value within one owner
/// generation and one clock series before the payload enters the bounded
/// intake queue. The independent series are window, display, input, lifecycle,
/// presentation opportunity, and presentation state. Pointer, keyboard,
/// scroll, focus, and all input-method callbacks share the input-device clock
/// domain and therefore the input series.
///
/// [`RawPresentationFeedback::Opportunity`] is the presentation-opportunity
/// series. [`RawPresentationFeedback::SubmissionState`],
/// [`RawPresentationFeedback::Presented`], and
/// [`RawPresentationFeedback::ResourcesInvalidated`] form the
/// presentation-state series. Submission-state and presented feedback can
/// carry retrospective scanout times, while resource invalidation belongs to
/// the same pipeline-state domain rather than to opportunity target times.
/// The split is required because a pipelined compositor can report the target
/// time for a later opportunity before scanout feedback for an earlier frame;
/// the later target time is not a backwards jump of the scanout clock. Equal
/// timestamps remain valid nondecreasing input within every series. Only an
/// accepted callback advances a watermark; rejection leaves every watermark
/// unchanged.
#[derive(Clone, Debug, PartialEq)]
pub struct RawCallback {
    /// Host monotonic timestamp in nanoseconds.
    pub monotonic_ns: u64,
    /// Unvalidated callback family payload.
    pub family: RawCallbackFamily,
}

/// Selects the unvalidated callback family submitted by a host or candidate.
#[derive(Clone, Debug, PartialEq)]
pub enum RawCallbackFamily {
    /// Window metrics or close notification.
    Window(RawWindowCallback),
    /// Display topology or metrics notification.
    Display(RawDisplayCallback),
    /// Pointer, keyboard, scroll, focus, or input-method notification.
    Input(RawInputCallback),
    /// Application or view lifecycle notification.
    Lifecycle(RawLifecycleCallback),
    /// Presentation opportunity, completion, or resource notification.
    PresentationFeedback(RawPresentationFeedback),
}

/// Carries unvalidated window metrics in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RawWindowMetrics {
    /// Horizontal extent in logical pixels.
    pub width: f32,
    /// Vertical extent in logical pixels.
    pub height: f32,
    /// Physical pixels per logical pixel.
    pub device_pixel_ratio: f32,
}

/// One unvalidated window callback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RawWindowCallback {
    /// Window metrics changed.
    MetricsChanged(RawWindowMetrics),
    /// The window system requested close.
    CloseRequested,
}

/// Carries unvalidated display metrics in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RawDisplayMetrics {
    /// Opaque host display identity.
    pub display: u64,
    /// Horizontal extent in logical pixels.
    pub width: f32,
    /// Vertical extent in logical pixels.
    pub height: f32,
    /// Physical pixels per logical pixel.
    pub device_pixel_ratio: f32,
}

/// One unvalidated display callback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RawDisplayCallback {
    /// A display became available to the owner.
    Attached(RawDisplayMetrics),
    /// Display metrics changed.
    MetricsChanged(RawDisplayMetrics),
    /// A display became unavailable.
    Detached {
        /// Opaque host display identity.
        display: u64,
    },
}

/// One unvalidated input callback.
#[derive(Clone, Debug, PartialEq)]
pub enum RawInputCallback {
    /// Pointer or touch input.
    Pointer(RawPointerEvent),
    /// Keyboard input.
    Key(RawKeyEvent),
    /// Scroll input.
    Scroll(RawScrollEvent),
    /// Focus traversal input.
    Focus(RawFocusEvent),
    /// Input-method transaction.
    ImeTransaction(RawImeTransaction),
    /// Input-method query.
    ImeQuery(RawImeQuery),
    /// Input-method query acknowledgement.
    ImeQueryResult(RawImeQueryResult),
}

/// One unvalidated pointer or touch event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RawPointerEvent {
    /// Device-scoped pointer identity.
    pub pointer: u64,
    /// Event phase.
    pub phase: PointerPhase,
    /// Horizontal view-local coordinate.
    pub x: f32,
    /// Vertical view-local coordinate.
    pub y: f32,
}

/// One unvalidated keyboard event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RawKeyEvent {
    /// Physical-key identity.
    pub physical_key: u32,
    /// Logical-key identity.
    pub logical_key: u32,
    /// Press or release action.
    pub action: KeyAction,
    /// Normalized modifier mask.
    pub modifiers: u32,
}

/// One unvalidated scroll event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RawScrollEvent {
    /// Horizontal delta.
    pub x: f32,
    /// Vertical delta.
    pub y: f32,
    /// Source behavior family.
    pub source: ScrollSource,
}

/// One unvalidated focus traversal event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RawFocusEvent {
    /// Requested traversal direction.
    pub direction: FocusDirection,
}

/// One unvalidated input-method transaction.
#[derive(Clone, Debug, PartialEq)]
pub struct RawImeTransaction {
    /// Transaction generation.
    pub generation: u64,
    /// Replacement range, if the platform supplied one.
    pub replacement: Option<TextRange>,
    /// Marked or committed text.
    pub text: String,
    /// Selection after applying the transaction.
    pub selection: Selection,
    /// Marked range after applying the transaction, if any.
    pub marked: Option<TextRange>,
    /// Normalized action represented by the transaction.
    pub action: ImeAction,
    /// Closed input-context identifier.
    pub input_context: u32,
    /// True when the active field contains sensitive content.
    pub sensitive_field: bool,
    /// Attributed composition segments.
    pub segments: Vec<ImeTextSegment>,
    /// Candidate-window rectangle in view-local logical pixels.
    pub candidate_rect: Rect,
}

/// One unvalidated input-method query.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RawImeQuery {
    /// Query generation.
    pub generation: u64,
    /// Query kind.
    pub kind: ImeQueryKind,
    /// Optional query range.
    pub range: Option<TextRange>,
    /// Optional query point.
    pub point: Point,
    /// Maximum logical text units permitted in the response.
    pub maximum_units: u32,
}

/// One unvalidated input-method query acknowledgement.
#[derive(Clone, Debug, PartialEq)]
pub struct RawImeQueryResult {
    /// Generation of the query being acknowledged.
    pub query_generation: u64,
    /// Checked range represented by the returned text, if any.
    pub text_range: Option<TextRange>,
    /// Returned text.
    pub text: String,
    /// Returned attributed segments.
    pub segments: Vec<ImeTextSegment>,
    /// Current selection.
    pub selection: Selection,
    /// Current marked range, if any.
    pub marked: Option<TextRange>,
    /// Candidate or queried text rectangle.
    pub text_rect: Rect,
    /// Returned character index, if any.
    pub character_index: Option<crate::TextIndex>,
    /// Closed input-context identifier.
    pub input_context: u32,
    /// True when the active field contains sensitive content.
    pub sensitive_field: bool,
}

/// One unvalidated lifecycle callback.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RawLifecycleCallback {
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

/// One unvalidated presentation-feedback callback.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RawPresentationFeedback {
    /// A display-synchronized opportunity occurred.
    Opportunity {
        /// Target interval until the next opportunity.
        interval: Duration,
    },
    /// An asynchronous presentation submission changed state.
    SubmissionState {
        /// Opaque operating-system request identity.
        request: u64,
        /// Current asynchronous operation state.
        state: crate::PollState,
        /// Target interval until the next opportunity.
        interval: Duration,
    },
    /// A submitted frame was presented.
    Presented {
        /// Opaque operating-system request identity.
        request: u64,
        /// Target interval until the next opportunity.
        interval: Duration,
    },
    /// Presentation resources were invalidated.
    ResourcesInvalidated,
}
