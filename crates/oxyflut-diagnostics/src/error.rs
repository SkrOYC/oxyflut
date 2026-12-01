use std::error::Error;
use std::fmt::{Display, Formatter};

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

/// Identifies why a diagnostic record violates the fixed registry or record contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContractViolation {
    /// The diagnostic record schema version is not `3.0.0`.
    UnsupportedSchemaVersion,
    /// The diagnostic registry version is not `2.0.0`.
    UnsupportedRegistryVersion,
    /// The event name is not one of the thirteen registry events.
    UnknownEventName,
    /// The field name is not declared for the event.
    UndeclaredField,
    /// The value kind differs from the registry declaration.
    WrongValueKind,
    /// An integer value is outside the declared closed enum.
    EnumViolation,
    /// A numeric value is below the declared minimum.
    MinimumViolation,
    /// A numeric value is above the declared maximum.
    MaximumViolation,
    /// More than thirty-two fields were supplied.
    TooManyFields,
    /// The same field name was supplied more than once.
    DuplicateField,
    /// A floating-point value was NaN or infinite.
    NonFiniteNumber,
    /// A scoped identifier did not match two lowercase sixteen-digit hexadecimal halves.
    MalformedIdentifier,
    /// The correlation stamp scope does not match the event scope.
    MismatchedCorrelationScope,
}

impl Display for ContractViolation {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::UnsupportedSchemaVersion => "unsupported diagnostic schema version",
            Self::UnsupportedRegistryVersion => "unsupported diagnostic registry version",
            Self::UnknownEventName => "unknown diagnostic event name",
            Self::UndeclaredField => "diagnostic field is not declared by the registry",
            Self::WrongValueKind => "diagnostic field value kind violates the registry",
            Self::EnumViolation => "diagnostic field value violates the registry enum",
            Self::MinimumViolation => "diagnostic field value violates the registry minimum",
            Self::MaximumViolation => "diagnostic field value violates the registry maximum",
            Self::TooManyFields => "diagnostic record contains too many fields",
            Self::DuplicateField => "diagnostic record contains a duplicate field",
            Self::NonFiniteNumber => "diagnostic number is not finite",
            Self::MalformedIdentifier => "diagnostic scoped identifier is malformed",
            Self::MismatchedCorrelationScope => "correlation stamp scope does not match the event",
        })
    }
}

impl Error for ContractViolation {}

/// Identifies why a bounded-lifetime correlation context was rejected.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CorrelationRejection {
    /// The runtime identifier is unknown or expired.
    StaleRuntime,
    /// The view identifier is unknown or expired.
    StaleView,
    /// The frame identifier is unknown or expired.
    StaleFrame,
    /// A required view identifier is absent.
    MissingView,
    /// A required frame identifier is absent.
    MissingFrame,
    /// A view identifier belongs to another runtime.
    CrossRuntimeView,
    /// A frame identifier belongs to another runtime or view.
    CrossRuntimeFrame,
    /// A runtime-scoped record carried a view or frame identifier.
    UnexpectedViewOrFrame,
    /// A view-scoped record carried a frame identifier.
    UnexpectedFrame,
    /// The supplied monotonic timestamp is older than the previous accepted timestamp.
    NonMonotonicTimestamp,
    /// The bounded identifier generation space is exhausted.
    IdentifierGenerationExhausted,
    /// The correlation state is unavailable.
    StateUnavailable,
}

impl Display for CorrelationRejection {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::StaleRuntime => "runtime identifier is stale or unknown",
            Self::StaleView => "view identifier is stale or unknown",
            Self::StaleFrame => "frame identifier is stale or unknown",
            Self::MissingView => "required view identifier is missing",
            Self::MissingFrame => "required frame identifier is missing",
            Self::CrossRuntimeView => "view identifier belongs to another runtime",
            Self::CrossRuntimeFrame => "frame identifier belongs to another runtime or view",
            Self::UnexpectedViewOrFrame => "runtime-scoped record carried view or frame context",
            Self::UnexpectedFrame => "view-scoped record carried frame context",
            Self::NonMonotonicTimestamp => "diagnostic timestamp moved backwards",
            Self::IdentifierGenerationExhausted => {
                "diagnostic identifier generation space exhausted"
            }
            Self::StateUnavailable => "diagnostic correlation state is unavailable",
        })
    }
}

impl Error for CorrelationRejection {}

/// Reports a validation failure before a diagnostic record reaches sink admission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticEmitError {
    /// The record violates the schema or registry contract.
    Contract(ContractViolation),
    /// The record violates monotonic or bounded-lifetime correlation rules.
    Correlation(CorrelationRejection),
}

impl Display for DiagnosticEmitError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Contract(violation) => {
                write!(formatter, "diagnostic contract violation: {violation}")
            }
            Self::Correlation(rejection) => {
                write!(formatter, "diagnostic correlation rejection: {rejection}")
            }
        }
    }
}

impl Error for DiagnosticEmitError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Contract(violation) => Some(violation),
            Self::Correlation(rejection) => Some(rejection),
        }
    }
}
