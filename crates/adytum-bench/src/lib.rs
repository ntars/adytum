//! Executable benchmark harness for Adytum.
//!
//! Every capability ships with a machine-readable score. The M0 `smoke` suite
//! only exercises the workspace skeleton (core value model + milestone stubs)
//! and emits one `adytum.bench/v1` JSON report.

pub mod oracle;

use adytum_core::{AdytumError, Dims, NumericArray};
use std::time::Instant;

/// Schema identifier of a benchmark report.
pub const SCHEMA: &str = "adytum.bench/v1";

/// Schema identifier of a Track T oracle report.
pub const ORACLE_SCHEMA: &str = "adytum.oracle/v1";

/// Registered benchmark suites.
pub const SUITES: &[&str] = &["smoke", "perf", "scale", "big"];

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

/// Identity of the self-developed golden corpus used for a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OracleInfo {
    /// Golden corpus identity name, e.g. `adytum`.
    pub name: String,
    /// Oracle version string, e.g. `9.2.0`.
    pub version: String,
}

/// One Track T comparison case result.
#[derive(Debug, Clone, PartialEq)]
pub struct OracleCase {
    /// Case name (path relative to the suite).
    pub name: String,
    /// Case identifier `<suite>/<name>` (A-40 report field).
    pub case_id: String,
    /// Whether all five comparison dimensions matched.
    pub passed: bool,
    /// Verdict: `pass` or `fail`.
    pub verdict: String,
    /// Kind of difference when `passed` is false: `value`, `class`, `size`,
    /// `error` or `text`; empty when passed.
    pub diff_kind: String,
    /// Human-readable detail for failures.
    pub detail: String,
    /// Ordered per-case metrics (name -> value), e.g. `passed`.
    pub metrics: Vec<(String, f64)>,
    /// Numeric comparison tolerance used for this case (1e-12).
    pub tolerance: f64,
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
        "oracle": {
            "name": oracle.name,
            "version": oracle.version,
            "app": oracle.name,
            "build": "self-authored",
        },
        "cases_total": total,
        "cases_passed": passed,
        "cases": cases.iter().map(|c| {
            let mut metrics = serde_json::Map::new();
            for (k, v) in &c.metrics {
                metrics.insert(k.clone(), serde_json::json!(v));
            }
            serde_json::json!({
                "name": c.name,
                "case_id": c.case_id,
                "verdict": c.verdict,
                "passed": c.passed,
                "diff_kind": c.diff_kind,
                "detail": c.detail,
                "metrics": serde_json::Value::Object(metrics),
                "tolerance": c.tolerance,
                "oracle": {
                    "app": oracle.name,
                    "version": oracle.version,
                    "build": "self-authored",
                },
            })
        }).collect::<Vec<_>>(),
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

fn check_vm_eval() -> Result<(), AdytumError> {
    let value = adytum_vm::eval("x = 0; for k = 1:10; x = x + k; end; x")?;
    if value.as_f64() == Some(55.0) {
        Ok(())
    } else {
        Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: format!("vm eval returned {value:?}"),
        })
    }
}

fn check_linalg_solve() -> Result<(), AdytumError> {
    let a = adytum_core::NumericArray::from_column_major(
        adytum_core::Dims::matrix(2, 2),
        vec![2.0, 1.0, 1.0, 3.0],
    );
    let b = adytum_core::NumericArray::from_column_major(
        adytum_core::Dims::matrix(2, 1),
        vec![5.0, 10.0],
    );
    let x = adytum_linalg::solve(&a, &b)?;
    if x.numel() == 2 && (x.data()[0] - 1.0).abs() < 1e-12 && (x.data()[1] - 3.0).abs() < 1e-12 {
        Ok(())
    } else {
        Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: format!("linalg solve returned {:?}", x.data()),
        })
    }
}

/// Performance suite (M5): six VM benchmarks measured with `Instant`.
fn run_perf_suite() -> Result<String, AdytumError> {
    let cases: Vec<(&'static str, &'static str, &'static str)> = vec![
        (
            "perf.scalar_loop_1e7",
            "k = 0; s = 0; while k < 10000000; k = k + 1; s = s + k; end",
            "s",
        ),
        (
            "perf.vec_index_inc",
            "A = zeros(1, 100000); for i = 1:100000; A(i) = A(i) + 1; end",
            "A",
        ),
        (
            "perf.fibonacci_recursive",
            "result = fib(22);\nfunction r = fib(n)\nif n < 2\nr = n;\nelse\nr = fib(n-1) + fib(n-2);\nend\nend\n",
            "result",
        ),
        (
            "perf.matmul_1000x1000",
            "A = ones(1000, 1000); B = ones(1000, 1000); C = A * B;",
            "C",
        ),
        (
            "perf.sum_vector_1e6",
            "v = ones(1, 1000000); s = sum(v);",
            "s",
        ),
        (
            "perf.string_concat",
            "s = ''; for k = 1:200; s = [s 'ab']; end",
            "s",
        ),
        (
            "perf.cell_struct",
            "c = cell(1, 2000); for k = 1:2000; c{k} = k; end; st.a = 1; st.b = 2; n = sum(cellfun(@numel, c)) + st.a + st.b;",
            "n",
        ),
        (
            "perf.linalg_solve",
            "A = rand(40, 40) + 40 * eye(40); b = rand(40, 1); x = A \\ b;",
            "x",
        ),
        (
            "perf.string_ops",
            "parts = cell(1, 100); for k = 1:100; parts{k} = num2str(k); end; j = strjoin(parts, '-'); n = strlength(j);",
            "n",
        ),
        (
            "perf.fft_1024",
            "x = sin(2*pi*(0:1023)/64); Y = fft(x); s = real(Y(17));",
            "s",
        ),
        (
            "perf.csv_read_10mb",
            "fid = fopen('/tmp/adytum_bench_10mb.csv', 'r'); d = fread(fid, 20000000, 'uint8'); fclose(fid); n = numel(d);",
            "n",
        ),
        (
            "perf.str_concat_1e5",
            "s = [repmat('ab', 1, 50000) 'x']; n = strlength(s);",
            "n",
        ),
        (
            "perf.for_loop_1e7",
            "s = 0; for k = 1:10000000; s = s + k; end",
            "s",
        ),
    ];
    // Extra run-path case is timed separately below (writes a temp .m file and
    // invokes `adytum run` as a subprocess) and appended to `results` after
    // the capture-path cases.

    // Self-generated 10 MB CSV fixture for `perf.csv_read_10mb`.
    let csv = std::path::Path::new("/tmp/adytum_bench_10mb.csv");
    if !csv.exists() {
        let line = "123,456,789\n";
        let mut body = String::with_capacity(line.len() * 900_000);
        for _ in 0..900_000 {
            body.push_str(line);
        }
        let _ = std::fs::write(csv, body);
    }
    let start = Instant::now();
    let mut results = Vec::new();
    let mut passed = 0usize;
    for (name, source, var) in &cases {
        let t0 = Instant::now();
        let ok = adytum_vm::eval_capture(source, name, var).is_ok();
        let ms = round_ms(t0.elapsed().as_secs_f64() * 1000.0);
        if ok {
            passed += 1;
        }
        results.push(serde_json::json!({
            "name": name,
            "passed": ok,
            "duration_ms": ms,
            "path": "eval_capture",
        }));
    }
    // Run-path measurement: invoke the CLI's `run` command on a temp .m file
    // and time the whole process, then verify stdout == 50000005000000.
    let run_source = "s = 0; for k = 1:10000000; s = s + k; end\ndisp(s)\n";
    let run_tmp = std::path::Path::new("/tmp/adytum_bench_run_loop.m");
    let _ = std::fs::write(run_tmp, run_source);
    let exe = std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("adytum"));
    let run_t0 = Instant::now();
    let run_out = std::process::Command::new(&exe)
        .args([
            "run",
            run_tmp.to_str().unwrap_or("/tmp/adytum_bench_run_loop.m"),
        ])
        .output();
    let run_ms = round_ms(run_t0.elapsed().as_secs_f64() * 1000.0);
    let run_ok = run_out
        .as_ref()
        .map(|o| {
            o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "50000005000000"
        })
        .unwrap_or(false);
    if run_ok {
        passed += 1;
    }
    results.push(serde_json::json!({
        "name": "perf.run_loop_1e7",
        "passed": run_ok,
        "duration_ms": run_ms,
        "path": "run",
    }));
    let total_ms = round_ms(start.elapsed().as_secs_f64() * 1000.0);
    let total = results.len() as f64;
    let report = serde_json::json!({
        "schema": SCHEMA,
        "suite": "perf",
        "tool": { "name": "adytum", "version": env!("CARGO_PKG_VERSION") },
        "machine": {
            "arch": std::env::consts::ARCH,
            "os": std::env::consts::OS,
            "family": std::env::consts::FAMILY,
            "cpus": cpu_count(),
        },
        "metrics": [
            { "name": "cases_total", "unit": "cases", "value": total },
            { "name": "cases_passed", "unit": "cases", "value": passed as f64 },
            { "name": "pass_rate", "unit": "ratio", "value": passed as f64 / total },
            { "name": "duration_ms", "unit": "ms", "value": total_ms },
        ],
        "cases": results,
    });
    serde_json::to_string(&report).map_err(|e| AdytumError::Runtime {
        id: "Adytum:BenchSerialize".into(),
        message: e.to_string(),
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn check_jit_scalar_chain() -> Result<(), AdytumError> {
    let source = "a = 2; b = 3; c = a * b + 1;";
    let parsed = adytum_syntax::parse(source);
    if !parsed.ast_ok() {
        return Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: "jit source did not parse".into(),
        });
    }
    let unit = adytum_ir::lower(&parsed.program, "jit");
    let vm_value = adytum_vm::eval_capture(source, "jit", "c")?;
    let jit_value = match adytum_jit::compile(&unit.main, "c")? {
        adytum_jit::JitResult::Compiled(compiled) => compiled.run(),
        adytum_jit::JitResult::CompiledArrays(_) => {
            return Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: "array tier compiled a scalar bench body".into(),
            });
        }
        adytum_jit::JitResult::NotEligible(reason) => {
            return Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: format!("jit rejected eligible body: {reason}"),
            });
        }
    };
    match vm_value.as_f64() {
        Some(expected) if expected == jit_value && expected == 7.0 => Ok(()),
        other => Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: format!("vm {other:?} vs jit {jit_value}"),
        }),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn check_jit_for_range() -> Result<(), AdytumError> {
    let sources: [(&str, f64); 3] = [
        ("x = 0; for k = 1:10; x = x + k; end", 55.0),
        ("x = 0; for k = 10:-2:1; x = x + k; end", 30.0),
        ("x = 0; for k = 1:0; x = x + k; end", 0.0),
    ];
    for (source, expected) in sources {
        let parsed = adytum_syntax::parse(source);
        if !parsed.ast_ok() {
            return Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: "jit for-range source did not parse".into(),
            });
        }
        let unit = adytum_ir::lower(&parsed.program, "jit");
        let vm_value = adytum_vm::eval_capture(source, "jit", "x")?;
        let jit_value = match adytum_jit::compile(&unit.main, "x")? {
            adytum_jit::JitResult::Compiled(compiled) => compiled.run(),
            adytum_jit::JitResult::CompiledArrays(_) => {
                return Err(AdytumError::Runtime {
                    id: "Adytum:BenchFailed".into(),
                    message: "array tier compiled a scalar bench body".into(),
                });
            }
            adytum_jit::JitResult::NotEligible(reason) => {
                return Err(AdytumError::Runtime {
                    id: "Adytum:BenchFailed".into(),
                    message: format!("jit rejected for-range body: {reason}"),
                });
            }
        };
        match vm_value.as_f64() {
            Some(v) if v == jit_value && v == expected => {}
            other => {
                return Err(AdytumError::Runtime {
                    id: "Adytum:BenchFailed".into(),
                    message: format!("for-range vm {other:?} vs jit {jit_value} (want {expected})"),
                });
            }
        }
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn check_jit_while_loop() -> Result<(), AdytumError> {
    let source = "x = 0; k = 0; while k < 10; k = k + 1; x = x + k; end";
    let expected = 55.0;
    if !adytum_vm::jit_enabled() {
        let vm_value = adytum_vm::eval_capture(source, "jit", "x")?;
        return match vm_value.as_f64() {
            Some(v) if v == expected => Ok(()),
            other => Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: format!("vm {other:?} (want {expected})"),
            }),
        };
    }
    let parsed = adytum_syntax::parse(source);
    if !parsed.ast_ok() {
        return Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: "jit while source did not parse".into(),
        });
    }
    let unit = adytum_ir::lower(&parsed.program, "jit");
    let vm_value = adytum_vm::eval_capture(source, "jit", "x")?;
    let jit_value = match adytum_jit::compile(&unit.main, "x")? {
        adytum_jit::JitResult::Compiled(compiled) => compiled.run(),
        adytum_jit::JitResult::CompiledArrays(_) => {
            return Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: "array tier compiled a scalar bench body".into(),
            });
        }
        adytum_jit::JitResult::NotEligible(reason) => {
            return Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: format!("jit rejected while body: {reason}"),
            });
        }
    };
    match vm_value.as_f64() {
        Some(v) if v == jit_value && v == expected => Ok(()),
        other => Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: format!("while vm {other:?} vs jit {jit_value} (want {expected})"),
        }),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn check_jit_branch() -> Result<(), AdytumError> {
    let source = "x = 1; if x > 0; x = x + 6; else; x = 9; end";
    let expected = 7.0;
    if !adytum_vm::jit_enabled() {
        let vm_value = adytum_vm::eval_capture(source, "jit", "x")?;
        return match vm_value.as_f64() {
            Some(v) if v == expected => Ok(()),
            other => Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: format!("vm {other:?} (want {expected})"),
            }),
        };
    }
    let parsed = adytum_syntax::parse(source);
    if !parsed.ast_ok() {
        return Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: "jit branch source did not parse".into(),
        });
    }
    let unit = adytum_ir::lower(&parsed.program, "jit");
    let vm_value = adytum_vm::eval_capture(source, "jit", "x")?;
    let jit_value = match adytum_jit::compile(&unit.main, "x")? {
        adytum_jit::JitResult::Compiled(compiled) => compiled.run(),
        adytum_jit::JitResult::CompiledArrays(_) => {
            return Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: "array tier compiled a scalar bench body".into(),
            });
        }
        adytum_jit::JitResult::NotEligible(reason) => {
            return Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: format!("jit rejected branch body: {reason}"),
            });
        }
    };
    match vm_value.as_f64() {
        Some(v) if v == jit_value && v == expected => Ok(()),
        other => Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: format!("branch vm {other:?} vs jit {jit_value} (want {expected})"),
        }),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn check_jit_math_builtins() -> Result<(), AdytumError> {
    let source = "x = sqrt(16) + abs(-2) + round(2.5) + mod(7, 3);";
    let expected = 10.0;
    if !adytum_vm::jit_enabled() {
        let vm_value = adytum_vm::eval_capture(source, "jit", "x")?;
        return match vm_value.as_f64() {
            Some(v) if v == expected => Ok(()),
            other => Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: format!("vm {other:?} (want {expected})"),
            }),
        };
    }
    let parsed = adytum_syntax::parse(source);
    if !parsed.ast_ok() {
        return Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: "jit math source did not parse".into(),
        });
    }
    let unit = adytum_ir::lower(&parsed.program, "jit");
    let vm_value = adytum_vm::eval_capture(source, "jit", "x")?;
    let jit_value = match adytum_jit::compile(&unit.main, "x")? {
        adytum_jit::JitResult::Compiled(compiled) => compiled.run(),
        adytum_jit::JitResult::CompiledArrays(_) => {
            return Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: "array tier compiled a scalar bench body".into(),
            });
        }
        adytum_jit::JitResult::NotEligible(reason) => {
            return Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: format!("jit rejected math body: {reason}"),
            });
        }
    };
    match vm_value.as_f64() {
        Some(v) if v == jit_value && v == expected => Ok(()),
        other => Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: format!("math vm {other:?} vs jit {jit_value} (want {expected})"),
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
    if suite == "perf" {
        return run_perf_suite();
    }
    if suite == "scale" {
        return run_scale_suite();
    }
    if suite == "big" {
        return run_big_suite();
    }

    let start = Instant::now();
    #[cfg_attr(target_arch = "wasm32", allow(unused_mut))]
    let mut cases = vec![
        run_case("core.scalar_dims", check_scalar_dims),
        run_case("core.zeros_numel", check_zeros_numel),
        run_case("core.column_major", check_column_major),
        run_case("syntax.parse_function", check_syntax_parse),
        run_case("vm.eval_sum", check_vm_eval),
        run_case("linalg.solve_2x2", check_linalg_solve),
    ];
    #[cfg(not(target_arch = "wasm32"))]
    cases.push(run_case("jit.scalar_chain", check_jit_scalar_chain));
    #[cfg(not(target_arch = "wasm32"))]
    cases.push(run_case("jit.for_range", check_jit_for_range));
    #[cfg(not(target_arch = "wasm32"))]
    cases.push(run_case("jit.while_loop", check_jit_while_loop));
    #[cfg(not(target_arch = "wasm32"))]
    cases.push(run_case("jit.branch", check_jit_branch));
    #[cfg(not(target_arch = "wasm32"))]
    cases.push(run_case("jit.math_builtins", check_jit_math_builtins));
    #[cfg(not(target_arch = "wasm32"))]
    cases.push(run_case("jit.array_sum", check_jit_array_sum));
    #[cfg(not(target_arch = "wasm32"))]
    cases.push(run_case("jit.recursion", check_jit_recursion));
    let total_ms = round_ms(start.elapsed().as_secs_f64() * 1000.0);

    let total = cases.len() as f64;
    let passed = cases.iter().filter(|c| c.passed).count() as f64;
    let pass_rate = if total > 0.0 { passed / total } else { 0.0 };
    #[cfg(not(target_arch = "wasm32"))]
    let jit_enabled = adytum_vm::jit_enabled();
    #[cfg(target_arch = "wasm32")]
    let jit_enabled = false;
    let jit_passed = if jit_enabled {
        cases
            .iter()
            .filter(|c| c.name.starts_with("jit.") && c.passed)
            .count() as f64
    } else {
        0.0
    };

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
            { "name": "jit_cases_passed", "unit": "cases", "value": jit_passed },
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

fn current_rss_mb() -> f64 {
    let pid = std::process::id().to_string();
    match std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &pid])
        .output()
    {
        Ok(out) => String::from_utf8_lossy(&out.stdout)
            .trim()
            .parse::<f64>()
            .map(|kb| kb / 1024.0)
            .unwrap_or(0.0),
        Err(_) => 0.0,
    }
}

/// Big suite (MB2-06): six heavy workloads (larger matrices, 100 MB file,
/// big JSON, large sort, long string loop) with per-case times and RSS.
fn run_big_suite() -> Result<String, AdytumError> {
    let csv = std::path::Path::new("/tmp/adytum_scale_100mb.csv");
    let need = std::fs::metadata(csv).map(|m| m.len()).unwrap_or(0) < 100_000_000;
    if need {
        let line = "123,456,789\n";
        let mut body = String::with_capacity(line.len() * 10_000_000);
        for _ in 0..10_000_000 {
            body.push_str(line);
        }
        let _ = std::fs::write(csv, body);
    }
    let cases: Vec<(&'static str, &'static str, &'static str)> = vec![
        (
            "big.matmul_3000",
            "A = ones(3000); B = ones(3000); C = A * B; s = sum(C);",
            "s",
        ),
        (
            "big.solve_1500",
            "A = rand(1500) + 1000 * eye(1500); b = rand(1500, 1); x = A \\ b; s = sum(x);",
            "s",
        ),
        (
            "big.csv_read_100mb",
            "fid = fopen('/tmp/adytum_scale_100mb.csv', 'r'); d = fread(fid, 150000000, 'uint8'); fclose(fid); n = numel(d);",
            "n",
        ),
        (
            "big.json_1e6",
            "x = 1:1000000; j = jsonencode(x); d = jsondecode(j); n = numel(d);",
            "n",
        ),
        (
            "big.sort_1e7",
            "x = rand(1, 10000000); y = sort(x); z = y(1) + y(end);",
            "z",
        ),
        (
            "big.str_loop_1e6",
            "s = 0; for k = 1:1000000; s = s + k; end",
            "s",
        ),
    ];
    let start = Instant::now();
    let mut results = Vec::new();
    let mut passed = 0usize;
    for (name, source, var) in &cases {
        let t0 = Instant::now();
        let ok = adytum_vm::eval_capture(source, name, var).is_ok();
        let ms = round_ms(t0.elapsed().as_secs_f64() * 1000.0);
        if ok {
            passed += 1;
        }
        results.push(serde_json::json!({
            "name": name,
            "passed": ok,
            "duration_ms": ms,
        }));
    }
    let total_ms = round_ms(start.elapsed().as_secs_f64() * 1000.0);
    let rss_mb = (current_rss_mb() * 100.0).round() / 100.0;
    let total = cases.len() as f64;
    let report = serde_json::json!({
        "schema": SCHEMA,
        "suite": "big",
        "tool": { "name": "adytum", "version": env!("CARGO_PKG_VERSION") },
        "machine": {
            "arch": std::env::consts::ARCH,
            "os": std::env::consts::OS,
            "family": std::env::consts::FAMILY,
            "cpus": cpu_count(),
        },
        "metrics": [
            { "name": "cases_total", "unit": "cases", "value": total },
            { "name": "cases_passed", "unit": "cases", "value": passed as f64 },
            { "name": "pass_rate", "unit": "ratio", "value": passed as f64 / total },
            { "name": "duration_ms", "unit": "ms", "value": total_ms },
            { "name": "rss_mb", "unit": "MB", "value": rss_mb },
        ],
        "cases": results,
    });
    serde_json::to_string(&report).map_err(|e| AdytumError::Runtime {
        id: "Adytum:BenchSerialize".into(),
        message: e.to_string(),
    })
}

/// Scale suite (MB-02): larger matrices / files to check time and memory.
fn run_scale_suite() -> Result<String, AdytumError> {
    let csv = std::path::Path::new("/tmp/adytum_scale_100mb.csv");
    let need = std::fs::metadata(csv).map(|m| m.len()).unwrap_or(0) < 100_000_000;
    if need {
        let line = "123,456,789\n";
        let mut body = String::with_capacity(line.len() * 10_000_000);
        for _ in 0..10_000_000 {
            body.push_str(line);
        }
        let _ = std::fs::write(csv, body);
    }
    let cases: Vec<(&'static str, &'static str, &'static str)> = vec![
        (
            "scale.matmul_2000",
            "A = ones(2000); B = ones(2000); C = A * B; s = sum(C);",
            "s",
        ),
        (
            "scale.solve_1000",
            "A = rand(1000) + 1000 * eye(1000); b = rand(1000, 1); x = A \\ b; s = sum(x);",
            "s",
        ),
        ("scale.median_1e7", "x = 1:10000000; y = median(x);", "y"),
        (
            "scale.csv_read_100mb",
            "fid = fopen('/tmp/adytum_scale_100mb.csv', 'r'); d = fread(fid, 150000000, 'uint8'); fclose(fid); n = numel(d);",
            "n",
        ),
        (
            "scale.vector_sum_1e7",
            "x = ones(1, 10000000); s = sum(x);",
            "s",
        ),
        (
            "scale.json_1e5",
            "x = 1:100000; j = jsonencode(x); d = jsondecode(j); n = numel(d);",
            "n",
        ),
    ];
    let start = Instant::now();
    let mut results = Vec::new();
    let mut passed = 0usize;
    for (name, source, var) in &cases {
        let t0 = Instant::now();
        let ok = adytum_vm::eval_capture(source, name, var).is_ok();
        let ms = round_ms(t0.elapsed().as_secs_f64() * 1000.0);
        if ok {
            passed += 1;
        }
        results.push(serde_json::json!({
            "name": name,
            "passed": ok,
            "duration_ms": ms,
        }));
    }
    let total_ms = round_ms(start.elapsed().as_secs_f64() * 1000.0);
    let rss_mb = (current_rss_mb() * 100.0).round() / 100.0;
    let total = cases.len() as f64;
    let report = serde_json::json!({
        "schema": SCHEMA,
        "suite": "scale",
        "tool": { "name": "adytum", "version": env!("CARGO_PKG_VERSION") },
        "machine": {
            "arch": std::env::consts::ARCH,
            "os": std::env::consts::OS,
            "family": std::env::consts::FAMILY,
            "cpus": cpu_count(),
        },
        "metrics": [
            { "name": "cases_total", "unit": "cases", "value": total },
            { "name": "cases_passed", "unit": "cases", "value": passed as f64 },
            { "name": "pass_rate", "unit": "ratio", "value": passed as f64 / total },
            { "name": "duration_ms", "unit": "ms", "value": total_ms },
            { "name": "rss_mb", "unit": "MB", "value": rss_mb },
        ],
        "cases": results,
    });
    serde_json::to_string(&report).map_err(|e| AdytumError::Runtime {
        id: "Adytum:BenchSerialize".into(),
        message: e.to_string(),
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn check_jit_array_sum() -> Result<(), AdytumError> {
    let source = "r = arrsum([1 2 3 4]);\nfunction s = arrsum(A)\ns = 0;\nfor i = 1:numel(A)\ns = s + A(i);\nend\nend\n";
    let parsed = adytum_syntax::parse(source);
    if !parsed.ast_ok() {
        return Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: "jit array source did not parse".into(),
        });
    }
    let vm_value = adytum_vm::eval_capture(source, "jit", "r")?;
    let unit = adytum_ir::lower(&parsed.program, "jit");
    let Some(function) = unit.functions.iter().find(|f| f.name == "arrsum") else {
        return Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: "arrsum function not lowered".into(),
        });
    };
    let mut data = vec![1.0, 2.0, 3.0, 4.0];
    let mut slots = vec![adytum_jit::JitSlot::default(); 2];
    slots[1] = adytum_jit::JitSlot::array(data.as_mut_ptr(), data.len() as i64);
    let jit_value = match adytum_jit::compile_arrays(function, "s")? {
        adytum_jit::JitResult::CompiledArrays(compiled) => {
            if compiled.run_slots(&mut slots) != 0 {
                return Err(AdytumError::Runtime {
                    id: "Adytum:BenchFailed".into(),
                    message: "array jit deopted".into(),
                });
            }
            slots[0].scalar
        }
        adytum_jit::JitResult::Compiled(_) => {
            return Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: "scalar tier compiled an array body".into(),
            });
        }
        adytum_jit::JitResult::NotEligible(reason) => {
            return Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: format!("array jit rejected body: {reason}"),
            });
        }
    };
    match vm_value.as_f64() {
        Some(v) if v == jit_value && v == 10.0 => Ok(()),
        other => Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: format!("vm {other:?} vs array jit {jit_value}"),
        }),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn check_jit_recursion() -> Result<(), AdytumError> {
    let source = "r = fib16();\nfunction r = fib16()\nr = fib(16);\nend\nfunction r = fib(n)\nif n < 2\nr = n;\nelse\nr = fib(n-1) + fib(n-2);\nend\nend\n";
    let parsed = adytum_syntax::parse(source);
    if !parsed.ast_ok() {
        return Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: "jit recursion source did not parse".into(),
        });
    }
    let vm_value = adytum_vm::eval_capture(source, "jit", "r")?;
    let unit = adytum_ir::lower(&parsed.program, "jit");
    let Some(function) = unit.functions.iter().find(|f| f.name == "fib") else {
        return Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: "fib function not lowered".into(),
        });
    };
    let jit_value = match adytum_jit::compile(function, "r")? {
        adytum_jit::JitResult::Compiled(compiled) => compiled.run_with(&[16.0]).unwrap_or(f64::NAN),
        adytum_jit::JitResult::CompiledArrays(_) => {
            return Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: "array tier compiled a scalar recursive body".into(),
            });
        }
        adytum_jit::JitResult::NotEligible(reason) => {
            return Err(AdytumError::Runtime {
                id: "Adytum:BenchFailed".into(),
                message: format!("jit rejected recursive body: {reason}"),
            });
        }
    };
    match vm_value.as_f64() {
        Some(v) if v == jit_value && v == 987.0 => Ok(()),
        other => Err(AdytumError::Runtime {
            id: "Adytum:BenchFailed".into(),
            message: format!("vm {other:?} vs jit recursion {jit_value}"),
        }),
    }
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
        assert_eq!(parsed["cases"].as_array().unwrap().len(), 13);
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
                case_id: "core/arithmetic/add".into(),
                passed: true,
                verdict: "pass".into(),
                diff_kind: String::new(),
                detail: String::new(),
                metrics: vec![("passed".into(), 1.0)],
                tolerance: 1e-12,
            },
            OracleCase {
                name: "arithmetic/mod".into(),
                case_id: "core/arithmetic/mod".into(),
                passed: false,
                verdict: "fail".into(),
                diff_kind: "value".into(),
                detail: "expected 2, got -1".into(),
                metrics: vec![("passed".into(), 0.0)],
                tolerance: 1e-12,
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
