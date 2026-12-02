use crate::error::ErrorInfo;
use crate::outcome::Outcome;
use crate::{ENGINE_VERSION, REPORT_FORMAT, REPORT_VERSION};
use serde::Serialize;

/// Stable machine-readable reason for a rule result.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReasonCode {
    Ok,
    ValueMismatch,
    SignChange,
    CurrencyMismatch,
    CurrencyMissing,
    UnitMismatch,
    RequiredValueAbsent,
    TargetValueAbsent,
    TargetValueUnexpected,
    NullMismatch,
    NullNotAllowed,
    MalformedValue,
    NumericOverflow,
    UnsupportedRule,
}

/// Result of evaluating one rule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RuleResult {
    pub rule_id: String,
    pub kind: &'static str,
    pub outcome: Outcome,
    pub code: ReasonCode,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_target_value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_value: Option<String>,
    /// Data-bearing explanation. Present only when the report discloses values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// Whether input-derived values appear in the report.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Disclosure {
    /// Source, expected and target values and input-derived text are omitted.
    /// Rule ids, kinds, outcomes, reason codes and counts remain.
    #[default]
    Redacted,
    /// Values and input-derived text are included.
    Full,
}

/// Number of rules per outcome.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Summary {
    pub pass: usize,
    pub fail: usize,
    pub indeterminate: usize,
    pub error: usize,
}

impl Summary {
    fn of(results: &[RuleResult]) -> Self {
        let mut s = Self::default();
        for r in results {
            match r.outcome {
                Outcome::Pass => s.pass += 1,
                Outcome::Fail => s.fail += 1,
                Outcome::Indeterminate => s.indeterminate += 1,
                Outcome::Error => s.error += 1,
            }
        }
        s
    }
}

/// Identifies the contract a report was produced for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ContractRef {
    pub id: String,
    pub version: String,
}

/// Deterministic verification report. Contains no timestamps, host data or randomness.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Report {
    pub report_format: &'static str,
    pub report_version: &'static str,
    pub engine_version: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract: Option<ContractRef>,
    pub outcome: Outcome,
    pub disclosure: Disclosure,
    pub summary: Summary,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorInfo>,
    pub results: Vec<RuleResult>,
}

impl Report {
    pub(crate) fn failed(contract: Option<ContractRef>, error: ErrorInfo) -> Self {
        Self {
            report_format: REPORT_FORMAT,
            report_version: REPORT_VERSION,
            engine_version: ENGINE_VERSION,
            contract,
            outcome: Outcome::Error,
            disclosure: Disclosure::Full,
            summary: Summary::default(),
            error: Some(error),
            results: Vec::new(),
        }
    }

    pub(crate) fn evaluated(
        contract: ContractRef,
        outcome: Outcome,
        results: Vec<RuleResult>,
    ) -> Self {
        Self {
            report_format: REPORT_FORMAT,
            report_version: REPORT_VERSION,
            engine_version: ENGINE_VERSION,
            contract: Some(contract),
            outcome,
            disclosure: Disclosure::Full,
            summary: Summary::of(&results),
            error: None,
            results,
        }
    }

    /// Applies the disclosure policy. Reason codes, rule ids and counts are kept.
    pub(crate) fn with_disclosure(mut self, disclosure: Disclosure) -> Self {
        self.disclosure = disclosure;
        if disclosure == Disclosure::Redacted {
            for r in &mut self.results {
                r.source_value = None;
                r.expected_target_value = None;
                r.target_value = None;
                r.detail = None;
            }
            if let Some(e) = &mut self.error {
                e.detail = None;
            }
        }
        self
    }

    /// Serializes the report as pretty-printed JSON with a trailing newline.
    ///
    /// Field order is fixed by the struct definitions, so equal reports
    /// serialize to identical bytes.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self)
            .unwrap_or_else(|_| String::from("{\"outcome\":\"ERROR\"}"));
        text.push('\n');
        text
    }
}
