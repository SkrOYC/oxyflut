//! Mechanical contract conformance and execution-domain bound tests.

use std::error::Error;

use oxyflut_substrate::{
    DisplayEpoch, FrameGeneration, NullError, NullParagraph, NullScene, NullSubstrate, NullTexture,
    NullView, ResourceGeneration, SubstrateAdapter, TextLayoutGeneration, ViewGeneration,
};

/// Removes crate-level lint lines and leading blank lines. Rustfmt removes the copied artifact's leading blank line when the source is a module, so that positional whitespace is normalized without weakening item or signature comparison.
fn canonical_contract_source(source: &str) -> String {
    let mut output = String::new();
    let mut leading = true;
    for line in source.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("#![deny") || trimmed.starts_with("#![allow") {
            continue;
        }
        if leading && line.trim().is_empty() {
            continue;
        }
        leading = false;
        output.push_str(line);
        output.push('\n');
    }
    output
}

#[test]
fn contract_source_matches_authoritative_artifact() -> Result<(), Box<dyn Error>> {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let authoritative_path =
        format!("{manifest}/../../qualification/contracts/oxyflut-substrate.rs");
    let authoritative = std::fs::read_to_string(authoritative_path)?;
    let implemented = include_str!("../src/contract.rs");
    assert_eq!(
        canonical_contract_source(&authoritative),
        canonical_contract_source(implemented)
    );
    Ok(())
}

fn require_send<T: Send>() {}
fn require_send_sync<T: Send + Sync>() {}
fn require_substrate_adapter<T: SubstrateAdapter>() {}

#[test]
fn execution_domain_bounds_are_compile_time_checked() {
    require_send_sync::<ViewGeneration>();
    require_send_sync::<FrameGeneration>();
    require_send_sync::<DisplayEpoch>();
    require_send_sync::<ResourceGeneration>();
    require_send_sync::<TextLayoutGeneration>();
    require_send_sync::<NullError>();
    require_send_sync::<NullScene>();
    require_send_sync::<NullTexture>();
    require_send_sync::<NullParagraph>();
    require_send::<NullView>();
    require_substrate_adapter::<NullSubstrate>();
}
