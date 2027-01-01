//! RT-09f: --trace-errors and err.stack carry file:line:col.
use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_adytum")
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("adytum-trace-{}-{}", std::process::id(), tag));
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::create_dir_all(&d);
    d
}

#[test]
fn trace_errors_include_file_line_col() {
    let d = tmp("trace");
    std::fs::write(
        d.join("helper.m"),
        "function helper()\n  error('X:id', 'boom');\nend\n",
    )
    .unwrap();
    std::fs::write(d.join("main.m"), "helper()\n").unwrap();
    let out = Command::new(bin())
        .current_dir(&d)
        .args(["--trace-errors", "run", "main.m"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("helper.m:2"),
        "trace missing helper.m:2: {err}"
    );
    assert!(err.contains("main.m:1"), "trace missing main.m:1: {err}");
    assert!(
        err.contains("at helper ("),
        "trace missing frame helper: {err}"
    );
}

#[test]
fn err_stack_has_file_line_col() {
    let d = tmp("stack");
    std::fs::write(
        d.join("helper.m"),
        "function helper()\n  error('X:id', 'boom');\nend\n",
    )
    .unwrap();
    std::fs::write(
        d.join("tryit.m"),
        "try\n  helper()\ncatch e\n  fprintf('name=%s line=%d file=%s col=%d\\n', e.stack(1).name, e.stack(1).line, e.stack(1).file, e.stack(1).column);\nend\n",
    )
    .unwrap();
    let out = Command::new(bin())
        .current_dir(&d)
        .args(["run", "tryit.m"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("name=helper"), "stack name wrong: {text}");
    assert!(text.contains("line=2"), "stack line wrong: {text}");
    assert!(text.contains("helper.m"), "stack file wrong: {text}");
    assert!(text.contains("col=3"), "stack col wrong: {text}");
}
