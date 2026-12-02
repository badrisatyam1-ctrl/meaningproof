#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;
use common::{monetary_contract, run};
use meaningproof_core::{verify, Limits, Outcome};
use proptest::prelude::*;

fn decimal_string(minor: i64, exponent: u32) -> String {
    let sign = if minor < 0 { "-" } else { "" };
    let digits = minor.unsigned_abs().to_string();
    let e = exponent as usize;
    if e == 0 {
        return format!("{sign}{digits}");
    }
    let padded = format!("{digits:0>width$}", width = e + 1);
    let (int, frac) = padded.split_at(padded.len() - e);
    format!("{sign}{int}.{frac}")
}

proptest! {
    #[test]
    fn minor_units_and_matching_decimal_always_pass(minor in -1_000_000_000_000_i64..1_000_000_000_000, exp in 0_u32..=6) {
        let contract = monetary_contract("").replace(r#""exponent":2"#, &format!(r#""exponent":{exp}"#));
        let source = format!(r#"{{"a":{minor},"c":"USD"}}"#);
        let target = format!(r#"{{"a":"{}","c":"USD"}}"#, decimal_string(minor, exp));
        let report = run(&contract, &source, &target);
        prop_assert_eq!(report.outcome, Outcome::Pass, "{}", report.to_json());
    }

    #[test]
    fn any_one_minor_unit_drift_never_passes(minor in -1_000_000_000_000_i64..1_000_000_000_000, delta in prop::sample::select(vec![-1_i64, 1])) {
        let source = format!(r#"{{"a":{minor},"c":"USD"}}"#);
        let target = format!(r#"{{"a":"{}","c":"USD"}}"#, decimal_string(minor + delta, 2));
        let report = run(&monetary_contract(""), &source, &target);
        prop_assert_eq!(report.outcome, Outcome::Fail);
    }

    #[test]
    fn a_different_currency_never_passes(minor in 0_i64..1_000_000, a in "[A-Z]{3}", b in "[A-Z]{3}") {
        prop_assume!(a != b);
        let source = format!(r#"{{"a":{minor},"c":"{a}"}}"#);
        let target = format!(r#"{{"a":"{}","c":"{b}"}}"#, decimal_string(minor, 2));
        prop_assert_eq!(run(&monetary_contract(""), &source, &target).outcome, Outcome::Fail);
    }

    #[test]
    fn arbitrary_bytes_never_panic_and_never_pass_without_a_valid_contract(
        contract in prop::collection::vec(any::<u8>(), 0..256),
        source in prop::collection::vec(any::<u8>(), 0..256),
        target in prop::collection::vec(any::<u8>(), 0..256),
    ) {
        let report = verify(&contract, &source, &target, Limits::default());
        prop_assert_eq!(report.outcome, Outcome::Error);
    }

    #[test]
    fn verification_is_deterministic(minor in any::<i32>(), target in "[ -~]{0,24}") {
        let source = format!(r#"{{"a":{minor},"c":"USD"}}"#);
        let target = format!(r#"{{"a":{},"c":"USD"}}"#, serde_json::Value::String(target));
        let contract = monetary_contract("");
        prop_assert_eq!(run(&contract, &source, &target).to_json(), run(&contract, &source, &target).to_json());
    }
}
