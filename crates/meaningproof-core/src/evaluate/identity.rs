use super::presence::{gate, slot, Gate};
use crate::contract::IdentityRule;
use crate::outcome::Outcome;
use crate::report::{ReasonCode, RuleResult};
use serde_json::Value;

const KIND: &str = "identity";

/// Identity values must be preserved exactly. Only strings and integers are
/// accepted as identifiers; the comparison is byte-exact with no normalization.
pub(super) fn evaluate(rule: &IdentityRule, source: &Value, target: &Value) -> RuleResult {
    let (s, t) = match gate(
        slot(source, &rule.source),
        slot(target, &rule.target),
        rule.optional,
        rule.nullable,
    ) {
        Gate::Done(outcome, code, message) => {
            return RuleResult::new(&rule.id, KIND, outcome, code, message)
        }
        Gate::Proceed(s, t) => (s, t),
    };
    if !is_identifier(s) || !is_identifier(t) {
        return RuleResult::new(
            &rule.id,
            KIND,
            Outcome::Error,
            ReasonCode::MalformedValue,
            "identity values must be strings or integers",
        );
    }
    if s == t {
        RuleResult::new(
            &rule.id,
            KIND,
            Outcome::Pass,
            ReasonCode::Ok,
            "identity preserved",
        )
        .with_values(s, s, t)
    } else {
        RuleResult::new(
            &rule.id,
            KIND,
            Outcome::Fail,
            ReasonCode::ValueMismatch,
            "identity value differs",
        )
        .with_values(s, s, t)
    }
}

fn is_identifier(v: &Value) -> bool {
    matches!(v, Value::String(_) | Value::Number(_))
}
