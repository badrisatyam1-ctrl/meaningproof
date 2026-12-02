#![allow(dead_code, clippy::panic)]
use meaningproof_core::{verify, Limits, Report};
use std::path::PathBuf;

pub fn example(relative: &str) -> Vec<u8> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "..", "examples", relative]
        .iter()
        .collect();
    std::fs::read(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

pub fn run(contract: &str, source: &str, target: &str) -> Report {
    verify(
        contract.as_bytes(),
        source.as_bytes(),
        target.as_bytes(),
        Limits::default(),
    )
}

pub fn monetary_contract(rounding: &str) -> String {
    format!(
        r#"{{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"t","rules":[{{
        "kind":"monetary","id":"amt",
        "source":{{"amount":"/a","currency":"/c","representation":{{"type":"minor_units","exponent":2}}}},
        "target":{{"amount":"/a","currency":"/c","representation":{{"type":"decimal"}}}}
        {rounding}}}]}}"#
    )
}

/// Formats `scaled / 10^scale` as a decimal string using integer arithmetic only,
/// so test oracles do not depend on the decimal library used by the engine.
pub fn scaled_to_string(scaled: i128, scale: u32) -> String {
    let sign = if scaled < 0 { "-" } else { "" };
    let digits = scaled.unsigned_abs().to_string();
    let s = scale as usize;
    if s == 0 {
        return format!("{sign}{digits}");
    }
    let padded = format!("{digits:0>width$}", width = s + 1);
    let (int, frac) = padded.split_at(padded.len() - s);
    format!("{sign}{int}.{frac}")
}
