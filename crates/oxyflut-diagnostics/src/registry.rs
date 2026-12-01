use crate::error::ContractViolation;

/// The diagnostic record schema implemented by this crate.
pub const DIAGNOSTIC_SCHEMA_VERSION: &str = "3.0.0";

/// The diagnostic event registry implemented by this crate.
pub const DIAGNOSTIC_REGISTRY_VERSION: &str = "2.0.0";

/// The maximum number of fields admitted by the diagnostic record schema.
pub const MAX_DIAGNOSTIC_FIELDS: usize = 32;

/// Classifies the privacy boundary assigned to an event or field by the registry.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum DiagnosticPrivacyClass {
    /// Operational metadata that does not represent user content.
    Operational,
    /// Numeric or boolean metadata derived from private content without carrying that content.
    PrivateRedacted,
}

impl DiagnosticPrivacyClass {
    /// Returns the exact registry spelling of the privacy class.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Operational => "operational",
            Self::PrivateRedacted => "private-redacted",
        }
    }
}

/// Identifies the closed value kind declared for one registry field.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum DiagnosticValueKind {
    /// A JSON boolean value.
    Boolean,
    /// A JSON integer value.
    Integer,
    /// A finite JSON number value.
    Number,
}

impl DiagnosticValueKind {
    /// Returns the exact registry spelling of the value kind.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Boolean => "boolean",
            Self::Integer => "integer",
            Self::Number => "number",
        }
    }
}

/// Identifies the correlation context required by one diagnostic event.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum DiagnosticScope {
    /// The event requires only a live runtime identifier.
    Runtime,
    /// The event requires a live runtime and view identifier.
    View,
    /// The event requires a live runtime, view, and frame identifier.
    Frame,
}

/// Describes one field exactly as declared by registry version `2.0.0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiagnosticFieldDeclaration {
    name: &'static str,
    privacy_class: DiagnosticPrivacyClass,
    kind: DiagnosticValueKind,
    enum_values: &'static [i64],
    minimum: Option<f64>,
    maximum: Option<f64>,
}

impl DiagnosticFieldDeclaration {
    /// Returns the registry field name.
    pub const fn name(self) -> &'static str {
        self.name
    }

    /// Returns the registry privacy classification.
    pub const fn privacy_class(self) -> DiagnosticPrivacyClass {
        self.privacy_class
    }

    /// Returns the required value kind.
    pub const fn kind(self) -> DiagnosticValueKind {
        self.kind
    }

    /// Returns the closed integer enumeration, or an empty slice when unconstrained.
    pub const fn enum_values(self) -> &'static [i64] {
        self.enum_values
    }

    /// Returns the inclusive numeric minimum when declared.
    pub const fn minimum(self) -> Option<f64> {
        self.minimum
    }

    /// Returns the inclusive numeric maximum when declared.
    pub const fn maximum(self) -> Option<f64> {
        self.maximum
    }
}

/// Describes one event exactly as declared by registry version `2.0.0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiagnosticEventDeclaration {
    name: &'static str,
    privacy_class: DiagnosticPrivacyClass,
    scope: DiagnosticScope,
    fields: &'static [DiagnosticFieldDeclaration],
}

impl DiagnosticEventDeclaration {
    /// Returns the stable registry event name.
    pub const fn name(self) -> &'static str {
        self.name
    }

    /// Returns the registry privacy classification.
    pub const fn privacy_class(self) -> DiagnosticPrivacyClass {
        self.privacy_class
    }

    /// Returns the correlation scope required for emission.
    pub const fn scope(self) -> DiagnosticScope {
        self.scope
    }

    /// Returns the fields declared for the event.
    pub const fn fields(self) -> &'static [DiagnosticFieldDeclaration] {
        self.fields
    }

    pub(crate) fn field_named(self, name: &str) -> Option<DiagnosticFieldDeclaration> {
        self.fields.iter().copied().find(|field| field.name == name)
    }
}

macro_rules! field {
    ($name:literal, $privacy:expr, boolean) => {
        DiagnosticFieldDeclaration {
            name: $name,
            privacy_class: $privacy,
            kind: DiagnosticValueKind::Boolean,
            enum_values: &[],
            minimum: None,
            maximum: None,
        }
    };
    ($name:literal, $privacy:expr, integer) => {
        DiagnosticFieldDeclaration {
            name: $name,
            privacy_class: $privacy,
            kind: DiagnosticValueKind::Integer,
            enum_values: &[],
            minimum: None,
            maximum: None,
        }
    };
    ($name:literal, $privacy:expr, integer, enum $values:expr) => {
        DiagnosticFieldDeclaration {
            name: $name,
            privacy_class: $privacy,
            kind: DiagnosticValueKind::Integer,
            enum_values: $values,
            minimum: None,
            maximum: None,
        }
    };
    ($name:literal, $privacy:expr, integer, minimum $minimum:expr) => {
        DiagnosticFieldDeclaration {
            name: $name,
            privacy_class: $privacy,
            kind: DiagnosticValueKind::Integer,
            enum_values: &[],
            minimum: Some($minimum),
            maximum: None,
        }
    };
    ($name:literal, $privacy:expr, integer, minimum $minimum:expr, maximum $maximum:expr) => {
        DiagnosticFieldDeclaration {
            name: $name,
            privacy_class: $privacy,
            kind: DiagnosticValueKind::Integer,
            enum_values: &[],
            minimum: Some($minimum),
            maximum: Some($maximum),
        }
    };
}

const OPERATIONAL: DiagnosticPrivacyClass = DiagnosticPrivacyClass::Operational;
const PRIVATE_REDACTED: DiagnosticPrivacyClass = DiagnosticPrivacyClass::PrivateRedacted;

const RUNTIME_LIFECYCLE_FIELDS: &[DiagnosticFieldDeclaration] = &[
    field!("state", OPERATIONAL, integer, enum &[1, 2, 3, 4]),
    field!("reason", OPERATIONAL, integer, enum &[0, 1, 2, 3, 4, 5]),
];
const VIEW_LIFECYCLE_FIELDS: &[DiagnosticFieldDeclaration] = &[
    field!("state", OPERATIONAL, integer, enum &[1, 2, 3, 4, 5]),
    field!("reason", OPERATIONAL, integer, enum &[0, 1, 2, 3, 4, 5]),
    field!("displayEpoch", OPERATIONAL, integer, minimum 0.0),
];
const FRAME_SCHEDULED_FIELDS: &[DiagnosticFieldDeclaration] = &[
    field!("displayEpoch", OPERATIONAL, integer, minimum 0.0),
    field!("targetNs", OPERATIONAL, integer, minimum 0.0),
    field!("coalescedInvalidations", OPERATIONAL, integer, minimum 1.0),
];
const FRAME_PRESENTED_FIELDS: &[DiagnosticFieldDeclaration] = &[
    field!("displayEpoch", OPERATIONAL, integer, minimum 0.0),
    field!("presentationNs", OPERATIONAL, integer, minimum 0.0),
    field!("status", OPERATIONAL, integer, enum &[1, 2, 3]),
];
const FRAME_MISSED_FIELDS: &[DiagnosticFieldDeclaration] = &[
    field!("displayEpoch", OPERATIONAL, integer, minimum 0.0),
    field!("targetNs", OPERATIONAL, integer, minimum 0.0),
    field!("reason", OPERATIONAL, integer, enum &[1, 2, 3, 4]),
];
const INPUT_REJECTED_FIELDS: &[DiagnosticFieldDeclaration] = &[
    field!("kind", PRIVATE_REDACTED, integer, enum &[1, 2, 3, 4]),
    field!("reason", PRIVATE_REDACTED, integer, enum &[1, 2, 3, 4, 5]),
    field!("payloadBytes", PRIVATE_REDACTED, integer, minimum 0.0),
];
const TEXT_TRANSACTION_FIELDS: &[DiagnosticFieldDeclaration] = &[
    field!("kind", PRIVATE_REDACTED, integer, enum &[1, 2, 3, 4]),
    field!("status", PRIVATE_REDACTED, integer, enum &[1, 2, 3, 4]),
    field!("inputUnits", PRIVATE_REDACTED, integer, minimum 0.0),
    field!("outputUnits", PRIVATE_REDACTED, integer, minimum 0.0),
];
const SEMANTICS_UPDATE_FIELDS: &[DiagnosticFieldDeclaration] = &[
    field!("nodeCount", PRIVATE_REDACTED, integer, minimum 0.0),
    field!("deletedCount", PRIVATE_REDACTED, integer, minimum 0.0),
    field!("status", PRIVATE_REDACTED, integer, enum &[1, 2, 3]),
];
const SEMANTICS_ACTION_FIELDS: &[DiagnosticFieldDeclaration] = &[
    field!("action", PRIVATE_REDACTED, integer, minimum 0.0),
    field!("status", PRIVATE_REDACTED, integer, enum &[1, 2, 3, 4]),
    field!("staleTarget", PRIVATE_REDACTED, boolean),
];
const ASSET_LIFECYCLE_FIELDS: &[DiagnosticFieldDeclaration] = &[
    field!("stage", PRIVATE_REDACTED, integer, enum &[1, 2, 3, 4]),
    field!("status", PRIVATE_REDACTED, integer, enum &[1, 2, 3, 4]),
    field!("encodedBytes", PRIVATE_REDACTED, integer, minimum 0.0),
    field!("decodedBytes", PRIVATE_REDACTED, integer, minimum 0.0),
];
const RECOVERY_TRANSITION_FIELDS: &[DiagnosticFieldDeclaration] = &[
    field!("fault", OPERATIONAL, integer, enum &[1, 2, 3, 4]),
    field!("attempt", OPERATIONAL, integer, minimum 1.0, maximum 3.0),
    field!("state", OPERATIONAL, integer, enum &[1, 2, 3, 4, 5]),
    field!("elapsedNs", OPERATIONAL, integer, minimum 0.0),
    field!("releasedBytes", OPERATIONAL, integer, minimum 0.0),
];
const BOUNDARY_FAILURE_FIELDS: &[DiagnosticFieldDeclaration] = &[
    field!("boundary", OPERATIONAL, integer, enum &[1, 2, 3, 4]),
    field!("code", OPERATIONAL, integer),
    field!("operation", OPERATIONAL, integer, minimum 0.0),
];
const DIAGNOSTICS_DROPPED_FIELDS: &[DiagnosticFieldDeclaration] = &[
    field!("reason", OPERATIONAL, integer, enum &[1, 2, 3]),
    field!("count", OPERATIONAL, integer, minimum 1.0),
];

/// Names and statically applies the thirteen events in diagnostic registry version `2.0.0`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DiagnosticEvent {
    /// Runtime lifecycle state transition.
    RuntimeLifecycle,
    /// View lifecycle state transition.
    ViewLifecycle,
    /// Frame scheduling event.
    FrameScheduled,
    /// Frame presentation result.
    FramePresented,
    /// Missed frame event.
    FrameMissed,
    /// Input rejection without input payload content.
    InputRejected,
    /// Text transaction metadata without text content.
    TextTransaction,
    /// Semantics tree update metadata without accessibility strings.
    SemanticsUpdate,
    /// Semantics action metadata without action payloads.
    SemanticsAction,
    /// Asset lifecycle metadata without user paths or asset content.
    AssetLifecycle,
    /// Recovery state transition metadata.
    RecoveryTransition,
    /// Trust-boundary failure metadata.
    BoundaryFailure,
    /// Aggregate diagnostic loss counter event.
    DiagnosticsDropped,
}

impl DiagnosticEvent {
    /// All registry events in stable schema order.
    pub const ALL: [Self; 13] = [
        Self::RuntimeLifecycle,
        Self::ViewLifecycle,
        Self::FrameScheduled,
        Self::FramePresented,
        Self::FrameMissed,
        Self::InputRejected,
        Self::TextTransaction,
        Self::SemanticsUpdate,
        Self::SemanticsAction,
        Self::AssetLifecycle,
        Self::RecoveryTransition,
        Self::BoundaryFailure,
        Self::DiagnosticsDropped,
    ];

    /// Parses one exact stable registry event name.
    ///
    /// # Errors
    ///
    /// Returns [`ContractViolation::UnknownEventName`] for every undeclared name.
    pub fn parse(name: &str) -> Result<Self, ContractViolation> {
        match name {
            "runtime.lifecycle" => Ok(Self::RuntimeLifecycle),
            "view.lifecycle" => Ok(Self::ViewLifecycle),
            "frame.scheduled" => Ok(Self::FrameScheduled),
            "frame.presented" => Ok(Self::FramePresented),
            "frame.missed" => Ok(Self::FrameMissed),
            "input.rejected" => Ok(Self::InputRejected),
            "text.transaction" => Ok(Self::TextTransaction),
            "semantics.update" => Ok(Self::SemanticsUpdate),
            "semantics.action" => Ok(Self::SemanticsAction),
            "asset.lifecycle" => Ok(Self::AssetLifecycle),
            "recovery.transition" => Ok(Self::RecoveryTransition),
            "boundary.failure" => Ok(Self::BoundaryFailure),
            "diagnostics.dropped" => Ok(Self::DiagnosticsDropped),
            _ => Err(ContractViolation::UnknownEventName),
        }
    }

    /// Returns the exact stable registry event name.
    pub const fn name(self) -> &'static str {
        self.declaration().name()
    }

    /// Returns the complete static registry declaration for this event.
    pub const fn declaration(self) -> DiagnosticEventDeclaration {
        match self {
            Self::RuntimeLifecycle => DiagnosticEventDeclaration {
                name: "runtime.lifecycle",
                privacy_class: OPERATIONAL,
                scope: DiagnosticScope::Runtime,
                fields: RUNTIME_LIFECYCLE_FIELDS,
            },
            Self::ViewLifecycle => DiagnosticEventDeclaration {
                name: "view.lifecycle",
                privacy_class: OPERATIONAL,
                scope: DiagnosticScope::View,
                fields: VIEW_LIFECYCLE_FIELDS,
            },
            Self::FrameScheduled => DiagnosticEventDeclaration {
                name: "frame.scheduled",
                privacy_class: OPERATIONAL,
                scope: DiagnosticScope::Frame,
                fields: FRAME_SCHEDULED_FIELDS,
            },
            Self::FramePresented => DiagnosticEventDeclaration {
                name: "frame.presented",
                privacy_class: OPERATIONAL,
                scope: DiagnosticScope::Frame,
                fields: FRAME_PRESENTED_FIELDS,
            },
            Self::FrameMissed => DiagnosticEventDeclaration {
                name: "frame.missed",
                privacy_class: OPERATIONAL,
                scope: DiagnosticScope::Frame,
                fields: FRAME_MISSED_FIELDS,
            },
            Self::InputRejected => DiagnosticEventDeclaration {
                name: "input.rejected",
                privacy_class: PRIVATE_REDACTED,
                scope: DiagnosticScope::View,
                fields: INPUT_REJECTED_FIELDS,
            },
            Self::TextTransaction => DiagnosticEventDeclaration {
                name: "text.transaction",
                privacy_class: PRIVATE_REDACTED,
                scope: DiagnosticScope::View,
                fields: TEXT_TRANSACTION_FIELDS,
            },
            Self::SemanticsUpdate => DiagnosticEventDeclaration {
                name: "semantics.update",
                privacy_class: PRIVATE_REDACTED,
                scope: DiagnosticScope::View,
                fields: SEMANTICS_UPDATE_FIELDS,
            },
            Self::SemanticsAction => DiagnosticEventDeclaration {
                name: "semantics.action",
                privacy_class: PRIVATE_REDACTED,
                scope: DiagnosticScope::View,
                fields: SEMANTICS_ACTION_FIELDS,
            },
            Self::AssetLifecycle => DiagnosticEventDeclaration {
                name: "asset.lifecycle",
                privacy_class: PRIVATE_REDACTED,
                scope: DiagnosticScope::Runtime,
                fields: ASSET_LIFECYCLE_FIELDS,
            },
            Self::RecoveryTransition => DiagnosticEventDeclaration {
                name: "recovery.transition",
                privacy_class: OPERATIONAL,
                scope: DiagnosticScope::View,
                fields: RECOVERY_TRANSITION_FIELDS,
            },
            Self::BoundaryFailure => DiagnosticEventDeclaration {
                name: "boundary.failure",
                privacy_class: OPERATIONAL,
                scope: DiagnosticScope::View,
                fields: BOUNDARY_FAILURE_FIELDS,
            },
            Self::DiagnosticsDropped => DiagnosticEventDeclaration {
                name: "diagnostics.dropped",
                privacy_class: OPERATIONAL,
                scope: DiagnosticScope::Runtime,
                fields: DIAGNOSTICS_DROPPED_FIELDS,
            },
        }
    }
}

/// A finite floating-point diagnostic number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FiniteDiagnosticNumber(f64);

impl FiniteDiagnosticNumber {
    /// Constructs a finite JSON number.
    ///
    /// # Errors
    ///
    /// Returns [`ContractViolation::NonFiniteNumber`] for NaN and positive or negative infinity.
    pub fn new(value: f64) -> Result<Self, ContractViolation> {
        if value.is_finite() {
            Ok(Self(value))
        } else {
            Err(ContractViolation::NonFiniteNumber)
        }
    }

    /// Returns the finite floating-point value.
    pub const fn value(self) -> f64 {
        self.0
    }
}

/// Stores the closed set of scalar values admitted by diagnostic schema version `3.0.0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DiagnosticValue {
    /// A boolean diagnostic value.
    Boolean(bool),
    /// A signed integer diagnostic value.
    Integer(i64),
    /// A finite floating-point diagnostic value.
    Number(FiniteDiagnosticNumber),
}

impl DiagnosticValue {
    /// Returns the registry kind represented by this value.
    pub const fn kind(self) -> DiagnosticValueKind {
        match self {
            Self::Boolean(_) => DiagnosticValueKind::Boolean,
            Self::Integer(_) => DiagnosticValueKind::Integer,
            Self::Number(_) => DiagnosticValueKind::Number,
        }
    }

    pub(crate) fn numeric_value(self) -> Option<f64> {
        match self {
            Self::Boolean(_) => None,
            Self::Integer(value) => Some(value as f64),
            Self::Number(value) => Some(value.value()),
        }
    }
}

impl From<bool> for DiagnosticValue {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}

impl From<i64> for DiagnosticValue {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}

impl From<FiniteDiagnosticNumber> for DiagnosticValue {
    fn from(value: FiniteDiagnosticNumber) -> Self {
        Self::Number(value)
    }
}

pub(crate) fn validate_field_value(
    declaration: DiagnosticFieldDeclaration,
    value: DiagnosticValue,
) -> Result<(), ContractViolation> {
    if value.kind() != declaration.kind() {
        return Err(ContractViolation::WrongValueKind);
    }
    if let DiagnosticValue::Integer(integer) = value
        && !declaration.enum_values().is_empty()
        && !declaration.enum_values().contains(&integer)
    {
        return Err(ContractViolation::EnumViolation);
    }
    if let Some(number) = value.numeric_value() {
        if let Some(minimum) = declaration.minimum()
            && number < minimum
        {
            return Err(ContractViolation::MinimumViolation);
        }
        if let Some(maximum) = declaration.maximum()
            && number > maximum
        {
            return Err(ContractViolation::MaximumViolation);
        }
    }
    Ok(())
}
