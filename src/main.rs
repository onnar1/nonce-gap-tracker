use std::env;
use std::fs;
use std::process::ExitCode;

use nonce_tracker::{analyze, parse_log};

struct Options {
    path: String,
    address: String,
    strict: bool,
}

fn parse_args(args: Vec<String>) -> Result<Options, String> {
    let mut path: Option<String> = None;
    let mut address: Option<String> = None;
    let mut strict = false;
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--address" | "-a" => {
                address = Some(iter.next().ok_or("--address needs a value")?);
            }
            "--strict" => strict = true,
            "--help" | "-h" => return Err("usage".to_string()),
            other if other.starts_with('-') => {
                return Err(format!("unknown flag: {other}"));
            }
            other => {
                if path.is_some() {
                    return Err("only one log file at a time".to_string());
                }
                path = Some(other.to_string());
            }
        }
    }

    Ok(Options {
        path: path.ok_or("missing log path")?,
        address: address.ok_or("missing --address")?,
        strict,
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let options = match parse_args(args) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("nonces: {message}");
            eprintln!("usage: nonces <txs.jsonl> --address <0x...> [--strict]");
            return ExitCode::from(2);
        }
    };

    let text = match fs::read_to_string(&options.path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("nonces: cannot read {}: {err}", options.path);
            return ExitCode::from(2);
        }
    };

    let (records, skipped) = parse_log(&text);
    let report = analyze(&options.address, &records);
    print!("{}", report.render());
    if skipped > 0 {
        eprintln!("skipped {skipped} unparsable lines");
    }

    if options.strict && !report.is_clean() {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
