#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;
use common::{example, monetary_contract};
use meaningproof_core::{verify, ErrorCode, Limits, Outcome};

fn error_code(contract: &[u8], source: &[u8], target: &[u8], limits: Limits) -> ErrorCode {
    let r = verify(contract, source, target, limits);
    assert_eq!(r.outcome, Outcome::Error, "{}", r.to_json());
    r.error.unwrap().code
}

fn good_contract() -> Vec<u8> {
    example("finance/contract.json")
}
fn good_source() -> Vec<u8> {
    example("finance/source.json")
}
fn good_target() -> Vec<u8> {
    example("finance/targets/pass.json")
}

#[test]
fn malformed_json_in_each_input() {
    let l = Limits::default();
    for bad in [
        &b"{"[..],
        b"",
        b"nul",
        b"{\"a\":1,}",
        b"[1,]",
        b"\xEF\xBB\xBF{}",
    ] {
        assert_eq!(
            error_code(&good_contract(), &good_source(), bad, l),
            ErrorCode::InvalidJson
        );
        assert_eq!(
            error_code(&good_contract(), bad, &good_target(), l),
            ErrorCode::InvalidJson
        );
        assert_eq!(
            error_code(bad, &good_source(), &good_target(), l),
            ErrorCode::InvalidJson
        );
    }
}

#[test]
fn trailing_content_is_rejected() {
    let l = Limits::default();
    assert_eq!(
        error_code(&good_contract(), &good_source(), b"{} {}", l),
        ErrorCode::InvalidJson
    );
}

#[test]
fn invalid_utf8_is_rejected() {
    let l = Limits::default();
    assert_eq!(
        error_code(&good_contract(), &good_source(), b"{\"a\":\"\xFF\"}", l),
        ErrorCode::InvalidEncoding
    );
}

#[test]
fn lone_surrogate_escape_is_rejected() {
    let l = Limits::default();
    assert_eq!(
        error_code(&good_contract(), &good_source(), br#"{"a":"\ud800"}"#, l),
        ErrorCode::InvalidJson
    );
}

#[test]
fn duplicate_keys_including_escaped_forms_are_rejected() {
    let l = Limits::default();
    for dup in [
        &br#"{"id":"a","id":"b"}"#[..],
        br#"{"i\u0064":"a","id":"b"}"#,
        br#"{"x":{"k":1,"k":2}}"#,
    ] {
        assert_eq!(
            error_code(&good_contract(), &good_source(), dup, l),
            ErrorCode::DuplicateKey
        );
    }
}

#[test]
fn deep_nesting_is_rejected_without_crashing() {
    let l = Limits::default();
    let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    assert_eq!(
        error_code(&good_contract(), &good_source(), deep.as_bytes(), l),
        ErrorCode::NestingTooDeep
    );
}

#[test]
fn oversized_inputs_are_rejected() {
    let l = Limits {
        max_input_bytes: 64,
    };
    let big = vec![b' '; 65];
    assert_eq!(
        error_code(&good_contract(), &good_source(), &good_target(), l),
        ErrorCode::InputTooLarge
    );
    assert_eq!(
        error_code(&big, &good_source(), &good_target(), l),
        ErrorCode::InputTooLarge
    );
}

#[test]
fn non_integer_numbers_are_rejected() {
    let l = Limits::default();
    for n in [
        "1.5",
        "1e3",
        "-0",
        "18446744073709551616",
        "-9223372036854775809",
        "0.0",
    ] {
        let doc = format!(r#"{{"x":{n}}}"#);
        assert_eq!(
            error_code(&good_contract(), &good_source(), doc.as_bytes(), l),
            ErrorCode::UnsupportedNumber,
            "{n}"
        );
    }
}

#[test]
fn invalid_contracts_are_errors() {
    let l = Limits::default();
    let cases: Vec<(String, ErrorCode)> = vec![
        (r#"{"format":"x","version":"0.1.0","id":"a","rules":[]}"#.into(), ErrorCode::InvalidContract),
        (r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"a","rules":[]}"#.into(), ErrorCode::InvalidContract),
        (r#"{"format":"meaningproof.semantic-contract","version":"9.9.9","id":"a","rules":[]}"#.into(), ErrorCode::UnsupportedContractVersion),
        (r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"a","rules":[{"kind":"nope","id":"x"}]}"#.into(), ErrorCode::InvalidContract),
        (r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"a","extra":1,"rules":[]}"#.into(), ErrorCode::InvalidContract),
        (r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"a","rules":[
            {"kind":"identity","id":"x","source":"/a","target":"/a"},
            {"kind":"identity","id":"x","source":"/a","target":"/a"}]}"#.into(), ErrorCode::InvalidContract),
        (r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"a","rules":[
            {"kind":"identity","id":"x","source":"a","target":"/a"}]}"#.into(), ErrorCode::InvalidContract),
        (r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"a","rules":[
            {"kind":"identity","id":"x","source":"/a~2","target":"/a"}]}"#.into(), ErrorCode::InvalidContract),
        (monetary_contract(r#","rounding":{"mode":"half_even","scale":99}"#), ErrorCode::InvalidContract),
        (monetary_contract(r#","rounding":{"mode":"floor","scale":2}"#), ErrorCode::InvalidContract),
        (monetary_contract(r#","unknown":true"#), ErrorCode::InvalidContract),
        (monetary_contract("").replace(r#""exponent":2"#, r#""exponent":19"#), ErrorCode::InvalidContract),
    ];
    for (contract, expected) in cases {
        assert_eq!(
            error_code(contract.as_bytes(), &good_source(), &good_target(), l),
            expected,
            "{contract}"
        );
    }
}

#[test]
fn contract_with_too_many_rules_is_rejected() {
    let rule = r#"{"kind":"identity","id":"ID","source":"/a","target":"/a"}"#;
    let rules: Vec<String> = (0..1001)
        .map(|i| rule.replace("ID", &format!("r{i}")))
        .collect();
    let contract = format!(
        r#"{{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"a","rules":[{}]}}"#,
        rules.join(",")
    );
    assert_eq!(
        error_code(contract.as_bytes(), b"{}", b"{}", Limits::default()),
        ErrorCode::InvalidContract
    );
}

#[test]
<<<<<<< Updated upstream
=======
fn contract_with_exactly_max_rules_is_accepted() {
    let rule = r#"{"kind":"identity","id":"ID","source":"/a","target":"/a"}"#;
    let rules: Vec<String> = (0..1000)
        .map(|i| rule.replace("ID", &format!("r{i}")))
        .collect();
    let contract = format!(
        r#"{{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"a","rules":[{}]}}"#,
        rules.join(",")
    );
    let report = verify(contract.as_bytes(), b"{}", b"{}", Limits::default());
    assert_ne!(report.error.map(|e| e.code), Some(ErrorCode::InvalidContract));
}

#[test]
fn each_input_accepts_the_exact_size_limit_and_rejects_one_more_byte() {
    let cases = [
        ("contract", good_contract(), good_source(), good_target()),
        ("source", good_source(), good_contract(), good_target()),
        ("target", good_target(), good_contract(), good_source()),
    ];
    for (name, input, other_a, other_b) in cases {
        let mut exact = input.clone();
        exact.extend(std::iter::repeat_n(b' ', 8));
        let limits = Limits { max_input_bytes: exact.len() };
        let report = match name {
            "contract" => verify(&exact, &other_a, &other_b, limits),
            "source" => verify(&other_a, &exact, &other_b, limits),
            _ => verify(&other_a, &other_b, &exact, limits),
        };
        assert_ne!(report.error.map(|e| e.code), Some(ErrorCode::InputTooLarge), "{name}");
        exact.push(b' ');
        let report = match name {
            "contract" => verify(&exact, &other_a, &other_b, limits),
            "source" => verify(&other_a, &exact, &other_b, limits),
            _ => verify(&other_a, &other_b, &exact, limits),
        };
        assert_eq!(report.error.map(|e| e.code), Some(ErrorCode::InputTooLarge), "{name}");
    }
}

#[test]
>>>>>>> Stashed changes
fn pointers_cannot_escape_the_document() {
    // A syntactically valid pointer to a nonexistent path is simply absent, not an error.
    let c = r#"{"format":"meaningproof.semantic-contract","version":"0.1.0","id":"a","rules":[
        {"kind":"identity","id":"x","source":"/../etc","target":"/__proto__/x"}]}"#;
    let r = verify(c.as_bytes(), b"{}", b"{}", Limits::default());
    assert_eq!(r.outcome, Outcome::Fail);
}

#[test]
fn contract_substitution_changes_the_reported_contract_identity() {
    let r = verify(
        &good_contract(),
        &good_source(),
        &good_target(),
        Limits::default(),
    );
    assert_eq!(
        r.contract.unwrap().id,
        "example.finance.payment-minor-to-decimal"
    );
}
