//! Command-line entry point for the Adytum runtime.
//!
//! Exit codes: `0` success, `1` runtime / not-yet-available, `2` usage error,
//! `3` validation or benchmark gate failure.

use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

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
  oracle run --suite <name>   Run the differential truth-line harness (M3)
  bench --suite <name> --json Run a benchmark suite and print metrics
  version                     Print the version
  help                        Print this help

Options:
  -h, --help                  Print help
  -V, --version               Print version
";

/// Subcommand registry: names that exist in the target CLI but are not
/// implemented in the M0 skeleton, with the milestone that delivers them.
const STUBS: &[(&str, &str)] = &[
    ("run", "M2"),
    ("eval", "M2"),
    ("repl", "M2"),
    ("parse", "M1"),
    ("check", "M1"),
    ("oracle", "M3"),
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
}
