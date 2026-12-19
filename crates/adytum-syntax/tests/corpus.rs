//! Gate test: every syntax corpus case parses as its manifest expects.

use std::path::{Path, PathBuf};

fn corpus_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus")
}

#[test]
fn all_syntax_corpus_cases_behave_as_expected() {
    let dir = corpus_dir().join("cases/syntax");
    let mut count = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("m") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let result = adytum_syntax::parse(&source);
        assert!(
            result.ast_ok(),
            "valid case {} produced diagnostics: {:?}",
            path.display(),
            result.diagnostics
        );
        count += 1;
    }
    assert!(
        count >= 20,
        "expected a substantial syntax corpus, found {count}"
    );
}

#[test]
fn all_syntax_error_cases_produce_diagnostics() {
    let dir = corpus_dir().join("cases/syntax-errors");
    let mut count = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("m") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let result = adytum_syntax::parse(&source);
        assert!(
            !result.ast_ok(),
            "error case {} parsed without diagnostics",
            path.display()
        );
        for diagnostic in &result.diagnostics {
            assert!(
                diagnostic.code.starts_with("A1") || diagnostic.code.starts_with("A2"),
                "unexpected code {:?}",
                diagnostic.code
            );
        }
        count += 1;
    }
    assert!(count >= 5, "expected at least 5 error cases, found {count}");
}

#[test]
fn lexer_never_panics_on_corpus_bytes() {
    let dir = corpus_dir().join("cases");
    let mut count = 0;
    for path in walk(&dir) {
        if path.extension().and_then(|e| e.to_str()) != Some("m") {
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        let lossy = String::from_utf8_lossy(&bytes);
        let _ = adytum_syntax::lex(&lossy);
        let _ = adytum_syntax::parse(&lossy);
        for cut in [1usize, bytes.len() / 3, bytes.len() / 2] {
            let slice = String::from_utf8_lossy(&bytes[..cut.min(bytes.len())]);
            let _ = adytum_syntax::parse(&slice);
        }
        count += 1;
    }
    assert!(count > 0);
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                out.extend(walk(&path));
            } else {
                out.push(path);
            }
        }
    }
    out
}
