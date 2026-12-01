//! Deterministic null implementation of the substrate contract for tests and qualification scaffolds.

mod adapter;
mod error;
mod scene;
mod text;

pub use adapter::{
    DEFAULT_HOST_QUEUE_CAPACITY, MAX_CALLBACK_PAYLOAD_BYTES, MAX_CALLBACK_SEGMENTS,
    NullPlatformServiceState, NullSubstrate, NullView,
};
pub use error::{GenerationKind, NullError};
pub use scene::{NullScene, NullSceneBuilder, NullTexture};
pub use text::{NullParagraph, NullText};
