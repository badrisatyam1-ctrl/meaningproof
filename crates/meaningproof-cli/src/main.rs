//! Command-line adapter: reads files, calls the verification core, prints the report.
//!
//! Exit codes: 0 PASS, 1 FAIL, 2 INDETERMINATE, 3 ERROR, 64 usage error,
//! 66 an input file could not be read.

use meaningproof_core::{verify, Disclosure, Options};
use std::fs::File;
use std::io::Read;
use std::process::ExitCode;

const USAGE: &str = "usage: meaningproof verify --contract <file> --source <file> --target <file> [--max-input-bytes <n>] [--include-values]";

struct Args {
    contract: String,
    source: String,
    target: String,
    options: Options,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    if args.next().as_deref() != Some("verify") {
        return Err("expected the subcommand \"verify\"".into());
    }
    let (mut contract, mut source, mut target) = (None, None, None);
    let mut options = Options::default();
    while let Some(flag) = args.next() {
        if flag == "--include-values" {
            options.disclosure = Disclosure::Full;
            continue;
        }
        let value = args
            .next()
            .ok_or_else(|| format!("missing value for {flag}"))?;
        match flag.as_str() {
            "--contract" => contract = Some(value),
            "--source" => source = Some(value),
            "--target" => target = Some(value),
            "--max-input-bytes" => {
                options.limits.max_input_bytes = value
                    .parse()
                    .map_err(|_| "--max-input-bytes must be a non-negative integer".to_owned())?;
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(Args {
        contract: contract.ok_or("--contract is required")?,
        source: source.ok_or("--source is required")?,
        target: target.ok_or("--target is required")?,
        options,
    })
}

/// Reads at most `max + 1` bytes so an oversized file is detected without loading all of it.
fn read_bounded(path: &str, max: usize) -> std::io::Result<Vec<u8>> {
    let mut buffer = Vec::new();
    let limit = u64::try_from(max).unwrap_or(u64::MAX).saturating_add(1);
    File::open(path)?.take(limit).read_to_end(&mut buffer)?;
    Ok(buffer)
}

fn main() -> ExitCode {
    let args = match parse_args(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(message) => {
            eprintln!("error: {message}\n{USAGE}");
            return ExitCode::from(64);
        }
    };
    let max = args.options.limits.max_input_bytes;
    let mut inputs = Vec::new();
    for path in [&args.contract, &args.source, &args.target] {
        match read_bounded(path, max) {
            Ok(bytes) => inputs.push(bytes),
            Err(err) => {
                eprintln!("error: cannot read {path}: {err}");
                return ExitCode::from(66);
            }
        }
    }
    let report = verify(&inputs[0], &inputs[1], &inputs[2], args.options);
    print!("{}", report.to_json());
    ExitCode::from(report.outcome.exit_code())
}
