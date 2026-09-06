use std::fs;
use std::process::ExitCode;

use nonces::analyze;
use nonces::errors::NonceError;
use nonces::log::parse_log;

struct Args {
    path: String,
    address: String,
}

fn usage() -> &'static str {
    "usage: nonces <log.jsonl> --address <addr>\n\n\
     exit codes: 0 clean, 1 gaps or duplicates, 2 bad input"
}

fn parse_args(argv: &[String]) -> Result<Args, NonceError> {
    let mut path: Option<String> = None;
    let mut address: Option<String> = None;
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--address" | "-a" => {
                let value = argv
                    .get(i + 1)
                    .ok_or(NonceError::MissingValue("--address"))?;
                address = Some(value.clone());
                i += 2;
            }
            "--help" | "-h" => {
                println!("{}", usage());
                std::process::exit(0);
            }
            other if other.starts_with('-') => {
                return Err(NonceError::UnknownFlag(other.to_string()));
            }
            other => {
                if path.is_some() {
                    return Err(NonceError::UnknownFlag(other.to_string()));
                }
                path = Some(other.to_string());
                i += 1;
            }
        }
    }
    Ok(Args {
        path: path.ok_or(NonceError::NoInput)?,
        address: address.ok_or(NonceError::MissingValue("--address"))?,
    })
}

fn run(argv: &[String]) -> Result<bool, NonceError> {
    let args = parse_args(argv)?;
    let text = fs::read_to_string(&args.path)
        .map_err(|_| NonceError::ReadFailed(args.path.clone()))?;
    let records = parse_log(&text)?;
    let report = analyze(&records, &args.address)?;
    print!("{}", report.render());
    Ok(!report.has_gaps() && report.duplicates.is_empty() && report.regressions == 0)
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match run(&argv) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}
