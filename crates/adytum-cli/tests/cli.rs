//! CLI contract tests for the `adytum` binary.

use std::process::Command;

fn adytum() -> Command {
    Command::new(env!("CARGO_BIN_EXE_adytum"))
}

#[test]
fn version_prints_name_and_version() {
    let output = adytum().arg("--version").output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        stdout.trim(),
        format!("adytum {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn help_exits_zero_and_lists_commands() {
    let output = adytum().arg("--help").output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    for command in ["run", "eval", "repl", "parse", "bench", "oracle"] {
        assert!(stdout.contains(command), "help should mention {command}");
    }
}

#[test]
fn missing_command_is_usage_error() {
    let output = adytum().output().unwrap();
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn unknown_command_is_usage_error() {
    let output = adytum().arg("frobnicate").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unknown command"));
}

#[test]
fn unimplemented_command_exits_one_with_milestone() {
    let output = adytum().args(["eval", "1 + 1"]).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("not available"), "stderr was: {stderr}");
    assert!(
        stderr.contains("M2"),
        "stderr should name the milestone: {stderr}"
    );
}

#[test]
fn bench_smoke_emits_valid_json_report() {
    let output = adytum()
        .args(["bench", "--suite", "smoke", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.lines().count(), 1, "report must be one line");
    assert!(stdout.contains("\"schema\":\"adytum.bench/v1\""));
    assert!(stdout.contains("\"suite\":\"smoke\""));
    assert!(stdout.contains("\"pass_rate\""));
    assert!(stdout.contains("\"cases_passed\""));
}

#[test]
fn bench_unknown_suite_is_usage_error() {
    let output = adytum()
        .args(["bench", "--suite", "nope"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn bench_without_suite_is_usage_error() {
    let output = adytum().arg("bench").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
}
