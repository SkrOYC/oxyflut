use std::error::Error;
use std::fmt::{Display, Formatter};
use std::time::Duration;

/// Identifies one application runtime generation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeId(u64);

impl RuntimeId {
    /// Creates an identifier from its opaque integer representation.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the opaque integer representation.
    pub const fn into_raw(self) -> u64 {
        self.0
    }
}

/// Identifies one live view generation within an application runtime.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ViewId(u64);

impl ViewId {
    /// Creates an identifier from its opaque integer representation.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the opaque integer representation.
    pub const fn into_raw(self) -> u64 {
        self.0
    }
}

/// Identifies one asynchronous operating-system request.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct PlatformRequestId(u64);

impl PlatformRequestId {
    /// Creates an identifier from its opaque integer representation.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the opaque integer representation.
    pub const fn into_raw(self) -> u64 {
        self.0
    }
}

/// Reports an expected failure through the safe application surface.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum OxyError {
    /// The supplied owner is missing, stale, or belongs to another runtime.
    StaleOwner,
    /// A value, range, index, or state transition is invalid.
    InvalidInput,
    /// A bounded queue, cache, or allocation limit was reached.
    ResourceLimit,
    /// The operating environment doesn't provide the requested capability.
    Unsupported,
    /// The operation was canceled before publication.
    Cancelled,
    /// The selected substrate rejected or failed the operation.
    SubstrateFailure,
    /// Recovery exhausted its deadline, attempt count, or memory limit.
    RecoveryExhausted,
}

impl Display for OxyError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::StaleOwner => "the owner is stale",
            Self::InvalidInput => "the input is invalid",
            Self::ResourceLimit => "a resource limit was reached",
            Self::Unsupported => "the capability is unsupported",
            Self::Cancelled => "the operation was cancelled",
            Self::SubstrateFailure => "the substrate operation failed",
            Self::RecoveryExhausted => "surface recovery was exhausted",
        })
    }
}

impl Error for OxyError {}

/// Stores a two-dimensional point in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// Horizontal coordinate.
    pub x: f32,
    /// Vertical coordinate.
    pub y: f32,
}

/// Stores a two-dimensional size in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    /// Horizontal extent.
    pub width: f32,
    /// Vertical extent.
    pub height: f32,
}

/// Stores an axis-aligned rectangle in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Rectangle origin.
    pub origin: Point,
    /// Rectangle size.
    pub size: Size,
}

/// Selects logical text direction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextDirection {
    /// Text and directional layout proceed left to right.
    LeftToRight,
    /// Text and directional layout proceed right to left.
    RightToLeft,
}

/// Selects the unit carried by a text index.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextIndex {
    /// A checked UTF-8 byte offset.
    Utf8Bytes(u32),
    /// A checked UTF-16 code-unit offset.
    Utf16Units(u32),
    /// A checked grapheme-boundary ordinal.
    Grapheme(u32),
    /// A logical text position within one immutable layout generation.
    Logical(u32),
}

/// Selects a text-index unit without carrying an offset.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextIndexUnit {
    /// UTF-8 byte offsets.
    Utf8Bytes,
    /// UTF-16 code-unit offsets.
    Utf16Units,
    /// Grapheme-boundary ordinals.
    Grapheme,
    /// Logical positions within one immutable layout generation.
    Logical,
}

/// Describes a half-open text range.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TextRange {
    /// Inclusive range start.
    pub start: TextIndex,
    /// Exclusive range end.
    pub end: TextIndex,
}

/// Describes one text selection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Selection {
    /// Selected range.
    pub range: TextRange,
    /// True when the logical caret is at the range start.
    pub caret_at_start: bool,
}

/// Describes one attributed input method editor text segment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ImeTextSegment {
    /// Segment range in checked logical indices.
    pub range: TextRange,
    /// Closed platform-independent attribute mask.
    pub attributes: u64,
}

/// Selects caret affinity at a bidirectional boundary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextAffinity {
    /// Prefer the upstream visual position.
    Upstream,
    /// Prefer the downstream visual position.
    Downstream,
}

/// Describes view metrics owned by one view generation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewMetrics {
    /// Logical view size.
    pub logical_size: Size,
    /// Physical pixels per logical pixel.
    pub device_pixel_ratio: f32,
}

/// Describes one display-synchronized frame instant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FrameInstant {
    /// Monotonic timestamp in nanoseconds.
    pub monotonic_ns: u64,
    /// Target interval until the next opportunity.
    pub interval: Duration,
}

/// Selects pointer contact state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PointerPhase {
    /// A contact or pointer button began.
    Down,
    /// An active pointer moved.
    Move,
    /// An active pointer ended normally.
    Up,
    /// An active pointer was canceled.
    Cancel,
}

/// Describes one normalized pointer or touch event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerEvent {
    /// Device-scoped pointer identity.
    pub pointer: u64,
    /// Event phase.
    pub phase: PointerPhase,
    /// View-local position.
    pub position: Point,
    /// Monotonic event timestamp.
    pub monotonic_ns: u64,
}

/// Selects a normalized keyboard action.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyAction {
    /// A key became pressed.
    Down,
    /// A key was released.
    Up,
}

/// Describes one normalized keyboard event without text content.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyEvent {
    /// Physical-key identity.
    pub physical_key: u32,
    /// Logical-key identity.
    pub logical_key: u32,
    /// Press or release action.
    pub action: KeyAction,
    /// Normalized modifier mask.
    pub modifiers: u32,
}

/// Selects focus traversal direction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FocusDirection {
    /// Move to the next traversal node.
    Next,
    /// Move to the previous traversal node.
    Previous,
    /// Move spatially left.
    Left,
    /// Move spatially right.
    Right,
    /// Move spatially up.
    Up,
    /// Move spatially down.
    Down,
}

/// Selects the source of a scroll update.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScrollSource {
    /// Discrete mouse-wheel input.
    Wheel,
    /// Precision pointer or trackpad input.
    Precision,
    /// Direct touch input.
    Touch,
    /// Momentum after an input sequence.
    Momentum,
    /// Accessibility or programmatic movement.
    Programmatic,
}

/// Describes one scroll delta.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollDelta {
    /// Horizontal delta.
    pub x: f32,
    /// Vertical delta.
    pub y: f32,
    /// Source behavior family.
    pub source: ScrollSource,
}

/// Reports one asynchronous operation state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PollState {
    /// Work is still pending.
    Pending,
    /// Work completed and published its output.
    Ready,
}

/// Selects a normalized input method editor action.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImeAction {
    /// Inserts or replaces text.
    Insert,
    /// Sets or updates marked text.
    SetMarked,
    /// Clears marked state without committing text.
    Unmark,
    /// Commits the active composition.
    Commit,
    /// Cancels the active composition.
    Cancel,
    /// Deletes surrounding text.
    DeleteSurrounding,
    /// Transfers input method editor focus.
    FocusTransfer,
    /// Reports a platform-specific lock or layout transition.
    PlatformTransition,
}

/// Selects a bidirectional input method editor query.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImeQueryKind {
    /// Requests bounded surrounding text and attributes.
    SurroundingText,
    /// Requests text and attributes for one range.
    AttributedText,
    /// Requests the text index at a view-local point.
    CharacterIndexAtPoint,
    /// Requests geometry for one text range.
    TextRect,
    /// Requests selection and marked-range state.
    SelectionState,
    /// Requests input-context and sensitive-field state.
    InputContext,
}

/// Describes one checked input method editor query.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImeQuery {
    /// Query generation acknowledged exactly once.
    pub generation: u64,
    /// Query kind.
    pub kind: ImeQueryKind,
    /// Optional checked query range.
    pub range: Option<TextRange>,
    /// Optional query point; ignored for non-point queries.
    pub point: Point,
    /// Maximum logical text units permitted in the response.
    pub maximum_units: u32,
}

/// Owns one bounded input method editor query result.
#[derive(Clone, Debug, PartialEq)]
pub struct ImeQueryResult {
    /// Checked range represented by the returned text, if any.
    pub text_range: Option<TextRange>,
    /// Returned text, bounded by the query.
    pub text: String,
    /// Returned attributed segments.
    pub segments: Vec<ImeTextSegment>,
    /// Current selection.
    pub selection: Selection,
    /// Current marked range, if any.
    pub marked: Option<TextRange>,
    /// Candidate or queried text rectangle.
    pub text_rect: Rect,
    /// Checked character index returned for a point query, if any.
    pub character_index: Option<TextIndex>,
    /// Closed input-context identifier.
    pub input_context: u32,
    /// True when the active field contains sensitive content.
    pub sensitive_field: bool,
}

/// Describes one input method editor transaction.
#[derive(Clone, Debug, PartialEq)]
pub struct ImeTransaction {
    /// Monotonic transaction generation.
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
