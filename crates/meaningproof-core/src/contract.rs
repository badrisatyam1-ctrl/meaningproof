//! Semantic contract model (format version 0.1.0) and its validation.
//!
//! This module is the only definition of the contract structure. Structural
//! problems (unknown fields, wrong types, unknown rule kinds) are rejected by
//! deserialization; value-level problems are rejected by [`Contract::validate`].

use crate::decimal::{self, RoundingMode};
use crate::{CONTRACT_FORMAT, CONTRACT_VERSION};
use rust_decimal::Decimal;
use serde::Deserialize;
use std::collections::BTreeSet;

pub(crate) const MAX_RULES: usize = 1000;
pub(crate) const MAX_MINOR_EXPONENT: u32 = 18;
pub(crate) const MAX_ROUND_SCALE: u32 = 28;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Contract {
    pub format: String,
    pub version: String,
    pub id: String,
    pub rules: Vec<Rule>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum Rule {
    Identity(IdentityRule),
    Monetary(MonetaryRule),
    Quantity(QuantityRule),
    /// Reserved: requires exchange-rate evidence, which this version cannot consume.
    CurrencyConversion(ReservedRule),
    /// Reserved: relationship preservation is not implemented in this version.
    Relationship(ReservedRule),
}

impl Rule {
    pub(crate) fn id(&self) -> &str {
        match self {
            Rule::Identity(r) => &r.id,
            Rule::Monetary(r) => &r.id,
            Rule::Quantity(r) => &r.id,
            Rule::CurrencyConversion(r) | Rule::Relationship(r) => &r.id,
        }
    }

    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Rule::Identity(_) => "identity",
            Rule::Monetary(_) => "monetary",
            Rule::Quantity(_) => "quantity",
            Rule::CurrencyConversion(_) => "currency_conversion",
            Rule::Relationship(_) => "relationship",
        }
    }
}

/// Reserved rule: only the identifier is read; other members are ignored.
#[derive(Debug, Deserialize)]
pub(crate) struct ReservedRule {
    pub id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct IdentityRule {
    pub id: String,
    /// JSON Pointer (RFC 6901) into the source document.
    pub source: String,
    /// JSON Pointer (RFC 6901) into the target document.
    pub target: String,
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub nullable: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MonetaryRule {
    pub id: String,
    pub source: MonetarySide,
    pub target: MonetarySide,
    #[serde(default)]
    pub rounding: Rounding,
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub nullable: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MonetarySide {
    pub amount: String,
    pub currency: String,
    pub representation: Representation,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Representation {
    /// Integer count of minor units; `exponent` is the number of minor-unit digits.
    MinorUnits { exponent: u32 },
    /// Decimal string or integer in major units.
    Decimal,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct QuantityRule {
    pub id: String,
    pub source: QuantitySide,
    pub target: QuantitySide,
    /// Exact decimal: `target = round(source * factor)`.
    pub factor: String,
    #[serde(default)]
    pub rounding: Rounding,
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub nullable: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct QuantitySide {
    pub value: String,
    pub unit: String,
    /// The unit label the data must carry at `unit`.
    pub expected_unit: String,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Rounding {
    #[default]
    None,
    HalfEven {
        scale: u32,
    },
    HalfUp {
        scale: u32,
    },
}

impl Rounding {
    pub(crate) fn mode(self) -> RoundingMode {
        match self {
            Rounding::None => RoundingMode::None,
            Rounding::HalfEven { scale } => RoundingMode::HalfEven { scale },
            Rounding::HalfUp { scale } => RoundingMode::HalfUp { scale },
        }
    }

    fn scale(self) -> Option<u32> {
        match self {
            Rounding::None => None,
            Rounding::HalfEven { scale } | Rounding::HalfUp { scale } => Some(scale),
        }
    }
}

impl Contract {
    /// Validates version, identifiers, pointers and numeric parameters.
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.format != CONTRACT_FORMAT {
            return Err(format!("format must be \"{CONTRACT_FORMAT}\""));
        }
        if self.id.is_empty() {
            return Err("contract id must not be empty".into());
        }
        if self.rules.is_empty() {
            return Err("a contract must declare at least one rule".into());
        }
        if self.rules.len() > MAX_RULES {
            return Err(format!("a contract may declare at most {MAX_RULES} rules"));
        }
        let mut seen = BTreeSet::new();
        for rule in &self.rules {
            let id = rule.id();
            if id.is_empty() {
                return Err("rule id must not be empty".into());
            }
            if !seen.insert(id) {
                return Err(format!("duplicate rule id \"{id}\""));
            }
            validate_rule(rule).map_err(|e| format!("rule \"{id}\": {e}"))?;
        }
        Ok(())
    }

    pub(crate) fn version_supported(&self) -> bool {
        self.version == CONTRACT_VERSION
    }
}

fn validate_rule(rule: &Rule) -> Result<(), String> {
    match rule {
        Rule::Identity(r) => {
            pointer(&r.source)?;
            pointer(&r.target)
        }
        Rule::Monetary(r) => {
            for side in [&r.source, &r.target] {
                pointer(&side.amount)?;
                pointer(&side.currency)?;
                if let Representation::MinorUnits { exponent } = side.representation {
                    if exponent > MAX_MINOR_EXPONENT {
                        return Err(format!("exponent must not exceed {MAX_MINOR_EXPONENT}"));
                    }
                }
            }
            rounding(r.rounding)
        }
        Rule::Quantity(r) => {
            for side in [&r.source, &r.target] {
                pointer(&side.value)?;
                pointer(&side.unit)?;
                if side.expected_unit.is_empty() {
                    return Err("expected_unit must not be empty".into());
                }
            }
            let factor: Decimal = decimal::parse_literal(&r.factor)
                .map_err(|e| format!("factor: {}", e.describe()))?;
            if factor <= Decimal::ZERO {
                return Err("factor must be greater than zero".into());
            }
            rounding(r.rounding)
        }
        Rule::CurrencyConversion(_) | Rule::Relationship(_) => Ok(()),
    }
}

fn rounding(r: Rounding) -> Result<(), String> {
    match r.scale() {
        Some(s) if s > MAX_ROUND_SCALE => {
            Err(format!("rounding scale must not exceed {MAX_ROUND_SCALE}"))
        }
        _ => Ok(()),
    }
}

/// Checks RFC 6901 syntax: empty, or starts with `/`, with `~` followed by `0` or `1`.
fn pointer(p: &str) -> Result<(), String> {
    if !p.is_empty() && !p.starts_with('/') {
        return Err(format!("\"{p}\" is not a valid JSON Pointer"));
    }
    let mut chars = p.chars();
    while let Some(c) = chars.next() {
        if c == '~' && !matches!(chars.next(), Some('0' | '1')) {
            return Err(format!("\"{p}\" is not a valid JSON Pointer"));
        }
    }
    Ok(())
}
