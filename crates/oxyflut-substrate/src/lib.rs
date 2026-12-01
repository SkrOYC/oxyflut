//! Candidate-neutral rendering-substrate contract and deterministic null implementation.

pub mod contract;
pub mod null;

pub use contract::*;
pub use null::{
    DEFAULT_HOST_QUEUE_CAPACITY, GenerationKind, MAX_CALLBACK_PAYLOAD_BYTES, MAX_CALLBACK_SEGMENTS,
    NullError, NullParagraph, NullPlatformServiceState, NullScene, NullSceneBuilder, NullSubstrate,
    NullText, NullTexture, NullView,
};
