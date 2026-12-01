//! Qualification bindings from the structured constitution.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use thiserror::Error;

use crate::identifiers::{CapabilityId, ConstraintId, RepositoryPath};

const JOBS_PATH: &str = ".constitution/prd/jobs.yaml";
const CAPABILITIES_PATH: &str = ".constitution/prd/capabilities.yaml";
const CONSTRAINTS_PATH: &str = ".constitution/prd/constraints.yaml";
const FLOWS_DIRECTORY: &str = ".constitution/architecture/flows";

/// A qualification input failure with fixed diagnostic text.
#[derive(Debug, Error)]
pub enum ConstitutionError {
    /// A constitution file or directory could not be read.
    #[error("could not read constitution input {input} ({kind})")]
    Read {
        /// The fixed repository-relative input location.
        input: &'static str,
        /// The category of the underlying I/O error.
        kind: io::ErrorKind,
    },
    /// A constitution input could not be deserialized.
    #[error("invalid YAML fields in constitution input {0}")]
    InvalidYaml(&'static str),
    /// A canonical identifier or required qualification wire identifier is invalid or missing.
    #[error("invalid or missing identifier in constitution input {0}")]
    InvalidIdentifier(&'static str),
    /// A canonical identifier or qualification wire identifier appears more than once.
    #[error("duplicate identifier in constitution input {0}")]
    DuplicateIdentifier(&'static str),
    /// A capability has missing, repeated, unknown, or contradictory job affiliations.
    #[error("invalid job affiliation in constitution capability or architecture flow")]
    JobAffiliation,
    /// An architecture flow has an invalid path, front matter delimiter, or capability list.
    #[error("invalid architecture flow path or front matter")]
    InvalidFlow,
    /// An architecture flow cites an unknown job or capability.
    #[error("unknown job or capability in architecture flow")]
    UnknownFlowReference,
    /// A P0 job has more than one architecture flow file.
    #[error("multiple architecture flow files for a P0 job")]
    DuplicateFlow,
    /// P0 jobs are missing or a P0 job lacks a corresponding architecture flow file.
    #[error("missing P0 job or architecture flow")]
    MissingFlow,
    /// The architecture flows do not cover all P0 capability affiliations.
    #[error("incomplete P0 capability coverage in architecture flows")]
    IncompleteCoverage,
    /// A constraint lacks meaningful meter or goal text.
    #[error("constitution constraint is missing a meter or goal")]
    MissingMeter,
}

/// The PRD measurement rule and target text for one qualification constraint.
#[derive(Debug, Eq, PartialEq)]
pub struct ConstraintMeter {
    /// How to measure the constraint.
    pub meter: String,
    /// The target for the measurement.
    pub goal: String,
}

#[derive(Clone, Copy, Deserialize, Eq, PartialEq)]
enum Priority {
    P0,
    P1,
    P2,
}

#[derive(Deserialize)]
struct Jobs {
    jobs: Vec<Job>,
}

#[derive(Deserialize)]
struct Job {
    id: String,
    priority: Priority,
}

#[derive(Deserialize)]
struct Capabilities {
    capabilities: Vec<Capability>,
}

#[derive(Deserialize)]
struct Capability {
    id: String,
    legacy_id: Option<String>,
    priority: Priority,
    jobs: Vec<String>,
}

#[derive(Deserialize)]
struct Constraints {
    constraints: Vec<Constraint>,
}

#[derive(Deserialize)]
struct Constraint {
    id: String,
    legacy_id: Option<String>,
    meter: String,
    goal: Goal,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Goal {
    Text(String),
    Number(serde_json::Number),
}

#[derive(Deserialize)]
struct Flow {
    job: String,
    capabilities: Vec<String>,
}

struct PendingBinding {
    wire_id: CapabilityId,
    expected_flows: usize,
    paths: BTreeSet<RepositoryPath>,
}

#[derive(Deserialize)]
struct Adr {
    id: String,
    status: String,
    date: String,
    certainty: String,
    superseded_by: Option<String>,
}

/// Loads architecture flow paths for the P0 capabilities, keyed by their qualification wire IDs.
///
/// # Errors
///
/// Returns a [`ConstitutionError`] if an input cannot be read or the P0 flow bindings are invalid or incomplete.
pub fn load_flow_bindings(
    root: &Path,
) -> Result<BTreeMap<CapabilityId, BTreeSet<RepositoryPath>>, ConstitutionError> {
    let Jobs { jobs } = read_yaml(root, JOBS_PATH)?;
    let Capabilities { capabilities } = read_yaml(root, CAPABILITIES_PATH)?;
    let mut priorities = BTreeMap::new();
    let mut missing_flows = BTreeSet::new();
    for job in &jobs {
        let id = job.id.as_str();
        if !has_numbered_id(id, "JOB-", 2..=3) {
            return Err(ConstitutionError::InvalidIdentifier(JOBS_PATH));
        }
        if priorities.insert(id, job.priority).is_some() {
            return Err(ConstitutionError::DuplicateIdentifier(JOBS_PATH));
        }
        if job.priority == Priority::P0 {
            missing_flows.insert(id);
        }
    }
    if missing_flows.is_empty() {
        return Err(ConstitutionError::MissingFlow);
    }

    let mut capabilities_by_id = BTreeMap::new();
    let mut wire_ids = BTreeSet::new();
    let mut bindings = BTreeMap::new();
    for capability in &capabilities {
        let id = capability.id.as_str();
        if !has_numbered_id(id, "CAP-", 3..=3) {
            return Err(ConstitutionError::InvalidIdentifier(CAPABILITIES_PATH));
        }
        if capabilities_by_id.insert(id, capability).is_some() {
            return Err(ConstitutionError::DuplicateIdentifier(CAPABILITIES_PATH));
        }
        if let Some(wire_id) = capability.legacy_id.as_deref()
            && !wire_ids.insert(wire_id)
        {
            return Err(ConstitutionError::DuplicateIdentifier(CAPABILITIES_PATH));
        }

        let affiliations = capability.jobs.iter().collect::<BTreeSet<_>>();
        if affiliations.is_empty()
            || affiliations.len() != capability.jobs.len()
            || affiliations
                .iter()
                .any(|job| !priorities.contains_key(job.as_str()))
        {
            return Err(ConstitutionError::JobAffiliation);
        }
        if capability.priority == Priority::P0 {
            let wire_id = capability
                .legacy_id
                .as_deref()
                .and_then(|id| CapabilityId::parse(id).ok())
                .ok_or(ConstitutionError::InvalidIdentifier(CAPABILITIES_PATH))?;
            let expected_flows = affiliations
                .iter()
                .filter(|job| priorities.get(job.as_str()) == Some(&Priority::P0))
                .count();
            if expected_flows == 0 {
                return Err(ConstitutionError::JobAffiliation);
            }
            bindings.insert(
                id,
                PendingBinding {
                    wire_id,
                    expected_flows,
                    paths: BTreeSet::new(),
                },
            );
        }
    }
    if bindings.is_empty() {
        return Err(ConstitutionError::IncompleteCoverage);
    }

    let flows = fs::read_dir(root.join(FLOWS_DIRECTORY))
        .map_err(|error| read_error(FLOWS_DIRECTORY, &error))?;
    for entry in flows {
        let entry = entry.map_err(|error| read_error(FLOWS_DIRECTORY, &error))?;
        let path = entry.path();
        if !path.extension().is_some_and(|extension| extension == "md") {
            continue;
        }

        let name = entry.file_name();
        let name = name.to_str().ok_or(ConstitutionError::InvalidFlow)?;
        let repository_path = RepositoryPath::parse(&format!("{FLOWS_DIRECTORY}/{name}"))
            .map_err(|_| ConstitutionError::InvalidFlow)?;
        let source = read_text(&path, FLOWS_DIRECTORY)?;
        let (header, _) = front_matter(&source).ok_or(ConstitutionError::InvalidFlow)?;
        let flow: Flow = parse_yaml(header, FLOWS_DIRECTORY)?;
        let priority = priorities
            .get(flow.job.as_str())
            .ok_or(ConstitutionError::UnknownFlowReference)?;
        if *priority == Priority::P0 && !missing_flows.remove(flow.job.as_str()) {
            return Err(ConstitutionError::DuplicateFlow);
        }

        let capability_ids = flow.capabilities.iter().collect::<BTreeSet<_>>();
        if capability_ids.is_empty() || capability_ids.len() != flow.capabilities.len() {
            return Err(ConstitutionError::InvalidFlow);
        }
        for id in capability_ids {
            let capability = capabilities_by_id
                .get(id.as_str())
                .ok_or(ConstitutionError::UnknownFlowReference)?;
            if !capability.jobs.contains(&flow.job) {
                return Err(ConstitutionError::JobAffiliation);
            }
            if *priority == Priority::P0
                && let Some(binding) = bindings.get_mut(id.as_str())
            {
                binding.paths.insert(repository_path.clone());
            }
        }
    }
    if !missing_flows.is_empty() {
        return Err(ConstitutionError::MissingFlow);
    }

    bindings
        .into_values()
        .map(|binding| {
            if binding.paths.len() != binding.expected_flows {
                return Err(ConstitutionError::IncompleteCoverage);
            }
            Ok((binding.wire_id, binding.paths))
        })
        .collect()
}

/// Loads PRD constraint meters and goals keyed by their qualification wire IDs.
///
/// # Errors
///
/// Returns a [`ConstitutionError`] if the constraints cannot be read or have invalid or duplicate identifiers or rules.
pub fn load_constraint_meters(
    root: &Path,
) -> Result<BTreeMap<ConstraintId, ConstraintMeter>, ConstitutionError> {
    let Constraints { constraints } = read_yaml(root, CONSTRAINTS_PATH)?;
    if constraints.is_empty() {
        return Err(ConstitutionError::InvalidIdentifier(CONSTRAINTS_PATH));
    }
    let mut canonical_ids = BTreeSet::new();
    let mut meters = BTreeMap::new();
    for constraint in constraints {
        if !has_numbered_id(&constraint.id, "NFC-", 2..=3) {
            return Err(ConstitutionError::InvalidIdentifier(CONSTRAINTS_PATH));
        }
        if !canonical_ids.insert(constraint.id) {
            return Err(ConstitutionError::DuplicateIdentifier(CONSTRAINTS_PATH));
        }
        let wire_id = constraint
            .legacy_id
            .as_deref()
            .and_then(|id| ConstraintId::parse(id).ok())
            .ok_or(ConstitutionError::InvalidIdentifier(CONSTRAINTS_PATH))?;
        let goal = match constraint.goal {
            Goal::Text(text) => text,
            Goal::Number(number) => number.to_string(),
        };
        if constraint.meter.trim().is_empty() || goal.trim().is_empty() {
            return Err(ConstitutionError::MissingMeter);
        }
        let rule = ConstraintMeter {
            meter: constraint.meter,
            goal,
        };
        if meters.insert(wire_id, rule).is_some() {
            return Err(ConstitutionError::DuplicateIdentifier(CONSTRAINTS_PATH));
        }
    }
    Ok(meters)
}

/// Returns the Markdown body when the document has accepted front matter for the expected ADR.
#[must_use]
pub fn accepted_adr_body<'a>(source: &'a str, expected_id: &str) -> Option<&'a str> {
    let (header, body) = front_matter(source)?;
    let adr = parse_yaml::<Adr>(header, ".constitution/tech-spec/adrs").ok()?;
    let accepted = adr.id == expected_id
        && has_numbered_id(&adr.id, "ADR-", 4..=4)
        && adr.status == "accepted"
        && matches!(adr.certainty.as_str(), "settled" | "assumed" | "open")
        && adr.superseded_by.is_none()
        && has_date_format(&adr.date);
    accepted.then_some(body)
}

fn has_date_format(date: &str) -> bool {
    date.len() == 10
        && date.bytes().enumerate().all(|(index, byte)| match index {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

fn has_numbered_id(value: &str, prefix: &str, width: std::ops::RangeInclusive<usize>) -> bool {
    value.strip_prefix(prefix).is_some_and(|number| {
        width.contains(&number.len()) && number.bytes().all(|byte| byte.is_ascii_digit())
    })
}

fn read_yaml<T: DeserializeOwned>(
    root: &Path,
    input: &'static str,
) -> Result<T, ConstitutionError> {
    let source = read_text(&root.join(input), input)?;
    parse_yaml(&source, input)
}

fn parse_yaml<T: DeserializeOwned>(
    source: &str,
    input: &'static str,
) -> Result<T, ConstitutionError> {
    // YAML mappings reject duplicate keys before the typed projection can skip unused fields.
    yaml_serde::from_str::<yaml_serde::Value>(source)
        .and_then(yaml_serde::from_value)
        .map_err(|_| ConstitutionError::InvalidYaml(input))
}

fn read_text(path: &Path, input: &'static str) -> Result<String, ConstitutionError> {
    fs::read_to_string(path).map_err(|error| read_error(input, &error))
}

fn read_error(input: &'static str, error: &io::Error) -> ConstitutionError {
    ConstitutionError::Read {
        input,
        kind: error.kind(),
    }
}

fn front_matter(source: &str) -> Option<(&str, &str)> {
    let remainder = source
        .strip_prefix("---\n")
        .or_else(|| source.strip_prefix("---\r\n"))?;
    let mut length = 0;
    for line in remainder.split_inclusive('\n') {
        if matches!(line, "---\n" | "---\r\n" | "---") {
            return Some((
                remainder.get(..length)?,
                remainder.get(length + line.len()..)?,
            ));
        }
        length += line.len();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::accepted_adr_body;

    #[test]
    fn adr_acceptance_rejects_duplicate_front_matter_fields() {
        let accepted =
            "---\nid: ADR-0010\nstatus: accepted\ndate: 2026-08-26\ncertainty: assumed\n---\n";
        assert_eq!(accepted_adr_body(accepted, "ADR-0010"), Some(""));

        let duplicate = accepted.replace("status: accepted", "status: proposed\nstatus: accepted");
        assert!(accepted_adr_body(&duplicate, "ADR-0010").is_none());

        let duplicate_unused_field = accepted.replace(
            "certainty: assumed",
            "certainty: assumed\nassumption: first\nassumption: second",
        );
        assert!(accepted_adr_body(&duplicate_unused_field, "ADR-0010").is_none());
    }

    #[test]
    fn accepted_adr_returns_the_body_with_its_original_crlf_line_endings() {
        let body = "\r\n## Decision\r\n\r\nSelected candidate: focused.\r\n";
        let source = format!(
            "---\r\nid: ADR-0010\r\nstatus: accepted\r\ndate: 2026-08-26\r\ncertainty: assumed\r\n---\r\n{body}"
        );
        assert_eq!(accepted_adr_body(&source, "ADR-0010"), Some(body));
    }
}
