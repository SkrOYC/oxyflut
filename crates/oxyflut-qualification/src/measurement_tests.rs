use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use crate::constitution::load_constraint_meters;
use crate::hash::hash_file;
use crate::identifiers::{CandidateId, ConstraintId, EnvironmentId, RepositoryPath};
use crate::schema::SchemaRegistry;

use super::{
    ComparisonStatistic, EvidenceBinding, MeasurementError, RawExclusionReason, RawSample,
    RawSampleInput, TemplateParameters, compute_comparison_bounds, generate_templates,
};

const LOCK_PATH: &str = "qualification/contracts/qualification-lock.json";
const LOG_PATH: &str = "qualification/fixtures/measurements/harness/perf-001-launch-1.log";
const LOG2_PATH: &str = "qualification/fixtures/measurements/harness/perf-001-launch-2.log";
const SAMPLE_VALIDITY_PATH: &str = "qualification/fixtures/sample-validity/complete.synthetic.json";
const RAW_MEASUREMENT_PATH: &str = "qualification/fixtures/measurements/complete.synthetic.json";

#[test]
fn templates_bind_one_identity_and_preserve_all_valid_observations() -> Result<(), Box<dyn Error>> {
    let root = workspace_root()?;
    let templates = generate_templates(
        &root.join(LOCK_PATH),
        TemplateParameters::new(
            ConstraintId::parse("CON-PERF-001")?,
            EnvironmentId::Macos,
            CandidateId::Focused,
            "synthetic-meter-v1".to_owned(),
        )?,
    )?;
    let log = EvidenceBinding::new(
        RepositoryPath::parse(LOG_PATH)?,
        hash_file(&root.join(LOG_PATH))?,
    );
    let log2 = EvidenceBinding::new(
        RepositoryPath::parse(LOG2_PATH)?,
        hash_file(&root.join(LOG2_PATH))?,
    );
    let raw = templates.raw_measurement().build(vec![
        raw_sample(1, 1, 100, 1.0, log.clone())?,
        raw_sample(1, 2, 200, 2.0, log.clone())?,
        raw_sample(1, 3, 300, 100.0, log)?,
        raw_sample(2, 1, 400, 3.0, log2.clone())?,
        raw_sample(2, 2, 500, 4.0, log2.clone())?,
        raw_sample(2, 3, 600, 200.0, log2.clone())?,
        RawSample::new(RawSampleInput {
            constraint_id: ConstraintId::parse("CON-PERF-001")?,
            launch: 2,
            ordinal: 4,
            monotonic_ns: 700,
            value: 0.0,
            unit: "ms".to_owned(),
            valid: false,
            exclusion_reason: Some(RawExclusionReason::UnrelatedOperatingSystemInterruption),
            harness_log: log2,
        })?,
    ])?;
    raw.validate(&root, hash_file(&root.join(LOCK_PATH))?)?;
    let fixture =
        serde_json::from_slice::<serde_json::Value>(&fs::read(root.join(RAW_MEASUREMENT_PATH))?)?;
    assert_eq!(raw.to_value()?, fixture);
    let bounds = compute_comparison_bounds(&raw, templates.sample_validity())?;

    assert_eq!(bounds.len(), 3);
    assert_eq!(bounds[0].statistic(), ComparisonStatistic::NearestRank);
    assert_eq!(bounds[0].launch(), Some(1));
    assert_eq!(bounds[0].value(), 100.0);
    assert_eq!(bounds[0].valid_observation_count(), 6);
    assert_eq!(bounds[1].launch(), Some(2));
    assert_eq!(bounds[1].value(), 200.0);
    assert_eq!(bounds[2].statistic(), ComparisonStatistic::MaximumBound);
    assert_eq!(bounds[2].value(), 200.0);
    assert_eq!(bounds[2].valid_observation_count(), 6);
    assert_eq!(raw.lock_digest(), templates.sample_validity().lock_digest());
    assert_eq!(
        raw.meter_version(),
        templates.sample_validity().meter_version()
    );
    Ok(())
}

#[test]
fn template_serializations_omit_absent_conditional_fields_and_validate_their_schemas()
-> Result<(), Box<dyn Error>> {
    let root = workspace_root()?;
    let templates = generate_templates(
        &root.join(LOCK_PATH),
        TemplateParameters::new(
            ConstraintId::parse("CON-PERF-001")?,
            EnvironmentId::Macos,
            CandidateId::Focused,
            "synthetic-meter-v1".to_owned(),
        )?,
    )?;
    let log = EvidenceBinding::new(
        RepositoryPath::parse(LOG_PATH)?,
        hash_file(&root.join(LOG_PATH))?,
    );
    let raw = templates
        .raw_measurement()
        .build(vec![raw_sample(1, 1, 1, 1.0, log)?])?;
    let registry = SchemaRegistry::from_directories(&[
        root.join("qualification/data-models"),
        root.join("qualification/schemas"),
    ])?;

    let raw_value = raw.to_value()?;
    registry.validate(super::RAW_MEASUREMENT_SCHEMA, &raw_value)?;
    assert_eq!(
        raw_value.get("$schema").and_then(serde_json::Value::as_str),
        Some(super::RAW_MEASUREMENT_SCHEMA)
    );
    assert_eq!(
        raw_value
            .get("schemaVersion")
            .and_then(serde_json::Value::as_str),
        Some("2.1.0")
    );
    assert!(raw_value.pointer("/samples/0/exclusionReason").is_none());

    let sample_validity_value = templates.sample_validity().to_value()?;
    registry.validate(super::SAMPLE_VALIDITY_SCHEMA, &sample_validity_value)?;
    assert!(
        sample_validity_value
            .pointer("/rules/1/percentile")
            .is_none()
    );
    Ok(())
}

#[test]
fn raw_v2_preserves_historical_records_and_rejects_wrong_schema_identity()
-> Result<(), Box<dyn Error>> {
    let root = workspace_root()?;
    let lock_digest = hash_file(&root.join(LOCK_PATH))?;
    let registry = SchemaRegistry::from_directories(&[
        root.join("qualification/data-models"),
        root.join("qualification/schemas"),
    ])?;
    let fixture =
        serde_json::from_slice::<serde_json::Value>(&fs::read(root.join(RAW_MEASUREMENT_PATH))?)?;

    let mut historical = fixture.clone();
    historical
        .as_object_mut()
        .ok_or("raw fixture must be an object")?
        .remove("$schema");
    *historical
        .pointer_mut("/schemaVersion")
        .ok_or("raw fixture must declare schemaVersion")? =
        serde_json::Value::String("2.0.0".to_owned());
    registry.validate(super::RAW_MEASUREMENT_SCHEMA, &historical)?;
    let historical_record = super::RawMeasurement::parse_value(historical.clone())?;
    historical_record.validate(&root, lock_digest)?;

    let round_tripped = historical_record.to_value()?;
    assert_eq!(round_tripped, historical);
    assert!(round_tripped.get("$schema").is_none());

    for invalid in [
        serde_json::Value::Null,
        serde_json::json!(2),
        serde_json::json!(false),
        serde_json::json!({}),
        serde_json::json!([]),
    ] {
        let mut historical = historical.clone();
        historical
            .as_object_mut()
            .ok_or("raw fixture must be an object")?
            .insert("$schema".to_owned(), invalid);
        assert!(
            registry
                .validate(super::RAW_MEASUREMENT_SCHEMA, &historical)
                .is_err()
        );
        assert!(serde_json::from_value::<super::RawMeasurement>(historical.clone()).is_err());
        assert!(matches!(
            super::RawMeasurement::parse_value(historical),
            Err(MeasurementError::Json(_))
        ));
    }

    let mut declared_historical = historical.clone();
    declared_historical
        .as_object_mut()
        .ok_or("raw fixture must be an object")?
        .insert(
            "$schema".to_owned(),
            serde_json::Value::String(super::RAW_MEASUREMENT_SCHEMA.to_owned()),
        );
    registry.validate(super::RAW_MEASUREMENT_SCHEMA, &declared_historical)?;
    let declared_record = super::RawMeasurement::parse_value(declared_historical)?;
    declared_record.validate(&root, lock_digest)?;
    assert_eq!(
        declared_record
            .to_value()?
            .get("$schema")
            .and_then(serde_json::Value::as_str),
        Some(super::RAW_MEASUREMENT_SCHEMA)
    );

    let mut wrong_identity = fixture.clone();
    *wrong_identity
        .as_object_mut()
        .ok_or("raw fixture must be an object")?
        .entry("$schema")
        .or_insert(serde_json::Value::Null) =
        serde_json::Value::String("urn:oxyflut:schema:raw-measurement:1".to_owned());
    assert!(
        registry
            .validate(super::RAW_MEASUREMENT_SCHEMA, &wrong_identity)
            .is_err()
    );
    assert!(matches!(
        super::RawMeasurement::parse_value(wrong_identity),
        Err(MeasurementError::RawSchema)
    ));

    let mut undeclared_current = fixture;
    undeclared_current
        .as_object_mut()
        .ok_or("raw fixture must be an object")?
        .remove("$schema");
    assert!(
        registry
            .validate(super::RAW_MEASUREMENT_SCHEMA, &undeclared_current)
            .is_err()
    );
    assert!(matches!(
        super::RawMeasurement::parse_value(undeclared_current),
        Err(MeasurementError::RawSchema)
    ));
    Ok(())
}

#[test]
fn prd_meter_table_matches_the_constraints_document() -> Result<(), Box<dyn Error>> {
    let root = workspace_root()?;
    let source = parse_prd_meter_rules(&root)?;
    let table_rules = super::PRD_METER_TABLE
        .iter()
        .map(|rule| DocumentMeterRule {
            constraint_id: rule.constraint_id.to_owned(),
            statistic: rule.statistic,
            percentile: rule.percentile,
            unit: rule.unit.to_owned(),
        })
        .collect::<BTreeSet<_>>();

    assert_eq!(table_rules, source.comparison_rules);
    assert_eq!(
        source.non_scalar_meters,
        BTreeSet::from(["CON-DIA-001".to_owned()])
    );
    Ok(())
}

#[test]
fn prd_meter_parser_recognizes_percentile_and_maximum_phrasing_and_rejects_unknown_rows()
-> Result<(), Box<dyn Error>> {
    let recognized = parse_prd_meter_row(
        "CON-PERF-001",
        "Maximum of nearest-rank p99 percentile observations.",
        "At most 2.0 ms.",
    )?;
    let ParsedMeterRow::Comparison(recognized) = recognized else {
        return Err("recognized row must produce comparison rules".into());
    };
    assert_eq!(recognized.len(), 2);

    let unrecognized = parse_prd_meter_row(
        "CON-PERF-001",
        "Maximum of nearest-rank observations.",
        "At most 2.0 ms.",
    );
    assert!(unrecognized.is_err());
    Ok(())
}

#[test]
fn sample_validity_rules_require_the_complete_prd_meter_rule_set() -> Result<(), Box<dyn Error>> {
    let root = workspace_root()?;
    let complete =
        serde_json::from_slice::<serde_json::Value>(&fs::read(root.join(SAMPLE_VALIDITY_PATH))?)?;
    let lock_digest = hash_file(&root.join(LOCK_PATH))?;
    super::SampleValidityRecord::parse_value(complete.clone())?.validate(lock_digest)?;

    let mut unstated_percentile = complete.clone();
    *unstated_percentile
        .pointer_mut("/rules/0/percentile")
        .ok_or("nearest-rank rule must declare a percentile")? = serde_json::Value::from(98);
    assert!(matches!(
        super::SampleValidityRecord::parse_value(unstated_percentile)?.validate(lock_digest),
        Err(MeasurementError::ComparisonRule)
    ));

    let mut wrong_unit = complete.clone();
    *wrong_unit
        .pointer_mut("/rules/0/unit")
        .ok_or("nearest-rank rule must declare a unit")? =
        serde_json::Value::String("us".to_owned());
    assert!(matches!(
        super::SampleValidityRecord::parse_value(wrong_unit)?.validate(lock_digest),
        Err(MeasurementError::ComparisonRule)
    ));

    let mut omitted_rule = complete.clone();
    omitted_rule
        .get_mut("rules")
        .and_then(serde_json::Value::as_array_mut)
        .ok_or("sample-validity record must declare rules")?
        .pop()
        .ok_or("sample-validity fixture must contain a maximum-bound rule")?;
    assert!(matches!(
        super::SampleValidityRecord::parse_value(omitted_rule)?.validate(lock_digest),
        Err(MeasurementError::ComparisonRule)
    ));

    let mut unsupported_meter = complete;
    for pointer in ["/rules/0/constraintId", "/rules/1/constraintId"] {
        *unsupported_meter
            .pointer_mut(pointer)
            .ok_or("sample-validity rule must declare a constraint")? =
            serde_json::Value::String("CON-FRM-001".to_owned());
    }
    assert!(matches!(
        super::SampleValidityRecord::parse_value(unsupported_meter)?.validate(lock_digest),
        Err(MeasurementError::UnsupportedComparisonMeter)
    ));
    Ok(())
}

#[test]
fn paired_records_reject_an_altered_meter_version() -> Result<(), Box<dyn Error>> {
    let root = workspace_root()?;
    let templates = generate_templates(
        &root.join(LOCK_PATH),
        TemplateParameters::new(
            ConstraintId::parse("CON-PERF-003")?,
            EnvironmentId::Macos,
            CandidateId::Focused,
            "synthetic-meter-v1".to_owned(),
        )?,
    )?;
    let log = EvidenceBinding::new(
        RepositoryPath::parse(LOG_PATH)?,
        hash_file(&root.join(LOG_PATH))?,
    );
    let raw = templates
        .raw_measurement()
        .build(vec![RawSample::new(RawSampleInput {
            constraint_id: ConstraintId::parse("CON-PERF-003")?,
            launch: 1,
            ordinal: 1,
            monotonic_ns: 1,
            value: 10.0,
            unit: "ms".to_owned(),
            valid: true,
            exclusion_reason: None,
            harness_log: log,
        })?])?;
    let mut altered = templates.sample_validity().to_value()?;
    let meter_version = altered
        .pointer_mut("/meterVersion")
        .ok_or("sample-validity record must contain meterVersion")?;
    *meter_version = serde_json::Value::String("altered-meter-v2".to_owned());
    let altered = super::SampleValidityRecord::parse_value(altered)?;

    assert!(matches!(
        compute_comparison_bounds(&raw, &altered),
        Err(MeasurementError::InconsistentBinding)
    ));
    Ok(())
}

#[test]
fn templates_reject_meters_without_prd_comparison_rules() -> Result<(), Box<dyn Error>> {
    let root = workspace_root()?;
    let result = generate_templates(
        &root.join(LOCK_PATH),
        TemplateParameters::new(
            ConstraintId::parse("CON-FRM-001")?,
            EnvironmentId::Macos,
            CandidateId::Focused,
            "synthetic-meter-v1".to_owned(),
        )?,
    );
    assert!(matches!(
        result,
        Err(MeasurementError::UnsupportedComparisonMeter)
    ));
    Ok(())
}

#[test]
fn raw_records_preserve_all_excluded_samples_until_bound_calculation() -> Result<(), Box<dyn Error>>
{
    let root = workspace_root()?;
    let templates = generate_templates(
        &root.join(LOCK_PATH),
        TemplateParameters::new(
            ConstraintId::parse("CON-PERF-003")?,
            EnvironmentId::Macos,
            CandidateId::Focused,
            "synthetic-meter-v1".to_owned(),
        )?,
    )?;
    let log = EvidenceBinding::new(
        RepositoryPath::parse(LOG_PATH)?,
        hash_file(&root.join(LOG_PATH))?,
    );
    let raw = templates
        .raw_measurement()
        .build(vec![RawSample::new(RawSampleInput {
            constraint_id: ConstraintId::parse("CON-PERF-003")?,
            launch: 1,
            ordinal: 1,
            monotonic_ns: 1,
            value: 0.0,
            unit: "ms".to_owned(),
            valid: false,
            exclusion_reason: Some(RawExclusionReason::PhysicalDisconnect),
            harness_log: log,
        })?])?;

    raw.validate(&root, hash_file(&root.join(LOCK_PATH))?)?;
    assert!(matches!(
        compute_comparison_bounds(&raw, templates.sample_validity()),
        Err(MeasurementError::NoValidObservations)
    ));
    Ok(())
}

#[test]
fn monotonic_timestamps_are_checked_per_constraint_and_launch() -> Result<(), Box<dyn Error>> {
    let root = workspace_root()?;
    let lock_digest = hash_file(&root.join(LOCK_PATH))?;
    let fixture =
        serde_json::from_slice::<serde_json::Value>(&fs::read(root.join(RAW_MEASUREMENT_PATH))?)?;

    let mut different_launch = fixture.clone();
    *different_launch
        .pointer_mut("/samples/3/monotonicNs")
        .ok_or("raw fixture must contain a second launch")? = serde_json::Value::from(1);
    super::RawMeasurement::parse_value(different_launch)?.validate(&root, lock_digest)?;

    let mut different_constraint = fixture.clone();
    *different_constraint
        .pointer_mut("/samples/3/constraintId")
        .ok_or("raw fixture must contain a second launch")? =
        serde_json::Value::String("CON-MEM-001".to_owned());
    *different_constraint
        .pointer_mut("/samples/3/launch")
        .ok_or("raw fixture must contain a second launch")? = serde_json::Value::from(1);
    *different_constraint
        .pointer_mut("/samples/3/monotonicNs")
        .ok_or("raw fixture must contain a second launch")? = serde_json::Value::from(1);
    super::RawMeasurement::parse_value(different_constraint)?.validate(&root, lock_digest)?;

    let mut decreasing_same_group = fixture;
    *decreasing_same_group
        .pointer_mut("/samples/1/monotonicNs")
        .ok_or("raw fixture must contain a second sample")? = serde_json::Value::from(99);
    assert!(matches!(
        super::RawMeasurement::parse_value(decreasing_same_group)?.validate(&root, lock_digest),
        Err(MeasurementError::NonMonotonicTime)
    ));
    Ok(())
}

#[test]
fn raw_samples_reject_valid_exclusions_before_serialization() -> Result<(), Box<dyn Error>> {
    let root = workspace_root()?;
    let log = EvidenceBinding::new(
        RepositoryPath::parse(LOG_PATH)?,
        hash_file(&root.join(LOG_PATH))?,
    );
    let result = RawSample::new(RawSampleInput {
        constraint_id: ConstraintId::parse("CON-PERF-001")?,
        launch: 1,
        ordinal: 1,
        monotonic_ns: 1,
        value: 1.0,
        unit: "ms".to_owned(),
        valid: true,
        exclusion_reason: Some(RawExclusionReason::MeasurementToolFailure),
        harness_log: log,
    });
    assert!(matches!(result, Err(MeasurementError::SampleValidity)));
    Ok(())
}

fn raw_sample(
    launch: u64,
    ordinal: u64,
    monotonic_ns: u64,
    value: f64,
    harness_log: EvidenceBinding,
) -> Result<RawSample, MeasurementError> {
    RawSample::new(RawSampleInput {
        constraint_id: ConstraintId::parse("CON-PERF-001")
            .map_err(|_| MeasurementError::Constraint)?,
        launch,
        ordinal,
        monotonic_ns,
        value,
        unit: "ms".to_owned(),
        valid: true,
        exclusion_reason: None,
        harness_log,
    })
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
struct DocumentMeterRule {
    constraint_id: String,
    statistic: ComparisonStatistic,
    percentile: Option<u8>,
    unit: String,
}

struct ParsedPrdMeterRules {
    comparison_rules: BTreeSet<DocumentMeterRule>,
    non_scalar_meters: BTreeSet<String>,
}

enum ParsedMeterRow {
    NotComparison,
    Comparison(BTreeSet<DocumentMeterRule>),
    NonScalar,
}

fn parse_prd_meter_rules(root: &Path) -> Result<ParsedPrdMeterRules, Box<dyn Error>> {
    let constraints = load_constraint_meters(root)?;
    let mut comparison_rules = BTreeSet::new();
    let mut non_scalar_meters = BTreeSet::new();
    for (constraint, definition) in &constraints {
        match parse_prd_meter_row(constraint.as_str(), &definition.meter, &definition.goal)? {
            ParsedMeterRow::NotComparison => {}
            ParsedMeterRow::Comparison(rules) => comparison_rules.extend(rules),
            ParsedMeterRow::NonScalar => {
                non_scalar_meters.insert(constraint.as_str().to_owned());
            }
        }
    }
    if constraints.len() == 27 {
        Ok(ParsedPrdMeterRules {
            comparison_rules,
            non_scalar_meters,
        })
    } else {
        Err("structured constraints must contain exactly 27 qualified constraints".into())
    }
}

fn parse_prd_meter_row(
    constraint_id: &str,
    meter: &str,
    goal: &str,
) -> Result<ParsedMeterRow, Box<dyn Error>> {
    let meter = meter.to_ascii_lowercase();
    let has_maximum = meter.contains("maximum of");
    let has_nearest_rank = meter.contains("nearest-rank");
    let has_percentile = meter.contains("percentile");
    if !has_maximum && !has_nearest_rank && !has_percentile {
        return Ok(ParsedMeterRow::NotComparison);
    }
    if has_nearest_rank != has_percentile {
        return Err("nearest-rank meter must name a percentile".into());
    }
    if has_percentile {
        let percentile = percentile_value(&meter)?;
        let unit = comparison_unit(goal)?;
        let mut rules = BTreeSet::from([DocumentMeterRule {
            constraint_id: constraint_id.to_owned(),
            statistic: ComparisonStatistic::NearestRank,
            percentile: Some(percentile),
            unit: unit.to_owned(),
        }]);
        if has_maximum {
            rules.insert(DocumentMeterRule {
                constraint_id: constraint_id.to_owned(),
                statistic: ComparisonStatistic::MaximumBound,
                percentile: None,
                unit: unit.to_owned(),
            });
        }
        return Ok(ParsedMeterRow::Comparison(rules));
    }
    if !has_maximum {
        return Err("percentile meter must name a nearest-rank statistic".into());
    }
    match comparison_unit(goal) {
        Ok(unit) => Ok(ParsedMeterRow::Comparison(BTreeSet::from([
            DocumentMeterRule {
                constraint_id: constraint_id.to_owned(),
                statistic: ComparisonStatistic::MaximumBound,
                percentile: None,
                unit: unit.to_owned(),
            },
        ]))),
        Err(_) if goal.to_ascii_lowercase().starts_with("less than ") => {
            Ok(ParsedMeterRow::NonScalar)
        }
        Err(error) => Err(error),
    }
}

fn percentile_value(meter: &str) -> Result<u8, Box<dyn Error>> {
    let prefix = meter
        .split_once("percentile")
        .map(|(prefix, _)| prefix)
        .ok_or("percentile meter must name a percentile")?;
    let digits = prefix
        .split_whitespace()
        .rev()
        .find_map(|token| {
            let digits = token
                .bytes()
                .filter(u8::is_ascii_digit)
                .map(char::from)
                .collect::<String>();
            (!digits.is_empty()).then_some(digits)
        })
        .ok_or("percentile meter must name a numeric percentile")?;
    let percentile = digits.parse::<u8>()?;
    if (1..=100).contains(&percentile) {
        Ok(percentile)
    } else {
        Err("percentile meter must use a value from 1 through 100".into())
    }
}

fn comparison_unit(goal: &str) -> Result<&str, Box<dyn Error>> {
    let remainder = goal
        .strip_prefix("At most ")
        .ok_or("comparison-bound goal must state one scalar upper bound")?;
    remainder
        .split_whitespace()
        .nth(1)
        .map(|unit| unit.trim_end_matches('.'))
        .ok_or_else(|| "comparison-bound goal must state a unit".into())
}

fn workspace_root() -> Result<PathBuf, Box<dyn Error>> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| "qualification crate must be below the workspace root".into())
}
