use crate::error::ContractViolation;
use std::fmt::{Display, Formatter};

/// Identifies one application runtime generation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeId(u64);

impl RuntimeId {
    pub(crate) const fn from_generation(generation: u64) -> Self {
        Self(generation)
    }

    pub(crate) const fn generation(self) -> u64 {
        self.0
    }
}

/// Identifies one live view generation within an application runtime.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ViewId(u64);

impl ViewId {
    pub(crate) const fn from_generation(generation: u64) -> Self {
        Self(generation)
    }

    pub(crate) const fn generation(self) -> u64 {
        self.0
    }
}

/// Identifies one live frame generation within a view.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct FrameId(u64);

impl FrameId {
    pub(crate) const fn from_generation(generation: u64) -> Self {
        Self(generation)
    }

    pub(crate) const fn generation(self) -> u64 {
        self.0
    }
}

/// Stores the runtime scope and generation halves of a schema scoped identifier.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ScopedDiagnosticId {
    runtime_scope: u64,
    generation: u64,
}

impl ScopedDiagnosticId {
    pub(crate) const fn new(runtime_scope: u64, generation: u64) -> Self {
        Self {
            runtime_scope,
            generation,
        }
    }

    /// Parses the exact `hhhhhhhhhhhhhhhh:hhhhhhhhhhhhhhhh` lowercase hexadecimal form.
    ///
    /// # Errors
    ///
    /// Returns [`ContractViolation::MalformedIdentifier`] when the input differs from the schema pattern.
    pub fn parse(input: &str) -> Result<Self, ContractViolation> {
        let bytes = input.as_bytes();
        if bytes.len() != 33 || bytes.get(16) != Some(&b':') {
            return Err(ContractViolation::MalformedIdentifier);
        }
        let first = parse_hex_half(&bytes[0..16])?;
        let second = parse_hex_half(&bytes[17..33])?;
        Ok(Self::new(first, second))
    }

    /// Returns the runtime-scope half of the identifier.
    pub const fn runtime_scope(self) -> u64 {
        self.runtime_scope
    }

    /// Returns the bounded-generation half of the identifier.
    pub const fn generation(self) -> u64 {
        self.generation
    }
}

impl Display for ScopedDiagnosticId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{:016x}:{:016x}",
            self.runtime_scope, self.generation
        )
    }
}

fn parse_hex_half(bytes: &[u8]) -> Result<u64, ContractViolation> {
    let mut value = 0_u64;
    for byte in bytes {
        let digit = match byte {
            b'0'..=b'9' => u64::from(byte - b'0'),
            b'a'..=b'f' => u64::from(byte - b'a') + 10,
            _ => return Err(ContractViolation::MalformedIdentifier),
        };
        value = value
            .checked_mul(16)
            .and_then(|shifted| shifted.checked_add(digit))
            .ok_or(ContractViolation::MalformedIdentifier)?;
    }
    Ok(value)
}
