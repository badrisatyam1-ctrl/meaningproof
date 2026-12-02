use serde::Serialize;

/// Result of a rule or of a whole verification.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Outcome {
    /// The rule held.
    Pass,
    /// The engine cannot decide, for example because a rule kind is unsupported.
    Indeterminate,
    /// The rule was violated.
    Fail,
    /// The contract or an input is malformed, or a value is unusable; the rule
    /// could not be evaluated.
    Error,
}

impl Outcome {
    /// Process exit code used by the command-line adapter.
    #[must_use]
    pub fn exit_code(self) -> u8 {
        match self {
            Outcome::Pass => 0,
            Outcome::Fail => 1,
            Outcome::Indeterminate => 2,
            Outcome::Error => 3,
        }
    }

    /// Precedence used for aggregation. Higher wins.
    ///
    /// `FAIL > ERROR > INDETERMINATE > PASS`. A confirmed violation is never
    /// hidden by a rule that could not be evaluated; the report still lists
    /// every errored rule and counts it in `summary`.
    fn precedence(self) -> u8 {
        match self {
            Outcome::Pass => 0,
            Outcome::Indeterminate => 1,
            Outcome::Error => 2,
            Outcome::Fail => 3,
        }
    }
}

/// Aggregates rule outcomes by precedence. An empty set is never `Pass`.
#[must_use]
pub fn aggregate<I: IntoIterator<Item = Outcome>>(items: I) -> Outcome {
    items
        .into_iter()
        .max_by_key(|o| o.precedence())
        .unwrap_or(Outcome::Error)
}
