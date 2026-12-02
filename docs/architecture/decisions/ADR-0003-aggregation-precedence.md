# ADR-0003: Outcome aggregation precedence FAIL > ERROR > INDETERMINATE > PASS

Status: Adopted (2026-12-02). Supersedes an earlier design where ERROR outranked FAIL.

## Context

A verification run evaluates multiple rules. The headline outcome is derived from the per-rule outcomes. Two orderings were considered:

**Earlier design:** `ERROR > FAIL > INDETERMINATE > PASS`
Under this ordering, a single malformed value in one rule turns the headline to ERROR, even when another rule has confirmed a semantic violation (FAIL). A FAIL is actionable; an ERROR hides it.

**Current design:** `FAIL > ERROR > INDETERMINATE > PASS`
A confirmed semantic violation is never hidden by an evaluation failure. The headline answers "is a violation proven?" first, then "can a pass be claimed?".

## Decision

Aggregate by `max(precedence)` where `FAIL = 3 > ERROR = 2 > INDETERMINATE = 1 > PASS = 0`. An empty rule set returns ERROR. The `summary` field counts rules per outcome, so an integration can distinguish "FAIL with additional ERROR rules" from "FAIL only".

## Rationale

The primary purpose of the tool is violation detection. A confirmed violation must not be obscured by a parallel rule that failed to evaluate. A consumer that must treat incomplete evaluation as fatal can check `summary.error > 0` after reading the headline.

## Consequences

- An input that violates one rule and has a malformed value in another field produces headline FAIL (not ERROR). The error is recorded in `summary.error` and in the individual rule result.
- A contract with an unsupported rule kind (always INDETERMINATE) and a violated rule produces FAIL, not INDETERMINATE.
- Exit codes are unchanged: 0 PASS, 1 FAIL, 2 INDETERMINATE, 3 ERROR.

## Security implications

The earlier ordering (ERROR > FAIL) could be exploited: an attacker who can inject a malformed value into one field might suppress a FAIL headline for a semantic violation in another field. The current ordering eliminates this.

## Tests

`crates/meaningproof-core/tests/aggregation.rs` tests every sequence of up to four rule outcomes (340 sequences) against an oracle function written from the policy text. Run: `cargo test -p meaningproof-core --test aggregation --locked`.

## Revisit conditions

If a consumer requires the old behavior (ERROR > FAIL), it can check `summary.fail` and `summary.error` independently rather than relying on the headline. No protocol change is required.
