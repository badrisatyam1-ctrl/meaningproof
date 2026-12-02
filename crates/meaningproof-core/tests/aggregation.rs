#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Aggregation policy: FAIL > ERROR > INDETERMINATE > PASS; empty rule set is ERROR.
//! The expected value is computed by `policy`, written from the documented policy
//! and independent of the engine's implementation.
mod common;
use common::run;
use meaningproof_core::{Outcome, ReasonCode};

const SOURCE: &str = r#"{"a":"x","b":"1","c":true}"#;
const TARGET: &str = r#"{"a":"x","b":"2","c":true}"#;

fn rule_for(outcome: Outcome, index: usize) -> String {
    match outcome {
        Outcome::Pass => {
            format!(r#"{{"kind":"identity","id":"r{index}","source":"/a","target":"/a"}}"#)
        }
        Outcome::Fail => {
            format!(r#"{{"kind":"identity","id":"r{index}","source":"/b","target":"/b"}}"#)
        }
        Outcome::Indeterminate => format!(r#"{{"kind":"relationship","id":"r{index}"}}"#),
        Outcome::Error => {
            format!(r#"{{"kind":"identity","id":"r{index}","source":"/c","target":"/c"}}"#)
        }
    }
}

fn policy(outcomes: &[Outcome]) -> Outcome {
    let has = |o| outcomes.contains(&o);
    if has(Outcome::Fail) {
        Outcome::Fail
    } else if has(Outcome::Error) {
        Outcome::Error
    } else if has(Outcome::Indeterminate) {
        Outcome::Indeterminate
    } else {
        Outcome::Pass
    }
}

fn sequences(max_len: usize) -> Vec<Vec<Outcome>> {
    let all = [
        Outcome::Pass,
        Outcome::Fail,
        Outcome::Indeterminate,
        Outcome::Error,
    ];
    let mut out: Vec<Vec<Outcome>> = all.iter().map(|o| vec![*o]).collect();
    let mut frontier = out.clone();
    for _ in 1..max_len {
        let mut next = Vec::new();
        for seq in &frontier {
            for o in all {
                let mut s = seq.clone();
                s.push(o);
                next.push(s);
            }
        }
        out.extend(next.clone());
        frontier = next;
    }
    out
}

#[test]
fn every_combination_up_to_four_rules_follows_the_policy() {
    let all = sequences(4);
    assert_eq!(all.len(), 4 + 16 + 64 + 256);
    for seq in all {
        let rules: Vec<String> = seq
            .iter()
            .enumerate()
            .map(|(i, o)| rule_for(*o, i))
            .collect();
        let contract = format!(
            r#"{{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"agg","rules":[{}]}}"#,
            rules.join(",")
        );
        let report = run(&contract, SOURCE, TARGET);
        let got: Vec<Outcome> = report.results.iter().map(|r| r.outcome).collect();
        assert_eq!(got, seq, "each rule keeps its own outcome and order");
        assert_eq!(report.outcome, policy(&seq), "{seq:?}");
        let count = |o| seq.iter().filter(|x| **x == o).count();
        assert_eq!(report.summary.pass, count(Outcome::Pass));
        assert_eq!(report.summary.fail, count(Outcome::Fail));
        assert_eq!(report.summary.indeterminate, count(Outcome::Indeterminate));
        assert_eq!(report.summary.error, count(Outcome::Error));
        assert!(report.error.is_none());
    }
}

#[test]
fn an_unevaluable_rule_never_hides_a_confirmed_failure() {
    let contract = format!(
        r#"{{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"agg","rules":[{},{}]}}"#,
        rule_for(Outcome::Error, 0),
        rule_for(Outcome::Fail, 1)
    );
    let report = run(&contract, SOURCE, TARGET);
    assert_eq!(report.outcome, Outcome::Fail);
    assert_eq!(report.outcome.exit_code(), 1);
    assert_eq!(report.results[0].outcome, Outcome::Error);
    assert_eq!(report.results[0].code, ReasonCode::MalformedValue);
    assert_eq!(report.results[1].outcome, Outcome::Fail);
}

#[test]
fn empty_contract_and_input_level_errors_are_error_with_no_results() {
    let empty =
        r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"agg","rules":[]}"#;
    let report = run(empty, SOURCE, TARGET);
    assert_eq!(report.outcome, Outcome::Error);
    assert!(report.results.is_empty());
    assert_eq!(report.summary.error, 0);
}

#[test]
fn exit_codes_are_unchanged() {
    assert_eq!(Outcome::Pass.exit_code(), 0);
    assert_eq!(Outcome::Fail.exit_code(), 1);
    assert_eq!(Outcome::Indeterminate.exit_code(), 2);
    assert_eq!(Outcome::Error.exit_code(), 3);
}
