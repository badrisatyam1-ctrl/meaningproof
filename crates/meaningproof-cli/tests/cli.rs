#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::path::PathBuf;
use std::process::Command;

fn example(relative: &str) -> String {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "..",
        "..",
        "examples",
        "finance",
        relative,
    ]
    .iter()
    .collect();
    path.to_string_lossy().into_owned()
}

fn run(contract: &str, target: &str, extra: &[&str]) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_meaningproof"))
        .args([
            "verify",
            "--contract",
            &example(contract),
            "--source",
            &example("source.json"),
            "--target",
            &example(target),
        ])
        .args(extra)
        .output()
        .unwrap();
    (out.status.code(), String::from_utf8(out.stdout).unwrap())
}

#[test]
fn exit_codes_follow_the_outcome() {
    assert_eq!(run("contract.json", "targets/pass.json", &[]).0, Some(0));
    assert_eq!(
        run("contract.json", "targets/fail-sign.json", &[]).0,
        Some(1)
    );
    assert_eq!(
        run("contract-unsupported.json", "targets/pass.json", &[]).0,
        Some(2)
    );
    assert_eq!(
        run("contract.json", "targets/error-duplicate-key.json", &[]).0,
        Some(3)
    );
}

#[test]
fn report_is_json_on_stdout() {
    let (_, stdout) = run("contract.json", "targets/fail-currency.json", &[]);
    let value: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(value["outcome"], "FAIL");
    assert_eq!(value["results"][1]["code"], "CURRENCY_MISMATCH");
}

#[test]
fn size_limit_flag_is_enforced() {
    let (code, stdout) = run(
        "contract.json",
        "targets/pass.json",
        &["--max-input-bytes", "10"],
    );
    assert_eq!(code, Some(3));
    assert!(stdout.contains("INPUT_TOO_LARGE"));
}

#[test]
fn usage_and_io_errors_use_distinct_exit_codes() {
    let bin = env!("CARGO_BIN_EXE_meaningproof");
    assert_eq!(Command::new(bin).status().unwrap().code(), Some(64));
    let missing = Command::new(bin)
        .args([
            "verify",
            "--contract",
            "/nonexistent/a",
            "--source",
            "/nonexistent/b",
            "--target",
            "/nonexistent/c",
        ])
        .status()
        .unwrap();
    assert_eq!(missing.code(), Some(66));
}

#[test]
fn values_are_redacted_by_default_and_disclosed_on_request() {
    let (_, redacted) = run("contract.json", "targets/fail-scaling.json", &[]);
    let (_, full) = run(
        "contract.json",
        "targets/fail-scaling.json",
        &["--include-values"],
    );
    let redacted: serde_json::Value = serde_json::from_str(&redacted).unwrap();
    let full: serde_json::Value = serde_json::from_str(&full).unwrap();
    assert_eq!(redacted["disclosure"], "redacted");
    assert!(redacted["results"][1].get("target_value").is_none());
    assert_eq!(full["disclosure"], "full");
    assert_eq!(full["results"][1]["target_value"], "1250.00 USD");
    assert_eq!(redacted["outcome"], full["outcome"]);
}
