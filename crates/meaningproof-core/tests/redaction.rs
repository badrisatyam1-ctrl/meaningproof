#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;
use common::example;
use meaningproof_core::{verify, Disclosure, Limits, Options, Outcome};
use std::fs;

fn supply(target: &str, disclosure: Disclosure) -> meaningproof_core::Report {
    verify(
        &example("supply-chain/contract.json"),
        &example("supply-chain/source.json"),
        &example(&format!("supply-chain/targets/{target}")),
        Options {
            limits: Limits::default(),
            disclosure,
        },
    )
}

/// Data-bearing strings that occur in the supply-chain fixtures.
const TOKENS: [&str; 9] = [
    "ACME-1001",
    "ACME-1002",
    "acme-1001",
    "09506000134352",
    "9506000134352",
    "2750",
    "10000451",
    "10000452",
    "2,500",
];

#[test]
fn default_reports_contain_no_input_values_for_any_fixture() {
    let dir = format!(
        "{}/../../examples/supply-chain/targets",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut checked = 0;
    for entry in fs::read_dir(dir).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        let json = supply(&name, Disclosure::default()).to_json();
        assert!(json.contains("\"disclosure\": \"redacted\""), "{name}");
        for token in TOKENS {
            assert!(!json.contains(token), "{name} leaks {token}\n{json}");
        }
        checked += 1;
    }
    assert!(checked >= 20);
}

#[test]
fn full_disclosure_includes_values_and_reason_codes() {
    let full = supply("fail-net-weight-unconverted.json", Disclosure::Full);
    let net = full
        .results
        .iter()
        .find(|r| r.rule_id == "net-weight")
        .unwrap();
    assert_eq!(net.source_value.as_deref(), Some("2.5 kg"));
    assert_eq!(net.expected_target_value.as_deref(), Some("2500.0 g"));
    assert_eq!(net.target_value.as_deref(), Some("2.5 g"));
    assert!(full.to_json().contains("\"disclosure\": \"full\""));
}

#[test]
fn redaction_keeps_outcomes_codes_ids_and_counts() {
    for name in [
        "fail-multiple-defects.json",
        "mixed-fail-and-error.json",
        "pass.json",
        "error-weight-decimal-comma.json",
    ] {
        let full = supply(name, Disclosure::Full);
        let redacted = supply(name, Disclosure::Redacted);
        assert_eq!(full.outcome, redacted.outcome, "{name}");
        assert_eq!(full.summary, redacted.summary, "{name}");
        let strip = |r: &meaningproof_core::Report| {
            r.results
                .iter()
                .map(|x| {
                    (
                        x.rule_id.clone(),
                        x.kind,
                        x.outcome,
                        x.code,
                        x.message.clone(),
                    )
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(strip(&full), strip(&redacted), "{name}");
        assert!(redacted
            .results
            .iter()
            .all(|r| r.source_value.is_none() && r.target_value.is_none() && r.detail.is_none()));
    }
}

#[test]
fn unit_labels_and_duplicate_keys_are_data_and_are_redacted() {
    let contract = r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"t","rules":[{
      "kind":"quantity","id":"w","factor":"1000",
      "source":{"value":"/w","unit":"/u","expected_unit":"kg"},
      "target":{"value":"/w","unit":"/u","expected_unit":"g"}}]}"#;
    let src = r#"{"w":"2.5","u":"SECRETUNIT"}"#;
    let tgt = r#"{"w":"2500","u":"g"}"#;
    let default = verify(
        contract.as_bytes(),
        src.as_bytes(),
        tgt.as_bytes(),
        Limits::default(),
    )
    .to_json();
    assert!(default.contains("UNIT_MISMATCH") && !default.contains("SECRETUNIT"));
    let full = verify(
        contract.as_bytes(),
        src.as_bytes(),
        tgt.as_bytes(),
        Options {
            disclosure: Disclosure::Full,
            ..Options::default()
        },
    )
    .to_json();
    assert!(full.contains("SECRETUNIT"));

    let dup = br#"{"SECRETKEY":1,"SECRETKEY":2}"#;
    let d = verify(contract.as_bytes(), dup, tgt.as_bytes(), Limits::default());
    assert_eq!(d.outcome, Outcome::Error);
    assert!(d.to_json().contains("DUPLICATE_KEY") && !d.to_json().contains("SECRETKEY"));
    let d = verify(
        contract.as_bytes(),
        dup,
        tgt.as_bytes(),
        Options {
            disclosure: Disclosure::Full,
            ..Options::default()
        },
    );
    assert!(d.to_json().contains("SECRETKEY"));
}

#[test]
fn both_disclosure_modes_are_deterministic() {
    for disclosure in [Disclosure::Redacted, Disclosure::Full] {
        assert_eq!(
            supply("fail-multiple-defects.json", disclosure).to_json(),
            supply("fail-multiple-defects.json", disclosure).to_json()
        );
    }
}
