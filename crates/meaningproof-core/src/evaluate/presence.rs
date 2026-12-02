//! Absent / null / value semantics shared by all rule kinds.
//!
//! Absent (pointer does not resolve) and explicit `null` are different states
//! and are never treated as equal to a value or to each other.

use crate::outcome::Outcome;
use crate::report::ReasonCode;
use serde_json::Value;

pub(super) enum Slot<'a> {
    Absent,
    Null,
    Value(&'a Value),
}

pub(super) fn slot<'a>(document: &'a Value, pointer: &str) -> Slot<'a> {
    match document.pointer(pointer) {
        None => Slot::Absent,
        Some(Value::Null) => Slot::Null,
        Some(v) => Slot::Value(v),
    }
}

pub(super) enum Gate<'a> {
    /// Both sides hold a value; the rule continues.
    Proceed(&'a Value, &'a Value),
    /// The rule is decided by presence alone.
    Done(Outcome, ReasonCode, &'static str),
}

pub(super) fn gate<'a>(
    source: Slot<'a>,
    target: Slot<'a>,
    optional: bool,
    nullable: bool,
) -> Gate<'a> {
    use Gate::{Done, Proceed};
    use Slot::{Absent, Null, Value};
    match (source, target) {
        (Value(s), Value(t)) => Proceed(s, t),
        (Absent, Absent) if optional => Done(
            Outcome::Pass,
            ReasonCode::Ok,
            "optional value is absent in source and target",
        ),
        (Absent, Absent) => Done(
            Outcome::Fail,
            ReasonCode::RequiredValueAbsent,
            "required value is absent in source and target",
        ),
        (Absent, _) => Done(
            Outcome::Fail,
            ReasonCode::TargetValueUnexpected,
            "target holds a value that has no counterpart in the source",
        ),
        (_, Absent) => Done(
            Outcome::Fail,
            ReasonCode::TargetValueAbsent,
            "value present in source is absent in target",
        ),
        (Null, Null) if nullable => Done(
            Outcome::Pass,
            ReasonCode::Ok,
            "value is null in source and target (nullable)",
        ),
        (Null, Null) => Done(
            Outcome::Fail,
            ReasonCode::NullNotAllowed,
            "value is null in source and target but the rule is not nullable",
        ),
        (Null, Value(_)) | (Value(_), Null) => Done(
            Outcome::Fail,
            ReasonCode::NullMismatch,
            "null in one document and a value in the other",
        ),
    }
}
