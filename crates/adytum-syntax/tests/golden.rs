//! CST/AST golden snapshots. Run with `UPDATE_GOLDEN=1` to regenerate after an
//! intentional AST change, then review the diff.

use std::path::{Path, PathBuf};

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/syntax/golden")
}

const CASES: &[(&str, &str)] = &[
    ("precedence", "x = -2^2;\ny = 2^3^2;\n"),
    ("if_else", "if x, y = 1; else, y = 0; end\n"),
    ("function_transpose", "function y = f(x)\ny = x';\nend\n"),
];

#[test]
fn ast_snapshots_match_golden_files() {
    let dir = golden_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let update = std::env::var("UPDATE_GOLDEN").is_ok();
    for (name, source) in CASES {
        let result = adytum_syntax::parse(source);
        assert!(
            result.ast_ok(),
            "case {name} has diagnostics: {:?}",
            result.diagnostics
        );
        let actual = format!("{:#?}\n", result.program);
        let path = dir.join(format!("{name}.txt"));
        if update || !path.exists() {
            std::fs::write(&path, &actual).unwrap();
        }
        let expected = std::fs::read_to_string(&path)
            .unwrap()
            .replace("\r\n", "\n");
        assert_eq!(
            actual, expected,
            "golden mismatch for {name}; re-run with UPDATE_GOLDEN=1 if intended"
        );
    }
}
