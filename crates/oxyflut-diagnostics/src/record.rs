use crate::correlation::CorrelationStamp;
use crate::error::ContractViolation;
use crate::registry::{
    DIAGNOSTIC_REGISTRY_VERSION, DIAGNOSTIC_SCHEMA_VERSION, DiagnosticEvent, DiagnosticValue,
    MAX_DIAGNOSTIC_FIELDS, validate_field_value,
};
use std::collections::BTreeMap;

/// Builds one schema-versioned diagnostic record under registry version `2.0.0`.
#[derive(Clone, Debug)]
pub struct DiagnosticRecordBuilder {
    event: DiagnosticEvent,
    fields: BTreeMap<String, DiagnosticValue>,
}

impl DiagnosticRecordBuilder {
    /// Creates a builder for one strongly typed registry event.
    pub fn new(event: DiagnosticEvent) -> Self {
        Self {
            event,
            fields: BTreeMap::new(),
        }
    }

    /// Creates a builder from boundary-supplied schema, registry, and event names.
    ///
    /// # Errors
    ///
    /// Fails closed for unsupported versions and unknown event names.
    pub fn with_versions(
        schema_version: &str,
        registry_version: &str,
        event_name: &str,
    ) -> Result<Self, ContractViolation> {
        if schema_version != DIAGNOSTIC_SCHEMA_VERSION {
            return Err(ContractViolation::UnsupportedSchemaVersion);
        }
        if registry_version != DIAGNOSTIC_REGISTRY_VERSION {
            return Err(ContractViolation::UnsupportedRegistryVersion);
        }
        Ok(Self::new(DiagnosticEvent::parse(event_name)?))
    }

    /// Inserts one registry-declared field after kind, enum, and bound validation.
    ///
    /// # Errors
    ///
    /// Fails closed for undeclared, duplicate, wrongly typed, out-of-range, or oversized fields.
    pub fn insert_field(
        &mut self,
        name: &str,
        value: DiagnosticValue,
    ) -> Result<(), ContractViolation> {
        let declaration = self
            .event
            .declaration()
            .field_named(name)
            .ok_or(ContractViolation::UndeclaredField)?;
        validate_field_value(declaration, value)?;
        if self.fields.contains_key(name) {
            return Err(ContractViolation::DuplicateField);
        }
        if self.fields.len() >= MAX_DIAGNOSTIC_FIELDS {
            return Err(ContractViolation::TooManyFields);
        }
        self.fields.insert(name.to_owned(), value);
        Ok(())
    }

    /// Returns the event selected for this record.
    pub const fn event(&self) -> DiagnosticEvent {
        self.event
    }

    /// Returns the number of validated fields currently present.
    pub fn field_count(&self) -> usize {
        self.fields.len()
    }

    /// Encodes the record using a validated correlation stamp.
    ///
    /// # Errors
    ///
    /// Returns an error if the stamp was produced for a different event scope or if revalidation fails.
    pub fn build(self, stamp: CorrelationStamp) -> Result<DiagnosticRecord, ContractViolation> {
        if stamp.scope() != self.event.declaration().scope() {
            return Err(ContractViolation::MismatchedCorrelationScope);
        }
        if self.fields.len() > MAX_DIAGNOSTIC_FIELDS {
            return Err(ContractViolation::TooManyFields);
        }
        for (name, value) in &self.fields {
            let declaration = self
                .event
                .declaration()
                .field_named(name)
                .ok_or(ContractViolation::UndeclaredField)?;
            validate_field_value(declaration, *value)?;
        }
        Ok(DiagnosticRecord {
            json: encode_record(self.event, stamp, &self.fields),
        })
    }
}

/// One deterministic UTF-8 JSON diagnostic record conforming to schema version `3.0.0`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiagnosticRecord {
    json: String,
}

impl DiagnosticRecord {
    /// Returns the encoded JSON text.
    pub fn as_str(&self) -> &str {
        &self.json
    }

    /// Returns the encoded UTF-8 JSON bytes suitable for [`crate::LocalDiagnosticSink::try_emit`].
    pub fn as_bytes(&self) -> &[u8] {
        self.json.as_bytes()
    }
}

fn encode_record(
    event: DiagnosticEvent,
    stamp: CorrelationStamp,
    fields: &BTreeMap<String, DiagnosticValue>,
) -> String {
    let mut output = String::with_capacity(512 + fields.len() * 64);
    output.push('{');
    push_json_key(&mut output, "schemaVersion");
    push_json_string(&mut output, DIAGNOSTIC_SCHEMA_VERSION);
    output.push(',');
    push_json_key(&mut output, "registryVersion");
    push_json_string(&mut output, DIAGNOSTIC_REGISTRY_VERSION);
    output.push(',');
    push_json_key(&mut output, "name");
    push_json_string(&mut output, event.name());
    output.push(',');
    push_json_key(&mut output, "monotonicNs");
    output.push_str(&stamp.monotonic_ns().to_string());
    output.push(',');
    push_json_key(&mut output, "runtimeId");
    push_json_string(&mut output, &stamp.runtime_id().to_string());
    if let Some(view_id) = stamp.view_id() {
        output.push(',');
        push_json_key(&mut output, "viewId");
        push_json_string(&mut output, &view_id.to_string());
    }
    if let Some(frame_id) = stamp.frame_id() {
        output.push(',');
        push_json_key(&mut output, "frameId");
        push_json_string(&mut output, &frame_id.to_string());
    }
    output.push(',');
    push_json_key(&mut output, "fields");
    output.push('{');
    for (index, (name, value)) in fields.iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        push_json_key(&mut output, name);
        output.push('{');
        push_json_key(&mut output, "value");
        push_value(&mut output, *value);
        output.push('}');
    }
    output.push('}');
    output.push('}');
    output
}

fn push_json_key(output: &mut String, key: &str) {
    push_json_string(output, key);
    output.push(':');
}

fn push_json_string(output: &mut String, input: &str) {
    output.push('"');
    for character in input.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0c}' => output.push_str("\\f"),
            character if character <= '\u{1f}' => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }
    output.push('"');
}

fn push_value(output: &mut String, value: DiagnosticValue) {
    match value {
        DiagnosticValue::Boolean(true) => output.push_str("true"),
        DiagnosticValue::Boolean(false) => output.push_str("false"),
        DiagnosticValue::Integer(value) => output.push_str(&value.to_string()),
        DiagnosticValue::Number(value) => output.push_str(&format!("{:?}", value.value())),
    }
}
