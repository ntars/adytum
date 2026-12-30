//! RT-09e: `which`, `doc` and `help -full`.
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_adytum")
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn which_doc_and_help_full() {
    let o = Command::new(bin())
        .args(["eval", "disp(which('besselj')); disp(which('_zzz'))"])
        .output()
        .unwrap();
    assert!(o.status.success());
    let text = String::from_utf8_lossy(&o.stdout);
    assert!(
        text.contains("stdlib/besselj.m"),
        "which .m path missing: {text}"
    );
    assert!(
        text.contains("not found"),
        "which missing not found: {text}"
    );

    let o = Command::new(bin())
        .current_dir(repo())
        .args(["doc", "sin"])
        .output()
        .unwrap();
    assert!(o.status.success());
    let text = String::from_utf8_lossy(&o.stdout);
    assert!(text.contains("docs/manual/"), "doc path missing: {text}");

    let o = Command::new(bin())
        .current_dir(repo())
        .args(["help", "-full", "plot"])
        .output()
        .unwrap();
    assert!(o.status.success());
    let text = String::from_utf8_lossy(&o.stdout);
    assert!(
        text.contains("03-plotting"),
        "help -full chapter missing: {text}"
    );

    let o = Command::new(bin()).args(["help", "sin"]).output().unwrap();
    assert!(o.status.success());
    let text = String::from_utf8_lossy(&o.stdout);
    assert!(text.contains("正弦"), "help sin text missing: {text}");
}
