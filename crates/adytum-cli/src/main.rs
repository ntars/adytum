//! Command-line entry point for the Adytum runtime.
//!
//! Exit codes: `0` success, `1` runtime / syntax error or not-yet-available,
//! `2` usage error, `3` validation or benchmark gate failure.

use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const PARSE_SCHEMA: &str = "adytum.parse/v1";

const USAGE: &str = "\
adytum — MATLAB-compatible runtime (MIT)

Usage:
  adytum <command> [options]

Commands:
  run <file.m> [-- args...]   Run a script or function file (M2)
  eval \"<code>\"               Evaluate code and print the result (M2)
  repl                        Interactive session (M2)
  parse <file.m> [--json]     Parse a .m file and report diagnostics (M1)
  check <file.m>              Parse and report without executing (M1)
  oracle run --suite <name>   Run the differential truth-line harness (M2)
  bench --suite <name> --json Run a benchmark suite and print metrics
  version                     Print the version
  help                        Print this help

Options:
  -h, --help                  Print help
  -V, --version               Print version
";

const PARSE_USAGE: &str = "\
Usage: adytum parse <file.m> [--json]
       adytum check <file.m>

  --json    Print an adytum.parse/v1 report on one line

Exit codes: 0 parsed cleanly, 1 diagnostics reported, 2 usage error.
";

/// Subcommand registry: names that exist in the target CLI but are not
/// implemented yet, with the milestone that delivers them.
const STUBS: &[(&str, &str)] = &[
    ("run", "M2"),
    ("eval", "M2"),
    ("repl", "M2"),
    ("oracle", "M2"),
];

fn main() -> ExitCode {
    ExitCode::from(run(&std::env::args().skip(1).collect::<Vec<_>>()))
}

fn run(args: &[String]) -> u8 {
    let Some(command) = args.first().map(String::as_str) else {
        eprintln!("adytum: missing command\n\n{USAGE}");
        return 2;
    };

    match command {
        "-h" | "--help" | "help" => {
            print!("{USAGE}");
            0
        }
        "-V" | "--version" | "version" => {
            println!("adytum {VERSION}");
            0
        }
        "bench" => bench(&args[1..]),
        "parse" => parse_command(&args[1..], false),
        "check" => parse_command(&args[1..], true),
        other => {
            if let Some((_, milestone)) = STUBS.iter().find(|(name, _)| *name == other) {
                if args[1..].iter().any(|a| a == "-h" || a == "--help") {
                    println!(
                        "adytum {other}: scheduled for {milestone} (not available in {VERSION})"
                    );
                    return 0;
                }
                eprintln!(
                    "adytum: '{other}' is not available in {VERSION} (scheduled for {milestone})"
                );
                return 1;
            }
            eprintln!("adytum: unknown command '{other}'\n\n{USAGE}");
            2
        }
    }
}

fn bench(args: &[String]) -> u8 {
    let mut suite: Option<&str> = None;
    let mut json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!(
                    "Usage: adytum bench --suite <name> [--json]\n\nSuites: {}",
                    adytum_bench::SUITES.join(", ")
                );
                return 0;
            }
            "--json" => json = true,
            "--suite" => {
                i += 1;
                match args.get(i) {
                    Some(value) => suite = Some(value.as_str()),
                    None => {
                        eprintln!("adytum bench: --suite requires a value");
                        return 2;
                    }
                }
            }
            other => {
                eprintln!("adytum bench: unexpected argument '{other}'");
                return 2;
            }
        }
        i += 1;
    }

    let Some(suite) = suite else {
        eprintln!(
            "adytum bench: missing --suite <name> (available: {})",
            adytum_bench::SUITES.join(", ")
        );
        return 2;
    };

    match adytum_bench::run_suite(suite) {
        Ok(report) => {
            if json {
                println!("{report}");
            } else {
                println!("suite: {suite}\nreport: {report}");
            }
            0
        }
        Err(error) => {
            eprintln!("adytum bench: {error}");
            if error.kind() == "runtime" && error.to_string().contains("Adytum:UnknownSuite") {
                2
            } else {
                1
            }
        }
    }
}

/// Handles `adytum parse` and `adytum check`.
fn parse_command(args: &[String], check: bool) -> u8 {
    let mut file: Option<&str> = None;
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{PARSE_USAGE}");
                return 0;
            }
            "--json" => json = true,
            other if other.starts_with('-') => {
                eprintln!("adytum parse: unknown option '{other}'");
                return 2;
            }
            other => {
                if file.is_some() {
                    eprintln!("adytum parse: unexpected extra argument '{other}'");
                    return 2;
                }
                file = Some(other);
            }
        }
    }
    let Some(file) = file else {
        eprintln!("adytum parse: missing input file\n\n{PARSE_USAGE}");
        return 2;
    };
    let source = match std::fs::read_to_string(file) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("adytum parse: cannot read '{file}': {error}");
            return 1;
        }
    };
    let result = adytum_syntax::parse(&source);
    if json {
        println!("{}", parse_report_json(file, &result));
    } else if check {
        if result.ast_ok() {
            println!("ok: {file}");
        } else {
            print_diagnostics(file, &result);
        }
    } else {
        print_diagnostics(file, &result);
    }
    if result.ast_ok() { 0 } else { 1 }
}

fn parse_report_json(file: &str, result: &adytum_syntax::ParseResult) -> String {
    let diagnostics: Vec<serde_json::Value> = result
        .diagnostics
        .iter()
        .map(|d| {
            serde_json::json!({
                "offset": d.offset,
                "length": d.length,
                "code": d.code,
                "message": d.message,
            })
        })
        .collect();
    let report = serde_json::json!({
        "schema": PARSE_SCHEMA,
        "file": file,
        "ast_ok": result.ast_ok(),
        "diagnostics": diagnostics,
    });
    report.to_string()
}

fn print_diagnostics(file: &str, result: &adytum_syntax::ParseResult) {
    for d in &result.diagnostics {
        println!("{file}:{}: {}: {}", d.offset, d.code, d.message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_flag_prints_name_and_version() {
        assert_eq!(run(&["--version".to_string()]), 0);
    }

    #[test]
    fn missing_command_is_usage_error() {
        assert_eq!(run(&[]), 2);
    }

    #[test]
    fn unknown_command_is_usage_error() {
        assert_eq!(run(&["frobnicate".to_string()]), 2);
    }

    #[test]
    fn known_stub_reports_runtime_exit_code() {
        assert_eq!(run(&["run".to_string(), "a.m".to_string()]), 1);
    }

    #[test]
    fn bench_requires_suite() {
        assert_eq!(run(&["bench".to_string()]), 2);
    }

    #[test]
    fn bench_smoke_succeeds() {
        assert_eq!(
            run(&[
                "bench".to_string(),
                "--suite".to_string(),
                "smoke".to_string(),
                "--json".to_string()
            ]),
            0
        );
    }

    #[test]
    fn parse_without_file_is_usage_error() {
        assert_eq!(run(&["parse".to_string()]), 2);
        assert_eq!(run(&["check".to_string()]), 2);
    }

    #[test]
    fn parse_missing_file_is_runtime_error() {
        assert_eq!(
            run(&["parse".to_string(), "/nonexistent/file.m".to_string()]),
            1
        );
    }
}
