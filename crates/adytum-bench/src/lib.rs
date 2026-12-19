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

/// Computes the lowercase hexadecimal SHA-256 digest of `data`.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut message = Vec::with_capacity(data.len() + 72);
    message.extend_from_slice(data);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in message.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in w.iter_mut().take(16).enumerate() {
            *word = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        let updates = [a, b, c, d, e, f, g, hh];
        for (slot, value) in h.iter_mut().zip(updates) {
            *slot = slot.wrapping_add(value);
        }
    }
    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{word:08x}"));
    }
    out
}

/// Verifies that every manifest entry exists under `corpus_dir` and that its
/// SHA-256 matches the recorded digest.
pub fn verify_manifest(json: &str, corpus_dir: &std::path::Path) -> Result<usize, AdytumError> {
    let count = validate_manifest(json)?;
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|e| AdytumError::Runtime {
            id: "Adytum:CorpusManifest".into(),
            message: e.to_string(),
        })?;
    let entries = value["entries"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    for entry in entries {
        let path = entry["path"].as_str().unwrap_or("");
        let expected = entry["sha256"].as_str().unwrap_or("");
        let full = corpus_dir.join(path);
        let bytes = std::fs::read(&full).map_err(|e| AdytumError::Runtime {
            id: "Adytum:CorpusManifest".into(),
            message: format!("cannot read {}: {e}", full.display()),
        })?;
        let actual = sha256_hex(&bytes);
        if actual != expected {
            return Err(AdytumError::Runtime {
                id: "Adytum:CorpusManifest".into(),
                message: format!("sha256 mismatch for {path}: manifest {expected}, file {actual}"),
            });
        }
    }
    Ok(count)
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

fn check_syntax_parse() -> Result<(), AdytumError> {
    let result = adytum_syntax::parse("function y = f(x)\n  y = x + 1;\nend\n");
    if result.ast_ok() && result.program.body.len() == 1 {
        Ok(())
    } else {
        Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: format!("syntax parse diagnostics: {:?}", result.diagnostics),
        })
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
        run_case("syntax.parse_function", check_syntax_parse),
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
    fn sha256_matches_standard_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn repository_manifest_is_valid_and_hashes_match() {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus"));
        let json = std::fs::read_to_string(root.join("manifest.json")).unwrap();
        assert!(validate_manifest(&json).unwrap() >= 30);
        assert!(verify_manifest(&json, root).unwrap() >= 30);
    }

    #[test]
    fn verify_manifest_detects_hash_mismatch() {
        let bad = r#"{"schema":"adytum.corpus/v1","entries":[{"path":"manifest.json","sha256":"0000000000000000000000000000000000000000000000000000000000000000"}]}"#;
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus"));
        assert!(verify_manifest(bad, root).is_err());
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
