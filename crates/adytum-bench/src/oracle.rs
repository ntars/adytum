//! Track T oracle runner: executes corpus cases on Adytum, dumps values in
//! the same JSON shape as the self-developed golden format and compares class,
//! size, values and error presence.

use std::path::Path;

use adytum_core::{AdytumError, CharArray, Value, rt_error};

/// Schema of a golden JSON document written by `scripts/oracle_case.m`.
pub const GOLDEN_SCHEMA: &str = "adytum.oracle.golden/v1";
/// Version 2 golden schema: adds `source { kind, note }`.
pub const GOLDEN_SCHEMA_V2: &str = "adytum.oracle.golden/v2";
/// Default note for auto-recorded goldens without closed-form truth.
pub const DEFAULT_SELF_NOTE: &str = "auto-recorded; no closed-form truth supplied";

/// One comparison outcome for a case.
#[derive(Debug, Clone)]
pub struct CaseOutcome {
    /// Case name (file stem).
    pub name: String,
    /// True when class, size, values and error presence all matched.
    pub passed: bool,
    /// Difference kind (`value`, `class`, `size`, `error`, `missing`) or "".
    pub diff_kind: String,
    /// Human-readable detail for failures.
    pub detail: String,
}

/// Canonical dump of a value matching `scripts/oracle_dump.m`.
pub fn dump_value(value: &Value) -> serde_json::Value {
    let number = |x: f64| -> serde_json::Value {
        if x.is_finite() {
            serde_json::json!(x)
        } else if x.is_nan() {
            serde_json::json!("NaN")
        } else if x > 0.0 {
            serde_json::json!("Inf")
        } else {
            serde_json::json!("-Inf")
        }
    };
    let numeric = |re: Vec<f64>, im: Vec<f64>| -> serde_json::Value {
        let complex = im.iter().any(|&v| v != 0.0);
        let kind = if complex { "complex" } else { "numeric" };
        let re_json: Vec<serde_json::Value> = re.into_iter().map(number).collect();
        let im_json: Vec<serde_json::Value> = im.into_iter().map(number).collect();
        serde_json::json!({"kind": kind, "re": re_json, "im": im_json})
    };
    match value {
        Value::Double(a) => numeric(a.data().to_vec(), vec![0.0; a.numel()]),
        Value::Complex(a) => numeric(
            a.data().iter().map(|z| z.re).collect(),
            a.data().iter().map(|z| z.im).collect(),
        ),
        Value::Single(a) => numeric(
            a.data().iter().map(|&x| x as f64).collect(),
            vec![0.0; a.numel()],
        ),
        Value::Int(a) => numeric(
            a.data().iter().map(|&x| x as f64).collect(),
            vec![0.0; a.numel()],
        ),
        Value::Logical(a) => {
            let bits: Vec<u8> = a.data().iter().map(|&b| u8::from(b)).collect();
            serde_json::json!({"kind": "logical", "bits": bits})
        }
        Value::Char(a) => {
            let units: Vec<u16> = a.data().to_vec();
            serde_json::json!({"kind": "char", "units": units})
        }
        Value::Cell(a) => {
            let elements: Vec<serde_json::Value> = a.data().iter().map(dump_value).collect();
            serde_json::json!({"kind": "cell", "elements": elements})
        }
        Value::Struct(s) => {
            let nf = s.nfields();
            let data: Vec<serde_json::Value> = (0..s.numel())
                .flat_map(|e| (0..nf).map(move |f| (e, f)))
                .map(|(e, f)| dump_value(&s.data()[e * nf + f]))
                .collect();
            serde_json::json!({
                "kind": "struct",
                "fields": s.fields(),
                "data": data,
            })
        }
        Value::String(a) => {
            serde_json::json!({"kind": "string", "items": a.data()})
        }
        Value::Sparse(sp) => {
            let (rows, cols, re, im) = sp.to_dense();
            let _ = (rows, cols);
            numeric(re, im)
        }
        Value::ClassObject(_) | Value::Table(_) => serde_json::json!({"kind": "other"}),
        Value::Handle(_) | Value::Colon => serde_json::json!({"kind": "other"}),
    }
}

fn json_number(v: &serde_json::Value) -> f64 {
    match v {
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        serde_json::Value::String(s) => match s.as_str() {
            "NaN" => f64::NAN,
            "Inf" => f64::INFINITY,
            "-Inf" => f64::NEG_INFINITY,
            other => other.parse().unwrap_or(f64::NAN),
        },
        _ => f64::NAN,
    }
}

fn numbers_close(a: f64, b: f64) -> bool {
    if a.is_nan() || b.is_nan() {
        return a.is_nan() && b.is_nan();
    }
    if a.is_infinite() || b.is_infinite() {
        return a == b;
    }
    let diff = (a - b).abs();
    diff <= 1e-12 || diff <= 1e-12 * a.abs().max(b.abs())
}

fn canonical_error_id(id: &str) -> String {
    // Maps Octave/MATLAB identifiers to Adytum identifiers for comparison.
    let mapped = match id {
        "Octave:undefined-function" => "Adytum:UndefinedFunction",
        "Octave:undefined-variable" | "Octave:unbound-variable" => "Adytum:UndefinedVariable",
        "Octave:index-out-of-bounds" => "Adytum:IndexOutOfBounds",
        "Octave:nonconformant-arguments" | "Octave:nonconformant-args" => {
            "Adytum:DimensionsMismatch"
        }
        "Octave:error" => "Adytum:Error",
        other => other,
    };
    mapped.to_string()
}

fn compare_values(
    golden: &serde_json::Value,
    actual: &serde_json::Value,
) -> Option<(String, String)> {
    let kind_g = golden.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    let kind_a = actual.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    if kind_g != kind_a {
        return Some((
            "value".into(),
            format!("kind mismatch: golden {kind_g}, adytum {kind_a}"),
        ));
    }
    match kind_g {
        "numeric" | "complex" => {
            for key in ["re", "im"] {
                let g = golden
                    .get(key)
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                let a = actual
                    .get(key)
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                if g.len() != a.len() {
                    return Some((
                        "size".into(),
                        format!(
                            "{key} length mismatch: golden {}, adytum {}",
                            g.len(),
                            a.len()
                        ),
                    ));
                }
                for (i, (gv, av)) in g.iter().zip(a.iter()).enumerate() {
                    let (gf, af) = (json_number(gv), json_number(av));
                    if !numbers_close(gf, af) {
                        return Some((
                            "value".into(),
                            format!("element {i} ({key}): golden {gf}, adytum {af}"),
                        ));
                    }
                }
            }
            None
        }
        "logical" => {
            let g = golden
                .get("bits")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let a = actual
                .get("bits")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            if g != a {
                return Some((
                    "value".into(),
                    format!("logical bits differ: golden {g:?}, adytum {a:?}"),
                ));
            }
            None
        }
        "char" => {
            let g = golden
                .get("units")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let a = actual
                .get("units")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            if g == a {
                return None;
            }
            let text = |arr: &[serde_json::Value]| -> String {
                arr.iter()
                    .filter_map(|v| v.as_u64())
                    .filter_map(|u| char::from_u32(u as u32))
                    .collect()
            };
            let (gt, at) = (text(&g), text(&a));
            if canonical_error_id(&gt) == canonical_error_id(&at) {
                return None;
            }
            Some((
                "value".into(),
                format!("char differs: golden {gt:?}, adytum {at:?}"),
            ))
        }
        "cell" => {
            let g = golden
                .get("elements")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let a = actual
                .get("elements")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            if g.len() != a.len() {
                return Some((
                    "size".into(),
                    format!("cell size differs: {} vs {}", g.len(), a.len()),
                ));
            }
            for (i, (gv, av)) in g.iter().zip(a.iter()).enumerate() {
                if let Some(diff) = compare_values(gv, av) {
                    return Some((diff.0, format!("cell element {i}: {}", diff.1)));
                }
            }
            None
        }
        "struct" => {
            let gf = golden
                .get("fields")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let af = actual
                .get("fields")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            if gf != af {
                return Some((
                    "value".into(),
                    format!("struct fields differ: {gf:?} vs {af:?}"),
                ));
            }
            let gd = golden
                .get("data")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let ad = actual
                .get("data")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            for (i, (gv, av)) in gd.iter().zip(ad.iter()).enumerate() {
                if let Some(diff) = compare_values(gv, av) {
                    return Some((diff.0, format!("struct element {i}: {}", diff.1)));
                }
            }
            None
        }
        _ => None,
    }
}

/// Outcome of running one case on Adytum.
pub enum CaseRun {
    /// Value assigned to `result`.
    Value(Value),
    /// Runtime error.
    Error(String, String),
    /// Syntax or infrastructure error (never matches a golden).
    Fatal(String),
}

/// Runs a case on Adytum and compares it with its golden JSON document.
pub fn compare_case(name: &str, source: &str, golden: &serde_json::Value) -> CaseOutcome {
    // Each corpus case is an independent session: clear `class()` figure-handle
    // provenance so numeric literals are not mistaken for handles leaked from
    // an earlier case, while keeping open figures intact for legacy goldens.
    adytum_builtins::graphics::reset_class_handles();
    let golden_error = golden.get("error").and_then(|e| {
        if e.is_null() {
            None
        } else {
            e.get("identifier")
                .and_then(|id| id.as_str())
                .map(str::to_string)
        }
    });
    let run = match adytum_vm::eval_capture(source, name, "result") {
        Ok(value) => CaseRun::Value(value),
        Err(AdytumError::Runtime { id, message })
        | Err(AdytumError::RuntimeAt { id, message, .. }) => CaseRun::Error(id, message),
        Err(other) => CaseRun::Fatal(other.to_string()),
    };
    match (golden_error, run) {
        (Some(expected_id), CaseRun::Error(actual_id, _message)) => {
            if canonical_error_id(&expected_id) == canonical_error_id(&actual_id) {
                CaseOutcome {
                    name: name.into(),
                    passed: true,
                    diff_kind: String::new(),
                    detail: String::new(),
                }
            } else {
                CaseOutcome {
                    name: name.into(),
                    passed: false,
                    diff_kind: "error".into(),
                    detail: format!("golden error {expected_id}, adytum error {actual_id}"),
                }
            }
        }
        (Some(expected_id), CaseRun::Value(value)) => CaseOutcome {
            name: name.into(),
            passed: false,
            diff_kind: "error".into(),
            detail: format!(
                "golden raised {expected_id}, adytum returned {:?}",
                value.class_name()
            ),
        },
        (None, CaseRun::Error(id, message)) => CaseOutcome {
            name: name.into(),
            passed: false,
            diff_kind: "error".into(),
            detail: format!("adytum raised {id}: {message}"),
        },
        (_, CaseRun::Fatal(detail)) => CaseOutcome {
            name: name.into(),
            passed: false,
            diff_kind: "error".into(),
            detail,
        },
        (None, CaseRun::Value(value)) => {
            let golden_class = golden.get("class").and_then(|v| v.as_str()).unwrap_or("");
            let actual_class = value.class_name();
            if golden_class != actual_class {
                return CaseOutcome {
                    name: name.into(),
                    passed: false,
                    diff_kind: "class".into(),
                    detail: format!("golden class {golden_class}, adytum class {actual_class}"),
                };
            }
            let golden_value = golden
                .get("value")
                .cloned()
                .unwrap_or_else(|| serde_json::json!({"kind": "none"}));
            let actual_value = dump_value(&value);
            if let Some((kind, detail)) = compare_values(&golden_value, &actual_value) {
                return CaseOutcome {
                    name: name.into(),
                    passed: false,
                    diff_kind: kind,
                    detail,
                };
            }
            // Char values compared through the identifier mapping may differ
            // in length (Octave:undefined-function vs Adytum:UndefinedFunction).
            if golden_class == "char" {
                return CaseOutcome {
                    name: name.into(),
                    passed: true,
                    diff_kind: String::new(),
                    detail: String::new(),
                };
            }
            let golden_size: Vec<u64> = golden
                .get("size")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_u64()).collect())
                .unwrap_or_default();
            let actual_dims = value.dims();
            let mut actual_size: Vec<u64> =
                actual_dims.as_slice().iter().map(|&d| d as u64).collect();
            while actual_size.len() > 2 && actual_size.last() == Some(&1) {
                actual_size.pop();
            }
            while actual_size.len() > 2 && golden_size.len() == 2 {
                actual_size.pop();
            }
            if actual_size != golden_size {
                return CaseOutcome {
                    name: name.into(),
                    passed: false,
                    diff_kind: "size".into(),
                    detail: format!("golden size {golden_size:?}, adytum size {actual_size:?}"),
                };
            }
            CaseOutcome {
                name: name.into(),
                passed: true,
                diff_kind: String::new(),
                detail: String::new(),
            }
        }
    }
}

/// Runs the syntax suites: `corpus/syntax` must parse without diagnostics and
/// `corpus/syntax-errors` must produce at least one diagnostic.
pub fn run_syntax_suite(corpus_dir: &Path, suite: &str) -> Result<Vec<CaseOutcome>, AdytumError> {
    let mut outcomes = Vec::new();
    let dirs: &[(&str, bool)] = if suite == "syntax" {
        &[("syntax", true), ("syntax-errors", false)]
    } else {
        &[("syntax-errors", false)]
    };
    for &(dir_name, expect_clean) in dirs {
        let cases_dir = corpus_dir.join(dir_name);
        if !cases_dir.is_dir() {
            continue;
        }
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&cases_dir)
            .map_err(|e| {
                rt_error(
                    "Adytum:OracleIo",
                    format!("cannot read {}: {e}", cases_dir.display()),
                )
            })?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("m"))
            .collect();
        files.sort();
        for file in files {
            let stem = file
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("case")
                .to_string();
            let source = std::fs::read_to_string(&file).map_err(|e| {
                rt_error(
                    "Adytum:OracleIo",
                    format!("cannot read {}: {e}", file.display()),
                )
            })?;
            let parsed = adytum_syntax::parse(&source);
            let codes: Vec<&str> = parsed.diagnostics.iter().map(|d| d.code).collect();
            let passed = if expect_clean {
                parsed.diagnostics.is_empty()
            } else {
                !parsed.diagnostics.is_empty()
            };
            let detail = if passed {
                String::new()
            } else if expect_clean {
                format!("unexpected diagnostics: {}", codes.join(","))
            } else {
                "expected at least one diagnostic, got none".to_string()
            };
            outcomes.push(CaseOutcome {
                name: format!("{dir_name}/{stem}"),
                passed,
                diff_kind: if passed {
                    String::new()
                } else {
                    "syntax".to_string()
                },
                detail,
            });
        }
    }
    Ok(outcomes)
}

/// Runs the `formats` suite: every file under `corpus/formats/<fmt>/` is
/// inspected with `adytum_formats::inspect` and compared to
/// `corpus/golden/formats/<fmt>/<stem>.json` (the `inspect` field).
pub fn run_formats_suite(corpus_dir: &Path) -> Result<Vec<CaseOutcome>, AdytumError> {
    let root = corpus_dir.join("formats");
    let mut samples: Vec<std::path::PathBuf> = Vec::new();
    if root.is_dir() {
        for fmt_dir in std::fs::read_dir(&root).map_err(|e| {
            rt_error(
                "Adytum:OracleIo",
                format!("cannot read {}: {e}", root.display()),
            )
        })? {
            let fmt_dir = fmt_dir
                .map_err(|e| rt_error("Adytum:OracleIo", e.to_string()))?
                .path();
            if !fmt_dir.is_dir() {
                continue;
            }
            for f in std::fs::read_dir(&fmt_dir).map_err(|e| {
                rt_error(
                    "Adytum:OracleIo",
                    format!("cannot read {}: {e}", fmt_dir.display()),
                )
            })? {
                let path = f
                    .map_err(|e| rt_error("Adytum:OracleIo", e.to_string()))?
                    .path();
                if path.is_file() {
                    samples.push(path);
                }
            }
        }
    }
    samples.sort();
    let mut outcomes = Vec::with_capacity(samples.len());
    for sample in samples {
        let fmt = sample
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        let stem = sample
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        let name = format!("{fmt}/{stem}");
        let golden_path = corpus_dir
            .join("golden")
            .join("formats")
            .join(&fmt)
            .join(format!("{stem}.json"));
        let actual = match adytum_formats::inspect(&sample) {
            Ok(value) => value,
            Err(error) => {
                outcomes.push(CaseOutcome {
                    name,
                    passed: false,
                    diff_kind: "error".into(),
                    detail: format!("inspect failed: {error}"),
                });
                continue;
            }
        };
        let Ok(golden_text) = std::fs::read_to_string(&golden_path) else {
            outcomes.push(CaseOutcome {
                name,
                passed: false,
                diff_kind: "missing".into(),
                detail: format!("missing golden {}", golden_path.display()),
            });
            continue;
        };
        let golden: serde_json::Value = match serde_json::from_str(&golden_text) {
            Ok(v) => v,
            Err(e) => {
                outcomes.push(CaseOutcome {
                    name,
                    passed: false,
                    diff_kind: "error".into(),
                    detail: format!("bad golden JSON: {e}"),
                });
                continue;
            }
        };
        let expected = golden
            .get("inspect")
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        if expected == actual {
            outcomes.push(CaseOutcome {
                name,
                passed: true,
                diff_kind: String::new(),
                detail: String::new(),
            });
        } else {
            outcomes.push(CaseOutcome {
                name,
                passed: false,
                diff_kind: "value".into(),
                detail: format!("inspect differs from golden (expected {expected}, got {actual})"),
            });
        }
    }
    Ok(outcomes)
}

/// Runs the `plot` suite: each `corpus/plot/<name>.m` draws a figure and saves
/// `/tmp/adytum_plot_<name>.svg`; its sha256 is compared to
/// `corpus/golden/plot/<name>.json` (`sha256` field).
pub fn run_plot_suite(corpus_dir: &Path) -> Result<Vec<CaseOutcome>, AdytumError> {
    let cases_dir = corpus_dir.join("plot");
    let golden_dir = corpus_dir.join("golden").join("plot");
    let entries = std::fs::read_dir(&cases_dir).map_err(|e| {
        rt_error(
            "Adytum:OracleIo",
            format!("cannot read {}: {e}", cases_dir.display()),
        )
    })?;
    let mut files: Vec<std::path::PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("m"))
        .collect();
    files.sort();
    let mut outcomes = Vec::with_capacity(files.len());
    for file in files {
        let name = file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("case")
            .to_string();
        let source = std::fs::read_to_string(&file).map_err(|e| {
            rt_error(
                "Adytum:OracleIo",
                format!("cannot read {}: {e}", file.display()),
            )
        })?;
        let out_path = format!("/tmp/adytum_plot_{name}.svg");
        let _ = std::fs::remove_file(&out_path);
        if let Err(error) = adytum_vm::eval_capture(&source, &name, "result") {
            outcomes.push(CaseOutcome {
                name: name.clone(),
                passed: false,
                diff_kind: "error".into(),
                detail: format!("plot case failed: {error}"),
            });
            continue;
        }
        let bytes = match std::fs::read(&out_path) {
            Ok(b) => b,
            Err(e) => {
                outcomes.push(CaseOutcome {
                    name: name.clone(),
                    passed: false,
                    diff_kind: "missing".into(),
                    detail: format!("no output {out_path}: {e}"),
                });
                continue;
            }
        };
        let actual = crate::sha256_hex(&bytes);
        let golden_path = golden_dir.join(format!("{name}.json"));
        let Ok(golden_text) = std::fs::read_to_string(&golden_path) else {
            outcomes.push(CaseOutcome {
                name: name.clone(),
                passed: false,
                diff_kind: "missing".into(),
                detail: format!("missing golden {}", golden_path.display()),
            });
            continue;
        };
        let golden: serde_json::Value = match serde_json::from_str(&golden_text) {
            Ok(v) => v,
            Err(e) => {
                outcomes.push(CaseOutcome {
                    name: name.clone(),
                    passed: false,
                    diff_kind: "error".into(),
                    detail: format!("bad golden JSON: {e}"),
                });
                continue;
            }
        };
        let expected = golden.get("sha256").and_then(|v| v.as_str()).unwrap_or("");
        if expected == actual {
            outcomes.push(CaseOutcome {
                name: name.clone(),
                passed: true,
                diff_kind: String::new(),
                detail: String::new(),
            });
        } else {
            outcomes.push(CaseOutcome {
                name: name.clone(),
                passed: false,
                diff_kind: "value".into(),
                detail: format!("svg sha256 {actual} != golden {expected}"),
            });
        }
    }
    Ok(outcomes)
}

/// Runs every case of `suite` under `corpus_dir` against its golden file.
pub fn run_oracle_suite(corpus_dir: &Path, suite: &str) -> Result<Vec<CaseOutcome>, AdytumError> {
    let cases_dir = corpus_dir.join("cases").join(suite);
    let golden_dir = corpus_dir.join("golden").join(suite);
    let entries = std::fs::read_dir(&cases_dir).map_err(|e| {
        rt_error(
            "Adytum:OracleMissingSuite",
            format!("cannot read {}: {e}", cases_dir.display()),
        )
    })?;
    let mut files: Vec<_> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("m"))
        .collect();
    files.sort();
    let mut outcomes = Vec::with_capacity(files.len());
    for file in files {
        let name = file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("case")
            .to_string();
        let source = std::fs::read_to_string(&file).map_err(|e| {
            rt_error(
                "Adytum:OracleIo",
                format!("cannot read {}: {e}", file.display()),
            )
        })?;
        let golden_path = golden_dir.join(format!("{name}.json"));
        let golden: serde_json::Value = match std::fs::read_to_string(&golden_path) {
            Ok(text) => serde_json::from_str(&text).map_err(|e| {
                rt_error(
                    "Adytum:OracleGolden",
                    format!("bad golden {}: {e}", golden_path.display()),
                )
            })?,
            Err(_) => {
                outcomes.push(CaseOutcome {
                    name,
                    passed: false,
                    diff_kind: "missing".into(),
                    detail: format!("no golden file at {}", golden_path.display()),
                });
                continue;
            }
        };
        let schema = golden.get("schema").and_then(|v| v.as_str());
        if !matches!(schema, Some(GOLDEN_SCHEMA) | Some(GOLDEN_SCHEMA_V2)) {
            outcomes.push(CaseOutcome {
                name,
                passed: false,
                diff_kind: "missing".into(),
                detail: "golden schema mismatch".into(),
            });
            continue;
        }
        outcomes.push(compare_case(&name, &source, &golden));
    }
    Ok(outcomes)
}

/// Validates a golden source annotation.
fn validate_source(kind: &str, note: &str) -> Result<(), AdytumError> {
    match kind {
        "analytic" | "self-recorded" => {}
        other => {
            return Err(rt_error(
                "Adytum:OracleGolden",
                format!(
                    "unknown golden source kind '{other}' (expected analytic or self-recorded)"
                ),
            ));
        }
    }
    if kind == "self-recorded" && note.chars().count() < 8 {
        return Err(rt_error(
            "Adytum:OracleGolden",
            "self-recorded golden requires a note of at least 8 characters",
        ));
    }
    Ok(())
}

/// Reads `corpus/cases/<suite>/<name>.meta` (`{"source":{kind,note}}`).
fn read_case_meta(cases_dir: &Path, name: &str) -> Option<(String, String)> {
    let text = std::fs::read_to_string(cases_dir.join(format!("{name}.meta"))).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let src = v.get("source").unwrap_or(&v);
    let kind = src.get("kind")?.as_str()?.to_string();
    let note = src
        .get("note")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    Some((kind, note))
}

fn existing_source(golden_path: &Path) -> Option<(String, String)> {
    let text = std::fs::read_to_string(golden_path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let src = v.get("source")?;
    let kind = src.get("kind")?.as_str()?.to_string();
    let note = src
        .get("note")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    Some((kind, note))
}

/// Records self-developed goldens for a suite (v2 schema with `source`).
/// Source resolution: CLI `--source/--note` > per-case `<id>.meta` file >
/// the existing golden's `source` > `self-recorded` with default note.
pub fn record_self_golden(corpus_dir: &Path, suite: &str) -> Result<usize, AdytumError> {
    record_self_golden_with(corpus_dir, suite, None, None)
}

/// Like [`record_self_golden`] but with an explicit source override.
pub fn record_self_golden_with(
    corpus_dir: &Path,
    suite: &str,
    source_kind: Option<&str>,
    source_note: Option<&str>,
) -> Result<usize, AdytumError> {
    let cases_dir = corpus_dir.join("cases").join(suite);
    let golden_dir = corpus_dir.join("golden").join(suite);
    std::fs::create_dir_all(&golden_dir)
        .map_err(|e| rt_error("Adytum:OracleIo", format!("cannot create goldens: {e}")))?;
    let mut files: Vec<_> = std::fs::read_dir(&cases_dir)
        .map_err(|e| {
            rt_error(
                "Adytum:OracleIo",
                format!("cannot read {}: {e}", cases_dir.display()),
            )
        })?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("m"))
        .collect();
    files.sort();
    let mut count = 0usize;
    for file in files {
        let name = file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("case")
            .to_string();
        let source = std::fs::read_to_string(&file).map_err(|e| {
            rt_error(
                "Adytum:OracleIo",
                format!("cannot read {}: {e}", file.display()),
            )
        })?;
        let rel = format!("corpus/cases/{suite}/{name}.m");
        let (error, class, size, value) = match adytum_vm::eval_capture(&source, &name, "result") {
            Ok(v) => {
                let dims = v.dims();
                let size: Vec<usize> = dims.as_slice().to_vec();
                (
                    serde_json::Value::Null,
                    v.class_name().to_string(),
                    size,
                    dump_value(&v),
                )
            }
            Err(AdytumError::Runtime { id, message })
            | Err(AdytumError::RuntimeAt { id, message, .. }) => (
                serde_json::json!({"identifier": id, "message": message}),
                String::new(),
                Vec::new(),
                serde_json::json!({"kind": "none"}),
            ),
            Err(other) => (
                serde_json::json!({"identifier": "Adytum:Fatal", "message": other.to_string()}),
                String::new(),
                Vec::new(),
                serde_json::json!({"kind": "none"}),
            ),
        };
        let out = golden_dir.join(format!("{name}.json"));
        let (kind, note) = if let Some(k) = source_kind {
            (k.to_string(), source_note.unwrap_or("").to_string())
        } else if let Some((k, n)) = read_case_meta(&cases_dir, &name) {
            (k, n)
        } else if let Some((k, n)) = existing_source(&out) {
            (k, n)
        } else {
            ("self-recorded".to_string(), DEFAULT_SELF_NOTE.to_string())
        };
        if let Err(e) = validate_source(&kind, &note) {
            return Err(rt_error(
                "Adytum:OracleGolden",
                format!("{suite}/{name}: {e}"),
            ));
        }
        let doc = serde_json::json!({
            "schema": GOLDEN_SCHEMA_V2,
            "case": rel,
            "source": {"kind": kind, "note": note},
            "oracle": {"name": "adytum", "version": env!("CARGO_PKG_VERSION")},
            "error": error,
            "class": class,
            "size": size,
            "value": value,
        });
        std::fs::write(&out, format!("{doc}\n")).map_err(|e| {
            rt_error(
                "Adytum:OracleIo",
                format!("cannot write {}: {e}", out.display()),
            )
        })?;
        count += 1;
    }
    Ok(count)
}

/// Reads the oracle identity from `corpus/oracle.json` if present.
pub fn oracle_identity(corpus_dir: &Path) -> (String, String) {
    let path = corpus_dir.join("oracle.json");
    if let Ok(text) = std::fs::read_to_string(path) {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) {
            let name = json
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("adytum");
            let version = json
                .get("version")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            return (name.to_string(), version.to_string());
        }
    }
    ("adytum".into(), "unknown".into())
}

/// Converts value-like ordering helpers used by tests.
pub fn char_text(value: &Value) -> Option<String> {
    match value {
        Value::Char(a) => {
            Some(CharArray::from_column_major(a.dims().clone(), a.data().to_vec()).as_string())
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use adytum_core::NumericArray;

    #[test]
    fn dump_matches_expected_shape() {
        let v = Value::Double(NumericArray::from_column_major(
            adytum_core::Dims::matrix(1, 2),
            vec![1.0, 2.0],
        ));
        let d = dump_value(&v);
        assert_eq!(d["kind"], "numeric");
        assert_eq!(d["re"][1], 2.0);
    }

    #[test]
    fn compare_handles_error_mapping() {
        let golden = serde_json::json!({
            "schema": GOLDEN_SCHEMA,
            "error": {"identifier": "Octave:undefined-function", "message": "x"},
            "class": "", "size": [], "value": {"kind": "none"}
        });
        let outcome = compare_case("t", "undefined_xyz();\nresult = 1;\n", &golden);
        assert!(outcome.passed, "{}", outcome.detail);
    }

    #[test]
    fn compare_numeric_tolerance() {
        let golden = serde_json::json!({
            "schema": GOLDEN_SCHEMA,
            "error": null, "class": "double", "size": [1, 1],
            "value": {"kind": "numeric", "re": [3.0], "im": [0.0]}
        });
        let outcome = compare_case("t", "result = 1 + 2;\n", &golden);
        assert!(outcome.passed, "{}", outcome.detail);
        let outcome = compare_case("t", "result = 4;\n", &golden);
        assert!(!outcome.passed);
        assert_eq!(outcome.diff_kind, "value");
    }
}
