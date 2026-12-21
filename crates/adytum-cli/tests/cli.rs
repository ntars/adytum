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
fn oracle_missing_suite_is_usage_error() {
    let output = adytum().args(["oracle", "run"]).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn oracle_runs_core_suite_against_goldens() {
    let output = adytum()
        .args(["oracle", "run", "--suite", "core", "--json"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("adytum.oracle/v1"), "stdout was: {stdout}");
}

#[test]
fn eval_prints_answer() {
    let output = adytum().args(["eval", "1 + 2"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("ans ="), "stdout was: {stdout}");
    assert!(stdout.contains("3"), "stdout was: {stdout}");
}

#[test]
fn eval_suppressed_output_is_empty() {
    let output = adytum().args(["eval", "1 + 2;"]).output().unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "");
}

#[test]
fn eval_runtime_error_exits_one() {
    let output = adytum()
        .args(["eval", "unknown_fn_xyz()"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("UndefinedFunction"), "stderr was: {stderr}");
}

#[test]
fn run_executes_a_script_file() {
    let path = write_temp("run.m", "x = 2 + 2\nx\n");
    let output = adytum()
        .args(["run", path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("4"), "stdout was: {stdout}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn run_missing_file_exits_one() {
    let output = adytum()
        .args(["run", "/nonexistent/nope.m"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn repl_keeps_workspace_between_lines() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_adytum"))
        .arg("repl")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        let stdin = child.stdin.as_mut().unwrap();
        write!(stdin, "x = 40\nx + 2\nquit\n").unwrap();
    }
    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("42"), "stdout was: {stdout}");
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

#[test]
fn mlx_pack_extract_and_run() {
    let dir = std::env::temp_dir().join(format!("adytum-cli-mlx-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let script = dir.join("script.m");
    std::fs::write(&script, "x = 2 + 3;\ndisp(x);\n").unwrap();
    let mlx = dir.join("script.mlx");
    let packed = adytum()
        .args([
            "mlx",
            "pack",
            script.to_str().unwrap(),
            mlx.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(packed.status.success(), "pack failed: {:?}", packed);
    let extracted = adytum()
        .args(["mlx", "extract", mlx.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(extracted.status.success());
    let text = String::from_utf8_lossy(&extracted.stdout);
    assert!(text.contains("disp(x)"), "extracted: {text}");
    let run = adytum()
        .args(["run", mlx.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(run.status.success(), "run failed: {:?}", run);
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(out.contains('5'), "run output: {out}");
    let _ = std::fs::remove_dir_all(&dir);
}
