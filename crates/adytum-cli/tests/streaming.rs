//! RT-09a: stdout emitted before an error must not be lost.
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_adytum")
}

#[test]
fn stdout_before_error_is_kept() {
    let out = Command::new(bin())
        .args(["eval", "disp('before'); error('boom')"])
        .output()
        .expect("run eval");
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stdout.contains("before"), "stdout was {stdout:?}");
    assert!(stderr.contains("boom"), "stderr was {stderr:?}");
    assert!(!stderr.contains("Adytum:Error"), "stderr was {stderr:?}");
}

#[test]
fn run_file_stdout_before_error_and_normal_output() {
    let dir = std::env::temp_dir().join(format!("adytum-stream-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let f = dir.join("err.m");
    std::fs::write(&f, "disp('line one');\ndisp(2);\nerror('later');\n").unwrap();
    let out = Command::new(bin())
        .args(["run", f.to_str().unwrap()])
        .output()
        .expect("run file");
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stdout.contains("line one") && stdout.contains('2'),
        "stdout {stdout:?}"
    );
    assert!(stderr.contains("later"), "stderr {stderr:?}");
    // Normal (no error) output still reaches stdout.
    let out = Command::new(bin())
        .args(["eval", "disp(5)"])
        .output()
        .expect("run eval");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "5");
    let _ = std::fs::remove_dir_all(&dir);
}
