#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;
use common::example;
use meaningproof_core::{verify, Limits, Outcome, ReasonCode};

fn check(contract: &str, target: &str) -> meaningproof_core::Report {
    verify(
        &example(&format!("finance/{contract}")),
        &example("finance/source.json"),
        &example(&format!("finance/targets/{target}")),
        Limits::default(),
    )
}

#[test]
fn permitted_transformation_passes() {
    for target in ["pass.json", "pass-trailing-zero-omitted.json"] {
        let report = check("contract.json", target);
        assert_eq!(
            report.outcome,
            Outcome::Pass,
            "{target}: {}",
            report.to_json()
        );
        assert!(report.results.iter().all(|r| r.outcome == Outcome::Pass));
    }
}

#[test]
fn critical_financial_changes_fail_with_explanation() {
    let cases = [
        (
            "fail-scaling.json",
            "payment-amount",
            ReasonCode::ValueMismatch,
        ),
        (
            "fail-currency.json",
            "payment-amount",
            ReasonCode::CurrencyMismatch,
        ),
        ("fail-sign.json", "payment-amount", ReasonCode::SignChange),
        (
            "fail-rounding.json",
            "payment-amount",
            ReasonCode::ValueMismatch,
        ),
        (
            "fail-missing-currency.json",
            "payment-amount",
            ReasonCode::CurrencyMissing,
        ),
        (
            "fail-identity.json",
            "transaction-id",
            ReasonCode::ValueMismatch,
        ),
        (
            "fail-missing-amount.json",
            "payment-amount",
            ReasonCode::TargetValueAbsent,
        ),
    ];
    for (target, rule_id, code) in cases {
        let report = check("contract.json", target);
        assert_eq!(report.outcome, Outcome::Fail, "{target}");
        let result = report
            .results
            .iter()
            .find(|r| r.rule_id == rule_id)
            .unwrap();
        assert_eq!(result.outcome, Outcome::Fail, "{target}");
        assert_eq!(result.code, code, "{target}");
        assert!(!result.message.is_empty());
    }
}

#[test]
fn unsupported_semantics_are_indeterminate_never_pass() {
    let report = check("contract-unsupported.json", "pass.json");
    assert_eq!(report.outcome, Outcome::Indeterminate);
    let unsupported = report
        .results
        .iter()
        .find(|r| r.rule_id == "to-reporting-currency")
        .unwrap();
    assert_eq!(unsupported.code, ReasonCode::UnsupportedRule);
}

#[test]
fn indeterminate_does_not_mask_a_failure() {
    let report = check("contract-unsupported.json", "fail-identity.json");
    assert_eq!(report.outcome, Outcome::Fail);
}

#[test]
fn malformed_inputs_are_errors() {
    for target in ["error-float-amount.json", "error-duplicate-key.json"] {
        let report = check("contract.json", target);
        assert_eq!(report.outcome, Outcome::Error, "{target}");
        assert!(report.error.is_some());
        assert!(report.results.is_empty());
    }
}

#[test]
fn reports_are_byte_for_byte_deterministic() {
    let a = check("contract.json", "fail-sign.json").to_json();
    let b = check("contract.json", "fail-sign.json").to_json();
    assert_eq!(a, b);
}

#[test]
fn every_finance_target_fixture_is_covered() {
    let dir = format!(
        "{}/../../examples/finance/targets",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut files: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    let mut covered = vec![
        "error-duplicate-key.json",
        "error-float-amount.json",
        "fail-currency.json",
        "fail-identity.json",
        "fail-missing-amount.json",
        "fail-missing-currency.json",
        "fail-rounding.json",
        "fail-scaling.json",
        "fail-sign.json",
        "pass-trailing-zero-omitted.json",
        "pass.json",
    ];
    covered.sort();
    assert_eq!(files, covered);
}
