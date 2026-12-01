use std::error::Error;
use std::fmt::{Display, Formatter};

use crate::contract::ImeResponseStatus;

/// Identifies the ownership domain of one validated generation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GenerationKind {
    /// A live view generation.
    View,
    /// A submitted frame generation.
    Frame,
    /// A realized graphics-resource generation.
    Resource,
    /// An immutable text-layout generation.
    TextLayout,
    /// A semantics-node generation.
    SemanticsNode,
    /// A semantics-action request generation.
    SemanticsRequest,
    /// An input-method request generation.
    ImeRequest,
    /// A platform-service request generation.
    PlatformServiceRequest,
}

/// Structured failures returned by the deterministic null substrate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NullError {
    /// An event receiver was already installed.
    EventsAlreadyInstalled,
    /// An operation requires an installed event receiver.
    EventsNotInstalled,
    /// Callbacks were disabled by the ordered teardown sequence.
    CallbacksDisabled,
    /// Shutdown has started, so the operation is new work and is rejected.
    ShutdownStarted,
    /// Drain was requested before shutdown started.
    DrainBeforeShutdown,
    /// View destruction requires a completed drain.
    DrainRequired,
    /// The requested host queue capacity was zero.
    QueueCapacityInvalid,
    /// The bounded host queue had no remaining capacity.
    QueueSaturated {
        /// Configured queue capacity.
        capacity: usize,
    },
    /// A callback or service payload exceeded the null substrate's bounded size.
    PayloadTooLarge {
        /// Maximum permitted byte length.
        maximum: usize,
        /// Actual byte length.
        actual: usize,
    },
    /// A monotonically allocated generation space was exhausted.
    GenerationExhausted {
        /// Generation domain.
        kind: GenerationKind,
    },
    /// A generation is intrinsically invalid in the null implementation.
    InvalidGeneration {
        /// Generation domain.
        kind: GenerationKind,
        /// Rejected generation value.
        generation: u64,
    },
    /// A generation is already owned in its domain.
    DuplicateGeneration {
        /// Generation domain.
        kind: GenerationKind,
        /// Duplicate generation value.
        generation: u64,
    },
    /// A generation was never owned in its domain.
    UnknownGeneration {
        /// Generation domain.
        kind: GenerationKind,
        /// Unknown generation value.
        generation: u64,
    },
    /// A generation was owned but is no longer live or current.
    StaleGeneration {
        /// Generation domain.
        kind: GenerationKind,
        /// Stale generation value.
        generation: u64,
    },
    /// Two generations that must identify the same owner differed.
    GenerationMismatch {
        /// Generation domain.
        kind: GenerationKind,
        /// Expected generation value.
        expected: u64,
        /// Supplied generation value.
        actual: u64,
    },
    /// A view object belongs to a different null substrate instance.
    ForeignView,
    /// Interactive view metrics were nonfinite, negative, or had a nonpositive pixel ratio.
    InvalidMetrics,
    /// Headless metrics were nonfinite, nonpositive, or inconsistent with rounded raster extents.
    InvalidHeadlessMetrics,
    /// A caller-provided output buffer was too small.
    OutputTooSmall {
        /// Required byte length.
        required: usize,
        /// Provided byte length.
        actual: usize,
    },
    /// A texture dimension was zero or made its byte count overflow.
    InvalidTextureDimensions {
        /// Width in physical pixels.
        width: u32,
        /// Height in physical pixels.
        height: u32,
    },
    /// A texture byte length did not exactly match its dimensions and format.
    InvalidTextureLength {
        /// Required byte length.
        expected: usize,
        /// Provided byte length.
        actual: usize,
    },
    /// A transform contained a nonfinite component.
    InvalidTransform,
    /// A rectangle contained nonfinite or negative extents.
    InvalidRect,
    /// A point contained nonfinite coordinates.
    InvalidPoint,
    /// Paint contained nonfinite, unordered, unnormalized, or otherwise invalid data.
    InvalidPaint,
    /// A path contained nonfinite point coordinates.
    InvalidPath,
    /// Restore was requested without a matching save.
    RestoreWithoutSave,
    /// End layer was requested without a matching begin layer.
    EndLayerWithoutLayer,
    /// Build was requested while retained layers remained open.
    UnfinishedLayers {
        /// Number of open layers.
        depth: usize,
    },
    /// A text style run was empty, unordered, noncontiguous, out of range, or invalid.
    InvalidTextStyleRun,
    /// A text index was out of range or not on a supported boundary.
    InvalidTextIndex,
    /// A text range was inverted or otherwise invalid.
    InvalidTextRange,
    /// A paragraph maximum width was nonfinite or nonpositive.
    InvalidMaximumWidth,
    /// Registered font bytes were empty.
    EmptyFont,
    /// Text exceeded the null implementation's checked `u32` index space.
    TextTooLarge,
    /// A semantics node with selection or attributed text did not carry a text layout.
    SemanticsTextLayoutRequired {
        /// Offending node generation.
        node_generation: u64,
    },
    /// One semantics update contained the same node generation more than once.
    DuplicateSemanticsNode {
        /// Duplicate node generation.
        generation: u64,
    },
    /// A semantics deletion or lookup named a node absent from the live view.
    UnknownSemanticsNode {
        /// Unknown node generation.
        generation: u64,
    },
    /// An IME response payload did not obey the required status/payload pairing.
    ImeResponsePayloadMismatch {
        /// Supplied response status.
        status: ImeResponseStatus,
        /// Whether a response payload was supplied.
        has_response: bool,
    },
    /// A recovery attempt was zero rather than one-based.
    InvalidRecoveryAttempt {
        /// Supplied attempt number.
        attempt: u8,
    },
    /// The null implementation rejects a zero recovery deadline as no usable budget.
    InvalidRecoveryDeadline,
    /// The null implementation rejects a zero recovery memory cap as no usable budget.
    InvalidRecoveryMemoryCap,
    /// Internal state diverged from the deterministic null implementation's invariants.
    InternalInconsistency,
}

impl Display for NullError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EventsAlreadyInstalled => {
                write!(formatter, "events receiver is already installed")
            }
            Self::EventsNotInstalled => write!(formatter, "events receiver is not installed"),
            Self::CallbacksDisabled => write!(formatter, "callbacks are disabled"),
            Self::ShutdownStarted => write!(formatter, "shutdown has started"),
            Self::DrainBeforeShutdown => write!(formatter, "drain requested before shutdown"),
            Self::DrainRequired => write!(formatter, "view destruction requires drain"),
            Self::QueueCapacityInvalid => write!(formatter, "host queue capacity must be nonzero"),
            Self::QueueSaturated { capacity } => {
                write!(formatter, "host queue capacity {capacity} is exhausted")
            }
            Self::PayloadTooLarge { maximum, actual } => {
                write!(
                    formatter,
                    "payload length {actual} exceeds maximum {maximum}"
                )
            }
            Self::GenerationExhausted { kind } => {
                write!(formatter, "{kind:?} generation space is exhausted")
            }
            Self::InvalidGeneration { kind, generation } => {
                write!(formatter, "invalid {kind:?} generation {generation}")
            }
            Self::DuplicateGeneration { kind, generation } => {
                write!(formatter, "duplicate {kind:?} generation {generation}")
            }
            Self::UnknownGeneration { kind, generation } => {
                write!(formatter, "unknown {kind:?} generation {generation}")
            }
            Self::StaleGeneration { kind, generation } => {
                write!(formatter, "stale {kind:?} generation {generation}")
            }
            Self::GenerationMismatch {
                kind,
                expected,
                actual,
            } => write!(
                formatter,
                "{kind:?} generation mismatch: expected {expected}, got {actual}"
            ),
            Self::ForeignView => write!(formatter, "view belongs to a different substrate"),
            Self::InvalidMetrics => write!(formatter, "view metrics are invalid"),
            Self::InvalidHeadlessMetrics => write!(formatter, "headless metrics are invalid"),
            Self::OutputTooSmall { required, actual } => {
                write!(
                    formatter,
                    "output length {actual} is below required length {required}"
                )
            }
            Self::InvalidTextureDimensions { width, height } => {
                write!(formatter, "texture dimensions {width}x{height} are invalid")
            }
            Self::InvalidTextureLength { expected, actual } => {
                write!(
                    formatter,
                    "texture length {actual} does not equal required length {expected}"
                )
            }
            Self::InvalidTransform => write!(formatter, "transform is invalid"),
            Self::InvalidRect => write!(formatter, "rectangle is invalid"),
            Self::InvalidPoint => write!(formatter, "point is invalid"),
            Self::InvalidPaint => write!(formatter, "paint is invalid"),
            Self::InvalidPath => write!(formatter, "path is invalid"),
            Self::RestoreWithoutSave => write!(formatter, "restore without matching save"),
            Self::EndLayerWithoutLayer => {
                write!(formatter, "end layer without matching begin layer")
            }
            Self::UnfinishedLayers { depth } => {
                write!(formatter, "scene build has {depth} unfinished layers")
            }
            Self::InvalidTextStyleRun => write!(formatter, "text style run is invalid"),
            Self::InvalidTextIndex => write!(formatter, "text index is invalid"),
            Self::InvalidTextRange => write!(formatter, "text range is invalid"),
            Self::InvalidMaximumWidth => write!(formatter, "paragraph maximum width is invalid"),
            Self::EmptyFont => write!(formatter, "font bytes are empty"),
            Self::TextTooLarge => write!(formatter, "text exceeds the checked index space"),
            Self::SemanticsTextLayoutRequired { node_generation } => write!(
                formatter,
                "semantics node {node_generation} requires a text layout"
            ),
            Self::DuplicateSemanticsNode { generation } => {
                write!(
                    formatter,
                    "duplicate semantics node generation {generation}"
                )
            }
            Self::UnknownSemanticsNode { generation } => {
                write!(formatter, "unknown semantics node generation {generation}")
            }
            Self::ImeResponsePayloadMismatch {
                status,
                has_response,
            } => write!(
                formatter,
                "IME status {status:?} is inconsistent with response presence {has_response}"
            ),
            Self::InvalidRecoveryAttempt { attempt } => {
                write!(formatter, "recovery attempt {attempt} is not one-based")
            }
            Self::InvalidRecoveryDeadline => write!(formatter, "recovery deadline is zero"),
            Self::InvalidRecoveryMemoryCap => write!(formatter, "recovery memory cap is zero"),
            Self::InternalInconsistency => {
                write!(formatter, "internal null-substrate inconsistency")
            }
        }
    }
}

impl Error for NullError {}
