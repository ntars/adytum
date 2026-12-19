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

fn write_temp(name: &str, contents: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("adytum-{}-{name}", std::process::id()));
    std::fs::write(&path, contents).unwrap();
    path
}

#[test]
fn parse_json_reports_success() {
    let path = write_temp("ok.m", "function y = f(x)\n  y = x + 1;\nend\n");
    let output = adytum()
        .args(["parse", path.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.lines().count(), 1);
    let report: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(report["schema"], "adytum.parse/v1");
    assert_eq!(report["ast_ok"], true);
    assert_eq!(report["diagnostics"].as_array().unwrap().len(), 0);
    assert!(report["file"].as_str().unwrap().ends_with("ok.m"));
    let _ = std::fs::remove_file(path);
}

#[test]
fn parse_json_reports_diagnostics_and_exits_one() {
    let path = write_temp("bad.m", "x = [1, 2;\n");
    let output = adytum()
        .args(["parse", path.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let report: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(report["ast_ok"], false);
    let diagnostics = report["diagnostics"].as_array().unwrap();
    assert!(!diagnostics.is_empty());
    for field in ["offset", "length", "code", "message"] {
        assert!(diagnostics[0].get(field).is_some(), "missing {field}");
    }
    let _ = std::fs::remove_file(path);
}

#[test]
fn check_accepts_valid_file_and_rejects_invalid_file() {
    let good = write_temp("check-ok.m", "x = 1;\ny = x + 2;\n");
    let ok = adytum()
        .args(["check", good.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(ok.status.code(), Some(0));
    let _ = std::fs::remove_file(good);

    let bad = write_temp("check-bad.m", "if x\n  y = 1;\n");
    let failed = adytum()
        .args(["check", bad.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(failed.status.code(), Some(1));
    let _ = std::fs::remove_file(bad);
}

#[test]
fn parse_requires_a_file_argument() {
    let output = adytum().arg("parse").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
}
