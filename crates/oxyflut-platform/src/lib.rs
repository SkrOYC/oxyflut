//! Substrate-neutral platform callback normalization and serialized intake.
//!
//! The crate separates cloneable raw-callback producers from the
//! application-executor drain owner. Raw callbacks are validated, copied into
//! a bounded multi-producer single-consumer queue, and delivered only at an
//! explicit nonreentrant drain checkpoint.

mod contract;
mod limits;
mod normalize;
mod normalized;
mod owner;
mod queue;
mod raw;

pub use contract::{
    FocusDirection, FrameInstant, ImeAction, ImeQuery, ImeQueryKind, ImeQueryResult,
    ImeTextSegment, ImeTransaction, KeyAction, KeyEvent, OxyError, PlatformRequestId, Point,
    PointerEvent, PointerPhase, PollState, Rect, RuntimeId, ScrollDelta, ScrollSource, Selection,
    Size, TextAffinity, TextDirection, TextIndex, TextIndexUnit, TextRange, ViewId, ViewMetrics,
};
pub use limits::{MAX_IME_SEGMENTS, MAX_IME_TEXT_BYTES};
pub use normalized::{
    DisplayEvent, InputEvent, LifecycleEvent, NormalizedCallback, NormalizedEvent,
    PresentationFeedback, WindowEvent,
};
pub use owner::{DisplayId, OwnerGeneration, OwnerIdentity};
pub use queue::{CallbackDrain, CallbackIntake, CandidateCallbackIntake, DrainReport};
pub use raw::{
    RawCallback, RawCallbackFamily, RawDisplayCallback, RawDisplayMetrics, RawFocusEvent,
    RawImeQuery, RawImeQueryResult, RawImeTransaction, RawInputCallback, RawKeyEvent,
    RawLifecycleCallback, RawPointerEvent, RawPresentationFeedback, RawScrollEvent,
    RawWindowCallback, RawWindowMetrics,
};
