//! Executable benchmark harness for Adytum.
//!
//! Every capability ships with a machine-readable score. The M0 `smoke` suite
//! only exercises the workspace skeleton (core value model + milestone stubs)
//! and emits one `adytum.bench/v1` JSON report.

use adytum_core::{AdytumError, Dims, NumericArray};
use std::time::Instant;

/// Schema identifier of a benchmark report.
pub const SCHEMA: &str = "adytum.bench/v1";

/// Schema identifier of a Track T oracle report.
pub const ORACLE_SCHEMA: &str = "adytum.oracle/v1";

/// Registered benchmark suites.
pub const SUITES: &[&str] = &["smoke"];

/// Schema identifier of the in-repository corpus manifest.
pub const CORPUS_SCHEMA: &str = "adytum.corpus/v1";

/// Validates a `corpus/manifest.json` document and returns its entry count.
pub fn validate_manifest(json: &str) -> Result<usize, AdytumError> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|e| AdytumError::Runtime {
            id: "Adytum:CorpusManifest".into(),
            message: e.to_string(),
        })?;
    if value.get("schema").and_then(|v| v.as_str()) != Some(CORPUS_SCHEMA) {
        return Err(AdytumError::Runtime {
            id: "Adytum:CorpusManifest".into(),
            message: format!("manifest schema must be '{CORPUS_SCHEMA}'"),
        });
    }
    let entries = value
        .get("entries")
        .and_then(|v| v.as_array())
        .ok_or_else(|| AdytumError::Runtime {
            id: "Adytum:CorpusManifest".into(),
            message: "manifest is missing 'entries' array".into(),
        })?;
    for (index, entry) in entries.iter().enumerate() {
        let sha = entry.get("sha256").and_then(|v| v.as_str()).unwrap_or("");
        if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(AdytumError::Runtime {
                id: "Adytum:CorpusManifest".into(),
                message: format!("entry {index} has an invalid sha256"),
            });
        }
        if entry.get("path").and_then(|v| v.as_str()).is_none() {
            return Err(AdytumError::Runtime {
                id: "Adytum:CorpusManifest".into(),
                message: format!("entry {index} is missing 'path'"),
            });
        }
    }
    Ok(entries.len())
}

/// Identity of the external oracle (for example GNU Octave) used for a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OracleInfo {
    /// Oracle executable name, e.g. `octave`.
    pub name: String,
    /// Oracle version string, e.g. `9.2.0`.
    pub version: String,
}

/// One Track T comparison case result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OracleCase {
    /// Case name (path relative to the suite).
    pub name: String,
    /// Whether all five comparison dimensions matched.
    pub passed: bool,
    /// Kind of difference when `passed` is false: `value`, `class`, `size`,
    /// `error` or `text`; empty when passed.
    pub diff_kind: String,
    /// Human-readable detail for failures.
    pub detail: String,
}

/// Builds a one-line `adytum.oracle/v1` JSON report.
///
/// Field contract (fixed at M0): `schema`, `suite`,
/// `oracle { name, version }`, `cases_total`, `cases_passed`,
/// `cases [{ name, passed, diff_kind, detail }]`.
pub fn oracle_report(
    suite: &str,
    oracle: &OracleInfo,
    cases: &[OracleCase],
) -> Result<String, AdytumError> {
    let total = cases.len() as f64;
    let passed = cases.iter().filter(|c| c.passed).count() as f64;
    let report = serde_json::json!({
        "schema": ORACLE_SCHEMA,
        "suite": suite,
        "oracle": { "name": oracle.name, "version": oracle.version },
        "cases_total": total,
        "cases_passed": passed,
        "cases": cases.iter().map(|c| serde_json::json!({
            "name": c.name,
            "passed": c.passed,
            "diff_kind": c.diff_kind,
            "detail": c.detail,
        })).collect::<Vec<_>>(),
    });
    serde_json::to_string(&report).map_err(|e| AdytumError::Runtime {
        id: "Adytum:BenchSerialize".into(),
        message: e.to_string(),
    })
}

struct CaseResult {
    name: &'static str,
    passed: bool,
    duration_ms: f64,
}

fn check_scalar_dims() -> Result<(), AdytumError> {
    let dims = Dims::scalar();
    if dims.as_slice() == [1, 1] && dims.numel() == 1 {
        Ok(())
    } else {
        Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: "scalar dims wrong".into(),
        })
    }
}

fn check_zeros_numel() -> Result<(), AdytumError> {
    let array = NumericArray::zeros(Dims::matrix(3, 4));
    if array.numel() == 12 && array.all_finite() {
        Ok(())
    } else {
        Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: "zeros numel wrong".into(),
        })
    }
}

fn check_column_major() -> Result<(), AdytumError> {
    let array = NumericArray::from_column_major(Dims::matrix(2, 2), vec![1.0, 2.0, 3.0, 4.0]);
    if array.get(1, 0) == Some(2.0) && array.get(0, 1) == Some(3.0) {
        Ok(())
    } else {
        Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: "layout wrong".into(),
        })
    }
}

fn check_syntax_stub() -> Result<(), AdytumError> {
    match adytum_syntax::parse("x = 1;") {
        Err(AdytumError::Unimplemented {
            milestone: "M1", ..
        }) => Ok(()),
        other => Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: format!("syntax stub returned {other:?}"),
        }),
    }
}

fn check_vm_stub() -> Result<(), AdytumError> {
    match adytum_vm::eval("1 + 1") {
        Err(AdytumError::Unimplemented {
            milestone: "M2", ..
        }) => Ok(()),
        other => Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: format!("vm stub returned {other:?}"),
        }),
    }
}

fn check_linalg_stub() -> Result<(), AdytumError> {
    let a = NumericArray::zeros(Dims::scalar());
    match adytum_linalg::solve(&a, &a) {
        Err(AdytumError::Unimplemented {
            milestone: "M4", ..
        }) => Ok(()),
        other => Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: format!("linalg stub returned {other:?}"),
        }),
    }
}

fn run_case(name: &'static str, case: fn() -> Result<(), AdytumError>) -> CaseResult {
    let start = Instant::now();
    let passed = case().is_ok();
    CaseResult {
        name,
        passed,
        duration_ms: round_ms(start.elapsed().as_secs_f64() * 1000.0),
    }
}

fn round_ms(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn cpu_count() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

/// Runs a registered suite and returns a one-line JSON report.
///
/// Returns [`AdytumError::Runtime`] with id `Adytum:UnknownSuite` when the
/// suite is not in [`SUITES`].
pub fn run_suite(suite: &str) -> Result<String, AdytumError> {
    if !SUITES.contains(&suite) {
        return Err(AdytumError::Runtime {
            id: "Adytum:UnknownSuite".into(),
            message: format!("unknown suite '{suite}' (available: {})", SUITES.join(", ")),
        });
    }

    let start = Instant::now();
    let cases = [
        run_case("core.scalar_dims", check_scalar_dims),
        run_case("core.zeros_numel", check_zeros_numel),
        run_case("core.column_major", check_column_major),
        run_case("syntax.parse_stub_m1", check_syntax_stub),
        run_case("vm.eval_stub_m2", check_vm_stub),
        run_case("linalg.solve_stub_m4", check_linalg_stub),
    ];
    let total_ms = round_ms(start.elapsed().as_secs_f64() * 1000.0);

    let total = cases.len() as f64;
    let passed = cases.iter().filter(|c| c.passed).count() as f64;
    let pass_rate = if total > 0.0 { passed / total } else { 0.0 };

    let report = serde_json::json!({
        "schema": SCHEMA,
        "suite": suite,
        "tool": { "name": "adytum", "version": env!("CARGO_PKG_VERSION") },
        "machine": {
            "arch": std::env::consts::ARCH,
            "os": std::env::consts::OS,
            "family": std::env::consts::FAMILY,
            "cpus": cpu_count(),
        },
        "metrics": [
            { "name": "cases_total", "unit": "cases", "value": total },
            { "name": "cases_passed", "unit": "cases", "value": passed },
            { "name": "pass_rate", "unit": "ratio", "value": pass_rate },
            { "name": "duration_ms", "unit": "ms", "value": total_ms },
        ],
        "cases": cases.iter().map(|c| serde_json::json!({
            "name": c.name,
            "passed": c.passed,
            "duration_ms": c.duration_ms,
        })).collect::<Vec<_>>(),
    });

    serde_json::to_string(&report).map_err(|e| AdytumError::Runtime {
        id: "Adytum:BenchSerialize".into(),
        message: e.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_suite_passes_and_emits_schema() {
        let json = run_suite("smoke").unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["schema"], "adytum.bench/v1");
        assert_eq!(parsed["suite"], "smoke");
        assert_eq!(parsed["metrics"][2]["value"], 1.0);
        assert_eq!(parsed["cases"].as_array().unwrap().len(), 6);
        assert!(!json.contains('\n'));
    }

    #[test]
    fn unknown_suite_is_rejected() {
        let error = run_suite("nope").unwrap_err();
        assert_eq!(error.kind(), "runtime");
        assert!(error.to_string().contains("Adytum:UnknownSuite"));
    }

    #[test]
    fn oracle_report_follows_m0_schema() {
        let oracle = OracleInfo {
            name: "octave".into(),
            version: "9.2.0".into(),
        };
        let cases = vec![
            OracleCase {
                name: "arithmetic/add".into(),
                passed: true,
                diff_kind: String::new(),
                detail: String::new(),
            },
            OracleCase {
                name: "arithmetic/mod".into(),
                passed: false,
                diff_kind: "value".into(),
                detail: "expected 2, got -1".into(),
            },
        ];
        let json = oracle_report("core", &oracle, &cases).unwrap();
        assert!(!json.contains('\n'));
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["schema"], "adytum.oracle/v1");
        assert_eq!(parsed["suite"], "core");
        assert_eq!(parsed["oracle"]["name"], "octave");
        assert_eq!(parsed["oracle"]["version"], "9.2.0");
        assert_eq!(parsed["cases_total"], 2.0);
        assert_eq!(parsed["cases_passed"], 1.0);
        assert_eq!(parsed["cases"][1]["diff_kind"], "value");
        assert_eq!(parsed["cases"][1]["detail"], "expected 2, got -1");
        for key in ["suite", "oracle", "cases_total", "cases_passed", "cases"] {
            assert!(parsed.get(key).is_some(), "missing field {key}");
        }
    }

    #[test]
    fn repository_manifest_is_valid() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus/manifest.json");
        let json = std::fs::read_to_string(path).unwrap();
        assert_eq!(validate_manifest(&json).unwrap(), 0);
    }

    #[test]
    fn manifest_rejects_bad_schema_and_hashes() {
        let bad_schema = r#"{"schema":"nope","entries":[]}"#;
        assert!(validate_manifest(bad_schema).is_err());
        let bad_hash = r#"{"schema":"adytum.corpus/v1","entries":[{"path":"a.m","sha256":"xyz"}]}"#;
        assert!(validate_manifest(bad_hash).is_err());
        let good = r#"{"schema":"adytum.corpus/v1","entries":[{"path":"a.m","sha256":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"}]}"#;
        assert_eq!(validate_manifest(good).unwrap(), 1);
    }
}
