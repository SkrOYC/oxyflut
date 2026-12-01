use crate::support::json::{JsonValue, parse_json};
use crate::support::{TestFailure, TestResult};
use oxyflut_diagnostics::{
    DiagnosticEvent, DiagnosticPrivacyClass, DiagnosticValueKind, MAX_DIAGNOSTIC_FIELDS,
};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const SCHEMA_EVENT_NAMES: [&str; 13] = [
    "runtime.lifecycle",
    "view.lifecycle",
    "frame.scheduled",
    "frame.presented",
    "frame.missed",
    "input.rejected",
    "text.transaction",
    "semantics.update",
    "semantics.action",
    "asset.lifecycle",
    "recovery.transition",
    "boundary.failure",
    "diagnostics.dropped",
];

const AUTHORITATIVE_SCHEMA: &str =
    include_str!("../../../../qualification/data-models/diagnostic-event.schema.json");
const AUTHORITATIVE_REGISTRY: &str =
    include_str!("../../../../qualification/contracts/diagnostic-event-registry.json");

pub(crate) fn validate_schema_record(json: &str) -> TestResult<JsonValue> {
    let parsed = parse_json(json)?;
    let root = object_value(&parsed, "diagnostic record root")?;
    for required in [
        "schemaVersion",
        "registryVersion",
        "name",
        "monotonicNs",
        "runtimeId",
        "fields",
    ] {
        required_value(root, required)?;
    }
    for key in root.keys() {
        if !matches!(
            key.as_str(),
            "schemaVersion"
                | "registryVersion"
                | "name"
                | "monotonicNs"
                | "runtimeId"
                | "viewId"
                | "frameId"
                | "fields"
        ) {
            return Err(TestFailure::new(format!(
                "diagnostic record contains additional key {key}"
            )));
        }
    }
    expect_string(
        required_value(root, "schemaVersion")?,
        "3.0.0",
        "schemaVersion",
    )?;
    expect_string(
        required_value(root, "registryVersion")?,
        "2.0.0",
        "registryVersion",
    )?;
    let name = required_value(root, "name")?
        .as_string()
        .ok_or_else(|| TestFailure::new("diagnostic event name is not a string"))?;
    if !SCHEMA_EVENT_NAMES.contains(&name) {
        return Err(TestFailure::new(
            "diagnostic event name is outside the schema enum",
        ));
    }
    let monotonic = required_value(root, "monotonicNs")?
        .as_integer()
        .ok_or_else(|| TestFailure::new("monotonicNs is not an integer"))?;
    if monotonic < 0 {
        return Err(TestFailure::new("monotonicNs is negative"));
    }
    validate_scoped_id_text(required_value(root, "runtimeId")?, "runtimeId")?;
    if let Some(view_id) = root.get("viewId") {
        validate_scoped_id_text(view_id, "viewId")?;
    }
    if let Some(frame_id) = root.get("frameId") {
        validate_scoped_id_text(frame_id, "frameId")?;
    }
    let fields = object_value(required_value(root, "fields")?, "fields")?;
    if fields.len() > MAX_DIAGNOSTIC_FIELDS {
        return Err(TestFailure::new("fields exceeds the schema property bound"));
    }
    for (field_name, classified) in fields {
        let classified = object_value(classified, "classified field value")?;
        if classified.len() != 1 || !classified.contains_key("value") {
            return Err(TestFailure::new(format!(
                "field {field_name} is not exactly one classified value object"
            )));
        }
        match required_value(classified, "value")? {
            JsonValue::Boolean(_) | JsonValue::Integer(_) | JsonValue::Number(_) => {}
            JsonValue::Null | JsonValue::String(_) | JsonValue::Array(_) | JsonValue::Object(_) => {
                return Err(TestFailure::new(format!(
                    "field {field_name} carries a non-scalar or absent value"
                )));
            }
        }
    }
    Ok(parsed)
}

pub(crate) fn validate_authoritative_schema_contract() -> TestResult {
    let parsed = parse_json(AUTHORITATIVE_SCHEMA)?;
    let root = object_value(&parsed, "authoritative schema root")?;
    let required = required_value(root, "required")?
        .as_array()
        .ok_or_else(|| TestFailure::new("schema required is not an array"))?;
    expect_string_array(
        required,
        &[
            "schemaVersion",
            "registryVersion",
            "name",
            "monotonicNs",
            "runtimeId",
            "fields",
        ],
        "schema required",
    )?;
    let properties = object_value(required_value(root, "properties")?, "schema properties")?;
    expect_string(
        required_value(
            object_value(
                required_value(properties, "schemaVersion")?,
                "schemaVersion",
            )?,
            "const",
        )?,
        "3.0.0",
        "authoritative schemaVersion const",
    )?;
    expect_string(
        required_value(
            object_value(
                required_value(properties, "registryVersion")?,
                "registryVersion",
            )?,
            "const",
        )?,
        "2.0.0",
        "authoritative registryVersion const",
    )?;
    let event_enum = required_value(
        object_value(required_value(properties, "name")?, "name property")?,
        "enum",
    )?
    .as_array()
    .ok_or_else(|| TestFailure::new("schema event enum is not an array"))?;
    expect_string_array(event_enum, &SCHEMA_EVENT_NAMES, "schema event enum")?;
    let fields = object_value(required_value(properties, "fields")?, "fields property")?;
    let maximum = required_value(fields, "maxProperties")?
        .as_integer()
        .ok_or_else(|| TestFailure::new("maxProperties is not an integer"))?;
    if maximum
        != i128::try_from(MAX_DIAGNOSTIC_FIELDS)
            .map_err(|_| TestFailure::new("test field maximum cannot be represented"))?
    {
        return Err(TestFailure::new("schema maxProperties is not 32"));
    }
    let definitions = object_value(required_value(root, "$defs")?, "schema definitions")?;
    let scoped_id = object_value(required_value(definitions, "scopedId")?, "scopedId")?;
    expect_string(
        required_value(scoped_id, "pattern")?,
        "^[0-9a-f]{16}:[0-9a-f]{16}$",
        "authoritative scoped identifier pattern",
    )?;
    Ok(())
}

pub(crate) fn validate_embedded_registry_matches_authoritative() -> TestResult {
    let parsed = parse_json(AUTHORITATIVE_REGISTRY)?;
    let root = object_value(&parsed, "authoritative registry root")?;
    expect_string(
        required_value(root, "schemaVersion")?,
        "2.0.0",
        "registry schemaVersion",
    )?;
    let events = object_value(required_value(root, "events")?, "registry events")?;
    if events.len() != SCHEMA_EVENT_NAMES.len() {
        return Err(TestFailure::new(
            "authoritative registry event count is not thirteen",
        ));
    }
    for key in events.keys() {
        if !SCHEMA_EVENT_NAMES.contains(&key.as_str()) {
            return Err(TestFailure::new(format!(
                "authoritative registry contains undeclared event {key}"
            )));
        }
    }
    let mut implementation_names = BTreeSet::new();
    for event in DiagnosticEvent::ALL {
        assert_event_enum_is_closed(event);
        let declaration = event.declaration();
        if !SCHEMA_EVENT_NAMES.contains(&declaration.name()) {
            return Err(TestFailure::new(
                "implementation event is outside the schema enum",
            ));
        }
        if !implementation_names.insert(declaration.name()) {
            return Err(TestFailure::new(
                "implementation event names contain a duplicate",
            ));
        }
        if DiagnosticEvent::parse(declaration.name())? != event {
            return Err(TestFailure::new("event parser round trip mismatch"));
        }
        let event_value = events.get(declaration.name()).ok_or_else(|| {
            TestFailure::new("authoritative registry is missing an implementation event")
        })?;
        let event_object = object_value(event_value, "registry event")?;
        expect_exact_keys(event_object, &["privacyClass", "fields"], "registry event")?;
        expect_string(
            required_value(event_object, "privacyClass")?,
            declaration.privacy_class().as_str(),
            "event privacyClass",
        )?;
        let authoritative_fields = object_value(
            required_value(event_object, "fields")?,
            "registry event fields",
        )?;
        if authoritative_fields.len() != declaration.fields().len() {
            return Err(TestFailure::new(format!(
                "field count mismatch for {}",
                declaration.name()
            )));
        }
        for field in declaration.fields() {
            let field_object = object_value(
                authoritative_fields.get(field.name()).ok_or_else(|| {
                    TestFailure::new(format!(
                        "authoritative registry missing {}.{}",
                        declaration.name(),
                        field.name()
                    ))
                })?,
                "registry field",
            )?;
            validate_registry_field(field_object, *field)?;
        }
    }
    if implementation_names.len() != SCHEMA_EVENT_NAMES.len() {
        return Err(TestFailure::new(
            "implementation registry does not expose thirteen events",
        ));
    }
    Ok(())
}

pub(crate) fn assert_positions_increasing(json: &str, needles: &[&str]) -> TestResult {
    let mut cursor = 0_usize;
    for needle in needles {
        let remaining = json
            .get(cursor..)
            .ok_or_else(|| TestFailure::new("invalid JSON cursor boundary"))?;
        let found = remaining.find(needle).ok_or_else(|| {
            TestFailure::new(format!(
                "ordered key {needle} is absent from encoded record"
            ))
        })?;
        cursor += found + needle.len();
    }
    Ok(())
}

pub(crate) fn scoped_parts(input: &str) -> Option<(u64, u64)> {
    let bytes = input.as_bytes();
    if bytes.len() != 33 || bytes.get(16) != Some(&b':') {
        return None;
    }
    let first = scoped_hex_value(&bytes[0..16])?;
    let second = scoped_hex_value(&bytes[17..33])?;
    Some((first, second))
}

fn assert_event_enum_is_closed(event: DiagnosticEvent) {
    match event {
        DiagnosticEvent::RuntimeLifecycle => {}
        DiagnosticEvent::ViewLifecycle => {}
        DiagnosticEvent::FrameScheduled => {}
        DiagnosticEvent::FramePresented => {}
        DiagnosticEvent::FrameMissed => {}
        DiagnosticEvent::InputRejected => {}
        DiagnosticEvent::TextTransaction => {}
        DiagnosticEvent::SemanticsUpdate => {}
        DiagnosticEvent::SemanticsAction => {}
        DiagnosticEvent::AssetLifecycle => {}
        DiagnosticEvent::RecoveryTransition => {}
        DiagnosticEvent::BoundaryFailure => {}
        DiagnosticEvent::DiagnosticsDropped => {}
    }
}

fn validate_registry_field(
    field_object: &BTreeMap<String, JsonValue>,
    declaration: oxyflut_diagnostics::DiagnosticFieldDeclaration,
) -> TestResult {
    for key in field_object.keys() {
        if !matches!(
            key.as_str(),
            "privacyClass" | "kind" | "enumValues" | "minimum" | "maximum"
        ) {
            return Err(TestFailure::new(format!(
                "registry field {} contains additional key {key}",
                declaration.name()
            )));
        }
    }
    expect_string(
        required_value(field_object, "privacyClass")?,
        declaration.privacy_class().as_str(),
        "field privacyClass",
    )?;
    expect_string(
        required_value(field_object, "kind")?,
        declaration.kind().as_str(),
        "field kind",
    )?;
    if declaration.enum_values().is_empty() {
        if field_object.contains_key("enumValues") {
            return Err(TestFailure::new(
                "unexpected enumValues in authoritative field",
            ));
        }
    } else {
        let authoritative = required_value(field_object, "enumValues")?
            .as_array()
            .ok_or_else(|| TestFailure::new("enumValues is not an array"))?;
        if authoritative.len() != declaration.enum_values().len() {
            return Err(TestFailure::new("enumValues length mismatch"));
        }
        for (authoritative_value, implementation_value) in
            authoritative.iter().zip(declaration.enum_values().iter())
        {
            if json_i64(authoritative_value)? != *implementation_value {
                return Err(TestFailure::new("enumValues content mismatch"));
            }
        }
    }
    validate_optional_bound(field_object, "minimum", declaration.minimum())?;
    validate_optional_bound(field_object, "maximum", declaration.maximum())?;
    if declaration.privacy_class() == DiagnosticPrivacyClass::PrivateRedacted
        && !matches!(
            declaration.kind(),
            DiagnosticValueKind::Boolean
                | DiagnosticValueKind::Integer
                | DiagnosticValueKind::Number
        )
    {
        return Err(TestFailure::new(
            "private-redacted value kind is not scalar",
        ));
    }
    Ok(())
}

fn validate_optional_bound(
    field_object: &BTreeMap<String, JsonValue>,
    key: &str,
    implementation: Option<f64>,
) -> TestResult {
    match (implementation, field_object.get(key)) {
        (Some(expected), Some(actual)) => {
            let actual = actual
                .as_numeric()
                .ok_or_else(|| TestFailure::new("registry bound is not numeric"))?;
            if actual != expected {
                return Err(TestFailure::new("registry numeric bound mismatch"));
            }
        }
        (Some(_), None) => return Err(TestFailure::new("authoritative registry missing bound")),
        (None, Some(_)) => return Err(TestFailure::new("authoritative registry has extra bound")),
        (None, None) => {}
    }
    Ok(())
}

fn validate_scoped_id_text(value: &JsonValue, key: &str) -> TestResult {
    let text = value
        .as_string()
        .ok_or_else(|| TestFailure::new(format!("{key} is not a string")))?;
    if scoped_parts(text).is_none() {
        return Err(TestFailure::new(format!(
            "{key} does not match the scoped identifier pattern"
        )));
    }
    Ok(())
}

fn scoped_hex_value(bytes: &[u8]) -> Option<u64> {
    let mut value = 0_u64;
    for byte in bytes {
        let digit = match byte {
            b'0'..=b'9' => u64::from(byte - b'0'),
            b'a'..=b'f' => u64::from(byte - b'a') + 10,
            _ => return None,
        };
        value = value.checked_mul(16)?.checked_add(digit)?;
    }
    Some(value)
}

fn object_value<'a>(
    value: &'a JsonValue,
    label: &str,
) -> TestResult<&'a BTreeMap<String, JsonValue>> {
    value
        .as_object()
        .ok_or_else(|| TestFailure::new(format!("{label} is not an object")))
}

fn required_value<'a>(
    object: &'a BTreeMap<String, JsonValue>,
    key: &str,
) -> TestResult<&'a JsonValue> {
    object
        .get(key)
        .ok_or_else(|| TestFailure::new(format!("required key {key} is absent")))
}

fn expect_string(value: &JsonValue, expected: &str, label: &str) -> TestResult {
    let actual = value
        .as_string()
        .ok_or_else(|| TestFailure::new(format!("{label} is not a string")))?;
    if actual == expected {
        Ok(())
    } else {
        Err(TestFailure::new(format!(
            "{label} is {actual}, expected {expected}"
        )))
    }
}

fn expect_string_array(actual: &[JsonValue], expected: &[&str], label: &str) -> TestResult {
    if actual.len() != expected.len() {
        return Err(TestFailure::new(format!("{label} length mismatch")));
    }
    for (actual_value, expected_value) in actual.iter().zip(expected.iter()) {
        expect_string(actual_value, expected_value, label)?;
    }
    Ok(())
}

fn expect_exact_keys(
    object: &BTreeMap<String, JsonValue>,
    expected: &[&str],
    label: &str,
) -> TestResult {
    if object.len() != expected.len() {
        return Err(TestFailure::new(format!("{label} key count mismatch")));
    }
    for key in object.keys() {
        if !expected.contains(&key.as_str()) {
            return Err(TestFailure::new(format!(
                "{label} contains additional key {key}"
            )));
        }
    }
    for key in expected {
        if !object.contains_key(*key) {
            return Err(TestFailure::new(format!("{label} missing key {key}")));
        }
    }
    Ok(())
}

fn json_i64(value: &JsonValue) -> TestResult<i64> {
    let integer = value
        .as_integer()
        .ok_or_else(|| TestFailure::new("registry value is not an integer"))?;
    i64::try_from(integer).map_err(|_| TestFailure::new("registry integer exceeds i64"))
}
