use crate::{RuntimeId, ViewId};

/// Identifies one registration generation of a runtime-view callback owner.
///
/// The identifier is copyable and may cross executor boundaries. It grants no
/// access to the owner object or to application state by itself.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct OwnerGeneration(u64);

impl OwnerGeneration {
    pub(crate) const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the opaque integer representation.
    pub const fn into_raw(self) -> u64 {
        self.0
    }
}

/// Identifies the exact owner generation that produced a normalized callback.
///
/// Runtime and view identifiers scope the owner, while the generation
/// distinguishes a live registration from every earlier registration of the
/// same runtime-view pair.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct OwnerIdentity {
    /// Owning application runtime.
    pub runtime: RuntimeId,
    /// Owning view within the runtime.
    pub view: ViewId,
    /// Registration generation valid for this callback.
    pub generation: OwnerGeneration,
}

/// Identifies one host display without exposing a platform handle.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DisplayId(u64);

impl DisplayId {
    /// Creates an identifier from its opaque integer representation.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the opaque integer representation.
    pub const fn into_raw(self) -> u64 {
        self.0
    }
}
