//! Rule evaluation. Each rule kind lives in its own module; shared presence
//! (absent / null) semantics live in `presence`.

mod identity;
mod monetary;
mod presence;
mod quantity;

use crate::contract::Rule;
use crate::outcome::Outcome;
use crate::report::{ReasonCode, RuleResult};
use serde_json::Value;

/// Evaluates one rule. Never panics; malformed data yields `Outcome::Error`.
pub(crate) fn evaluate_rule(rule: &Rule, source: &Value, target: &Value) -> RuleResult {
    match rule {
        Rule::Identity(r) => identity::evaluate(r, source, target),
        Rule::Monetary(r) => monetary::evaluate(r, source, target),
        Rule::Quantity(r) => quantity::evaluate(r, source, target),
        Rule::CurrencyConversion(_) | Rule::Relationship(_) => RuleResult::new(
            rule.id(),
            rule.kind(),
            Outcome::Indeterminate,
            ReasonCode::UnsupportedRule,
            format!(
                "rule kind \"{}\" is not supported by this engine version",
                rule.kind()
            ),
        ),
    }
}

impl RuleResult {
    pub(crate) fn new(
        rule_id: &str,
        kind: &'static str,
        outcome: Outcome,
        code: ReasonCode,
        message: impl Into<String>,
    ) -> Self {
        Self {
            rule_id: rule_id.to_owned(),
            kind,
            outcome,
            code,
            message: message.into(),
            source_value: None,
            expected_target_value: None,
            target_value: None,
            detail: None,
        }
    }

    pub(crate) fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub(crate) fn with_values(
        mut self,
        source: impl ToString,
        expected: impl ToString,
        target: impl ToString,
    ) -> Self {
        self.source_value = Some(source.to_string());
        self.expected_target_value = Some(expected.to_string());
        self.target_value = Some(target.to_string());
        self
    }
}
