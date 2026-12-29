//! CLI subcommand sweep: run the built `adytum` binary across subcommands so
//! the CLI/oracle/bench/format code paths are exercised end to end.
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_adytum")
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("adytum-cli-sweep-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::create_dir_all(&d);
    d
}

fn run(args: &[&str]) -> Output {
    Command::new(bin())
        .args(args)
        .output()
        .expect("spawn adytum")
}

fn run_in(dir: &Path, args: &[&str]) -> Output {
    Command::new(bin())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("spawn adytum")
}

#[test]
fn help_and_version() {
    for a in ["--version", "version", "--help", "help"] {
        let o = run(&[a]);
        assert!(!o.stdout.is_empty() || !o.stderr.is_empty(), "{a}");
    }
    let o = run(&[]);
    assert!(!o.stderr.is_empty());
}

#[test]
fn eval_parse_check_fmt_lint() {
    let d = tmp("src");
    let f = d.join("ok.m");
    std::fs::write(&f, "x = 1;\ny = x + 2;\n").unwrap();
    let bad = d.join("bad.m");
    std::fs::write(&bad, "x = [1 2\n").unwrap();

    let o = run(&["eval", "disp(2+3)"]);
    assert!(String::from_utf8_lossy(&o.stdout).contains('5'));
    let o = run(&["eval", "1+2"]);
    assert!(!o.stdout.is_empty());
    let o = run(&["eval", "x = [1 2"]);
    assert!(!o.stderr.is_empty() || o.status.code() != Some(0));
    let o = run(&["parse", f.to_str().unwrap()]);
    assert!(o.status.success());
    let o = run(&["check", f.to_str().unwrap()]);
    assert!(o.status.success());
    let o = run(&["parse", bad.to_str().unwrap()]);
    assert!(!o.status.success());
    let o = run(&["check", bad.to_str().unwrap()]);
    assert!(!o.status.success());
    let o = run(&["fmt", f.to_str().unwrap()]);
    let _ = o;
    let o = run(&["fmt", "--check", f.to_str().unwrap()]);
    let _ = o;
    let o = run(&["lint", f.to_str().unwrap()]);
    let _ = o;
    let o = run(&["lint", bad.to_str().unwrap()]);
    let _ = o;
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn run_scripts() {
    let d = tmp("run");
    let ok = d.join("ok.m");
    std::fs::write(&ok, "disp(1 + 1);\n").unwrap();
    let o = run(&["run", ok.to_str().unwrap()]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let err = d.join("err.m");
    std::fs::write(&err, "x = 1;\ndisp(missing_fn_abc(x));\n").unwrap();
    let o = run(&["--trace-errors", "run", err.to_str().unwrap()]);
    assert!(!o.status.success());
    let o = run(&["--jit", "off", "run", ok.to_str().unwrap()]);
    assert!(o.status.success());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn formats_and_mat_and_mlx() {
    let d = tmp("fmt");
    let samples: Vec<PathBuf> = [
        "fig/figure_sample.fig",
        "slx/sum_model.slx",
        "mlx/live_sample.mlx",
        "p/sample.p",
        "mlapp/app_sample.mlapp",
        "sldd/dict_sample.sldd",
    ]
    .iter()
    .map(|s| repo().join("corpus/formats").join(s))
    .collect();
    for p in &samples {
        let o = run(&["formats", "inspect", p.to_str().unwrap()]);
        assert!(!o.stdout.is_empty() || !o.stderr.is_empty());
        let out = d.join(format!("ext_{}", p.file_name().unwrap().to_string_lossy()));
        let o = run(&[
            "formats",
            "extract",
            p.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
        ]);
        assert!(!o.stdout.is_empty() || !o.stderr.is_empty());
    }
    let fig = repo().join("corpus/formats/fig/figure_sample.fig");
    let _ = run(&[
        "formats",
        "render",
        fig.to_str().unwrap(),
        d.join("out.svg").to_str().unwrap(),
    ]);
    let _ = run(&[
        "formats",
        "render",
        fig.to_str().unwrap(),
        d.join("out.png").to_str().unwrap(),
    ]);
    let p = repo().join("corpus/formats/p/sample.p");
    let _ = run(&["formats", "disasm", p.to_str().unwrap()]);
    let mlx = repo().join("corpus/formats/mlx/live_sample.mlx");
    let _ = run(&[
        "mlx",
        "extract",
        mlx.to_str().unwrap(),
        "-o",
        d.join("mlxout").to_str().unwrap(),
    ]);
    // create a mat file via eval then `mat ls`
    let mat = d.join("x.mat");
    let code = format!(
        "A = magic(3); s = 'hi'; save('{}', 'A', 's');",
        mat.display()
    );
    let o = run(&["eval", &code]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let o = run(&["mat", "ls", mat.to_str().unwrap()]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn oracle_suites_smoke() {
    let suites = [
        "core",
        "syntax",
        "syntax-errors",
        "formats",
        "gpu",
        "program",
        "sparse",
        "lang",
        "plot",
        "table",
        "io",
    ];
    let corpus = repo().join("corpus");
    let corpus_str = corpus.to_str().unwrap();
    for s in suites {
        let o = run(&[
            "oracle", "run", "--suite", s, "--corpus", corpus_str, "--json",
        ]);
        assert!(
            o.status.success(),
            "suite {s}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        let text = String::from_utf8_lossy(&o.stdout);
        assert!(text.contains("cases_total"), "suite {s} json missing");
    }
    let o = run(&["oracle", "run", "--suite", "nope", "--corpus", corpus_str]);
    assert!(!o.status.success());
    let o = run(&["oracle", "--help"]);
    let _ = o;
}

#[test]
fn bench_smoke_and_perf() {
    let o = run(&["bench", "--suite", "smoke", "--json"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let o = run(&["bench", "--suite", "perf", "--json"]);
    assert!(o.status.success());
    let o = run(&["bench", "--suite", "nope"]);
    assert!(!o.status.success());
    let o = run(&["bench", "--help"]);
    let _ = o;
}

#[test]
fn pkg_flow() {
    let d = tmp("pkg");
    let pkgdir = repo().join("packages/plotx");
    let o = run_in(&d, &["pkg", "pack", pkgdir.to_str().unwrap()]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let tgz = d.join("plotx-1.0.0.tgz");
    assert!(tgz.exists());
    let o = run_in(
        &d,
        &["pkg", "publish", "--dry-run", pkgdir.to_str().unwrap()],
    );
    assert!(o.status.success());
    let pref = d.join("prefix");
    let o = run_in(
        &d,
        &[
            "pkg",
            "install",
            tgz.to_str().unwrap(),
            "--prefix",
            pref.to_str().unwrap(),
        ],
    );
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let o = run_in(&d, &["pkg", "list", "--prefix", pref.to_str().unwrap()]);
    assert!(String::from_utf8_lossy(&o.stdout).contains("plotx"));
    let o = run_in(
        &d,
        &["pkg", "info", "plotx", "--prefix", pref.to_str().unwrap()],
    );
    assert!(o.status.success());
    let o = run_in(
        &d,
        &["pkg", "info", "nope", "--prefix", pref.to_str().unwrap()],
    );
    assert!(!o.status.success());
    let o = run_in(
        &d,
        &["pkg", "remove", "plotx", "--prefix", pref.to_str().unwrap()],
    );
    assert!(o.status.success());
    let idx = repo().join("registry/index.json");
    let pref2 = d.join("prefix2");
    let d2 = d.join("idxwork");
    let _ = std::fs::create_dir_all(&d2);
    let o = run_in(
        &d2,
        &[
            "pkg",
            "install",
            "plotx",
            "--from-index",
            idx.to_str().unwrap(),
            "--prefix",
            pref2.to_str().unwrap(),
        ],
    );
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let _ = run_in(&d, &["pkg", "--help"]);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn repl_and_lsp() {
    let mut child = Command::new(bin())
        .arg("repl")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn repl");
    use std::io::Write;
    if let Some(mut s) = child.stdin.take() {
        let _ = s.write_all(b"x = 2 + 3\ndisp(x)\n1 + 2\nexit\n");
    }
    let _ = child.wait_with_output();

    let mut child = Command::new(bin())
        .arg("lsp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn lsp");
    if let Some(mut s) = child.stdin.take() {
        let m1 = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
        let m2 = r#"{"jsonrpc":"2.0","id":2,"method":"shutdown"}"#;
        let m3 = r#"{"jsonrpc":"2.0","method":"exit"}"#;
        let body = format!(
            "Content-Length: {}\r\n\r\n{}Content-Length: {}\r\n\r\n{}Content-Length: {}\r\n\r\n{}",
            m1.len(),
            m1,
            m2.len(),
            m2,
            m3.len(),
            m3
        );
        let _ = s.write_all(body.as_bytes());
    }
    let out = child.wait_with_output().expect("lsp wait");
    assert!(String::from_utf8_lossy(&out.stdout).contains("capabilities"));
}
