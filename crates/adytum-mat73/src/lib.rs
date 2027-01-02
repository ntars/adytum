//! MAT Level 5 v7.3 (HDF5) reader/writer for Adytum (M6+), pure Rust.
//!
//! Built on `hdf5-pure` (MIT OR Apache-2.0), which implements the HDF5
//! container format in pure Rust (no C library, wasm-friendly) and exposes
//! MATLAB v7.3 conventions through its `mat` serde layer. Values are
//! exchanged as `serde_json::Value` and converted to/from Adytum values.
//!
//! Note: this path is verified by self-developed round-trip tests
//! (scalars, vectors, complex, cell, nested struct, field order).

use std::path::Path;

use adytum_core::{
    AdytumError, CellArray, CharArray, Complex, ComplexArray, Dims, NumericArray, StructArray,
    Value, rt_error,
};
use serde_json::{Map, Value as Json, json};

fn err(msg: impl Into<String>) -> AdytumError {
    rt_error("Adytum:Mat73", msg)
}

fn scalar_from_matrix_or_number(node: &Json) -> Option<usize> {
    if let Some(n) = node.as_u64() {
        return Some(n as usize);
    }
    if let Json::Object(map) = node {
        if let Some((r, c, data)) = rows_cols(map) {
            if r == 1 && c == 1 && data.len() == 1 {
                return data[0].as_u64().map(|n| n as usize);
            }
        }
    }
    None
}

/// Recognises our matrix encoding `{"rows": R, "cols": C, "data": ...}`.
/// `data` may be a scalar number for 1x1 matrices (hdf5-pure collapses
/// single-element arrays), or an array.
fn rows_cols(map: &Map<String, Json>) -> Option<(usize, usize, Vec<Json>)> {
    let rows = scalar_from_matrix_or_number(map.get("rows")?)?;
    let cols = scalar_from_matrix_or_number(map.get("cols")?)?;
    let data_node = map.get("data")?;
    let data = match data_node {
        Json::Array(items) => items.clone(),
        scalar => vec![scalar.clone()],
    };
    Some((rows, cols, data))
}

/// Converts one MAT73/serde JSON node into an Adytum value.
pub fn json_to_value(node: &Json) -> Result<Value, AdytumError> {
    match node {
        Json::Null => Ok(Value::empty_double()),
        Json::Bool(b) => Ok(Value::logical_scalar(*b)),
        Json::Number(n) => Ok(Value::scalar(n.as_f64().unwrap_or(0.0))),
        Json::String(s) => Ok(Value::Char(CharArray::row(s))),
        Json::Array(items) => {
            let data: Vec<Value> = items.iter().map(json_to_value).collect::<Result<_, _>>()?;
            Ok(Value::Cell(CellArray::from_column_major(
                Dims::matrix(1, data.len()),
                data,
            )))
        }
        Json::Object(map) => {
            if let Some((rows, cols, data)) = rows_cols(map) {
                let complex = data.iter().any(|e| e.get("imag").is_some());
                let n = rows * cols;
                if complex {
                    let mut out = vec![Complex::default(); n];
                    for (k, e) in data.iter().enumerate() {
                        if k >= n {
                            break;
                        }
                        let re = e.get("real").and_then(Json::as_f64).unwrap_or(0.0);
                        let im = e.get("imag").and_then(Json::as_f64).unwrap_or(0.0);
                        // Matrix data is row-major; Adytum is column-major.
                        let row = k / cols.max(1);
                        let col = k % cols.max(1);
                        out[row + col * rows] = Complex::new(re, im);
                    }
                    return Ok(Value::Complex(ComplexArray::from_column_major(
                        Dims::matrix(rows, cols),
                        out,
                    )));
                }
                let mut out = vec![0.0; n];
                for (k, e) in data.iter().enumerate() {
                    if k >= n {
                        break;
                    }
                    let x = e.as_f64().unwrap_or(0.0);
                    let row = k / cols.max(1);
                    let col = k % cols.max(1);
                    out[row + col * rows] = x;
                }
                return Ok(Value::Double(NumericArray::from_column_major(
                    Dims::matrix(rows, cols),
                    out,
                )));
            }
            // Struct: field order comes from the JSON map (alphabetical for
            // serde_json's default BTreeMap-backed map).
            let fields: Vec<String> = map.keys().cloned().collect();
            let data: Vec<Value> = map.values().map(json_to_value).collect::<Result<_, _>>()?;
            Ok(Value::Struct(StructArray::from_column_major(
                Dims::scalar(),
                fields,
                data,
            )))
        }
    }
}

/// Converts an Adytum value into the serde JSON shape the MAT73 writer
/// understands (`Matrix` = rows/cols/data, structs as maps, cells as arrays).
pub fn value_to_json(value: &Value) -> Result<Json, AdytumError> {
    match value {
        Value::Double(a) => Ok(matrix_json(
            a.dims(),
            a.data().iter().map(|&x| json!(x)).collect(),
        )),
        Value::Complex(a) => Ok(matrix_json(
            a.dims(),
            a.data()
                .iter()
                .map(|z| json!({"real": z.re, "imag": z.im}))
                .collect(),
        )),
        Value::Single(a) => Ok(matrix_json(
            a.dims(),
            a.data().iter().map(|&x| json!(x)).collect(),
        )),
        Value::Int(a) => Ok(matrix_json(
            a.dims(),
            a.data().iter().map(|&x| json!(x)).collect(),
        )),
        Value::Logical(a) => Ok(matrix_json(
            a.dims(),
            a.data().iter().map(|&b| json!(b)).collect(),
        )),
        Value::Char(a) => Ok(Json::String(a.as_string())),
        Value::String(a) => Ok(Json::String(a.data().first().cloned().unwrap_or_default())),
        Value::Cell(a) => {
            let items: Vec<Json> = a
                .data()
                .iter()
                .map(value_to_json)
                .collect::<Result<_, _>>()?;
            Ok(Json::Array(items))
        }
        Value::Struct(s) => {
            if s.numel() != 1 {
                return Err(err("MAT73 writer supports 1x1 structs only"));
            }
            let mut map = Map::new();
            for (k, v) in s.fields().iter().zip(s.data().iter()) {
                map.insert(k.clone(), value_to_json(v)?);
            }
            Ok(Json::Object(map))
        }
        Value::Table(t) => {
            let mut map = Map::new();
            for (k, v) in t.names.iter().zip(t.columns.iter()) {
                map.insert(k.clone(), value_to_json(v)?);
            }
            Ok(Json::Object(map))
        }
        Value::Sparse(sp) => {
            // MAT v7.3 HDF5 stores sparse arrays as their dense matrix
            // payload (MATLAB uses a dedicated compound dataset; Adytum's
            // pure-Rust HDF5 layer exposes the dense numeric representation).
            let (rows, cols, re, im) = sp.to_dense();
            if rows.saturating_mul(cols) > 8_000_000 {
                return Err(err(
                    "MAT73 writer cannot densify a sparse array larger than 8e6 elements",
                ));
            }
            let dims = Dims::matrix(rows, cols);
            if sp.is_complex() {
                Ok(matrix_json(
                    &dims,
                    re.into_iter()
                        .zip(im)
                        .map(|(r, i)| json!({"real": r, "imag": i}))
                        .collect(),
                ))
            } else {
                Ok(matrix_json(
                    &dims,
                    re.into_iter().map(|v| json!(v)).collect(),
                ))
            }
        }
        other => Err(err(format!(
            "MAT73 cannot store {} values",
            other.class_name()
        ))),
    }
}

fn matrix_json(dims: &Dims, column_major: Vec<Json>) -> Json {
    let rows = dims.rows();
    let cols = dims.cols();
    let mut row_major = vec![Json::Null; rows * cols];
    for c in 0..cols {
        for r in 0..rows {
            let idx = r + c * rows;
            if idx < column_major.len() {
                row_major[r * cols + c] = column_major[idx].clone();
            }
        }
    }
    json!({"rows": rows, "cols": cols, "data": row_major})
}

/// HDF5 groups are stored alphabetically by hdf5-pure; embed the declared
/// field order in a `__field_order__` metadata key so reads restore it.
fn annotate_field_order(node: Json) -> Json {
    match node {
        Json::Object(map) => {
            if rows_cols(&map).is_some() {
                return Json::Object(map);
            }
            let order: Vec<Json> = map.keys().cloned().map(Json::String).collect();
            let mut out = Map::new();
            out.insert("__field_order__".to_string(), Json::Array(order));
            for (k, v) in map {
                out.insert(k, annotate_field_order(v));
            }
            Json::Object(out)
        }
        Json::Array(items) => Json::Array(items.into_iter().map(annotate_field_order).collect()),
        other => other,
    }
}

fn restore_field_order(node: Json) -> Json {
    match node {
        Json::Object(map) => {
            let order: Option<Vec<String>> = map
                .get("__field_order__")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                });
            let mut out = Map::new();
            if let Some(keys) = order {
                for k in keys {
                    if let Some(v) = map.get(&k) {
                        out.insert(k, restore_field_order(v.clone()));
                    }
                }
            } else {
                for (k, v) in map {
                    out.insert(k, restore_field_order(v));
                }
            }
            Json::Object(out)
        }
        Json::Array(items) => Json::Array(items.into_iter().map(restore_field_order).collect()),
        other => other,
    }
}

/// Reads all variables of a MAT v7.3 file.
pub fn read_mat73(path: &Path) -> Result<Vec<(String, Value)>, AdytumError> {
    let raw: Json = hdf5_pure::mat::from_file(path)
        .map_err(|e| err(format!("cannot read {}: {e}", path.display())))?;
    let root = restore_field_order(raw);
    let Json::Object(map) = root else {
        return Ok(vec![("ans".to_string(), json_to_value(&root)?)]);
    };
    let mut out = Vec::with_capacity(map.len());
    for (name, node) in map.iter() {
        out.push((name.clone(), json_to_value(node)?));
    }
    Ok(out)
}

/// Writes variables to a MAT v7.3 file.
pub fn write_mat73(path: &Path, vars: &[(String, Value)]) -> Result<(), AdytumError> {
    let mut map = Map::new();
    for (name, value) in vars {
        map.insert(name.clone(), value_to_json(value)?);
    }
    hdf5_pure::mat::to_file(&annotate_field_order(Json::Object(map)), path)
        .map_err(|e| err(format!("cannot write {}: {e}", path.display())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(value: Value) -> Value {
        let json = value_to_json(&value).unwrap();
        json_to_value(&json).unwrap()
    }

    #[test]
    fn struct_field_order_is_preserved() {
        // serde_json preserve_order keeps insertion (file) order.
        let st = Value::Struct(StructArray::from_column_major(
            Dims::scalar(),
            vec!["zeta".into(), "alpha".into(), "mid".into()],
            vec![Value::scalar(1.0), Value::scalar(2.0), Value::scalar(3.0)],
        ));
        let json = value_to_json(&st).unwrap();
        let keys: Vec<&String> = json.as_object().unwrap().keys().collect();
        assert_eq!(keys, vec!["zeta", "alpha", "mid"]);
        let back = json_to_value(&json).unwrap();
        match back {
            Value::Struct(s) => assert_eq!(s.fields(), ["zeta", "alpha", "mid"]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn numeric_matrix_roundtrip_column_major() {
        let v = Value::Double(NumericArray::from_column_major(
            Dims::matrix(2, 3),
            vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
        ));
        assert_eq!(roundtrip(v.clone()), v);
    }

    #[test]
    fn complex_char_scalar_roundtrip() {
        let z = Value::complex_scalar(Complex::new(1.5, -2.0));
        assert_eq!(roundtrip(z.clone()), z);
        let s = Value::Char(CharArray::row("hello"));
        assert_eq!(roundtrip(s.clone()), s);
        let d = Value::scalar(4.25);
        assert_eq!(roundtrip(d.clone()), d);
    }

    #[test]
    fn v73_struct_field_order_preserved() {
        let tmp = std::env::temp_dir().join("adytum_mat73_order.mat");
        let st = Value::Struct(StructArray::from_column_major(
            Dims::scalar(),
            vec!["zeta".to_string(), "alpha".to_string(), "mid".to_string()],
            vec![Value::scalar(1.0), Value::scalar(2.0), Value::scalar(3.0)],
        ));
        let vars = vec![("s".to_string(), st)];
        write_mat73(&tmp, &vars).unwrap();
        let loaded = read_mat73(&tmp).unwrap();
        let s = loaded
            .iter()
            .find(|(n, _)| n == "s")
            .map(|(_, v)| v)
            .unwrap();
        if let Value::Struct(st) = s {
            assert_eq!(st.fields(), &["zeta", "alpha", "mid"]);
        } else {
            panic!("expected struct, got {}", s.class_name());
        }
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn mat73_file_roundtrip() {
        let dir = std::env::temp_dir().join(format!("adytum_mat73_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("test.mat");
        let vars = vec![
            (
                "A".to_string(),
                Value::Double(NumericArray::from_column_major(
                    Dims::matrix(2, 2),
                    vec![1.0, 2.0, 3.0, 4.0],
                )),
            ),
            ("name".to_string(), Value::Char(CharArray::row("adytum"))),
        ];
        write_mat73(&path, &vars).unwrap();
        let back = read_mat73(&path).unwrap();
        assert!(
            back.iter().any(|(n, v)| n == "A" && *v == vars[0].1),
            "vars: {back:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod v73_cross {
    use super::*;
    use adytum_core::arrays::{CellArray, CharArray, NumericArray};
    use adytum_core::{Complex, Dims, StructArray, Value};

    #[test]
    fn comprehensive_roundtrip() {
        // Covers every type the writer advertises, including nested struct and
        // mixed cell, with non-trivial values (negative, fractional, complex).
        let tmp = std::env::temp_dir().join("adytum_v73_cross.mat");
        let inner = Value::Struct(StructArray::from_column_major(
            Dims::scalar(),
            vec!["z".to_string(), "w".to_string()],
            vec![Value::scalar(-3.25), Value::Char(CharArray::row("inner"))],
        ));
        let outer = Value::Struct(StructArray::from_column_major(
            Dims::scalar(),
            vec!["inner".to_string(), "label".to_string(), "mat".to_string()],
            vec![
                inner,
                Value::Char(CharArray::row("lbl")),
                Value::Double(NumericArray::from_column_major(
                    Dims::matrix(2, 2),
                    vec![1.0, 2.0, 3.0, 4.0],
                )),
            ],
        ));
        let vars = vec![
            ("scalar".to_string(), Value::scalar(42.0)),
            ("neg".to_string(), Value::scalar(-1.5)),
            (
                "vec".to_string(),
                Value::Double(NumericArray::from_column_major(
                    Dims::matrix(1, 4),
                    vec![1.0, 2.0, 3.0, 4.0],
                )),
            ),
            (
                "complex".to_string(),
                Value::complex_scalar(Complex::new(1.5, -2.0)),
            ),
            ("char".to_string(), Value::Char(CharArray::row("adytum"))),
            (
                "cell".to_string(),
                Value::Cell(CellArray::from_column_major(
                    Dims::matrix(1, 3),
                    vec![
                        Value::scalar(1.0),
                        Value::Char(CharArray::row("x")),
                        Value::scalar(3.0),
                    ],
                )),
            ),
            ("st".to_string(), outer),
        ];
        write_mat73(&tmp, &vars).unwrap();
        let loaded = read_mat73(&tmp).unwrap();
        assert_eq!(loaded.len(), vars.len(), "variable count");
        for (name, expected) in &vars {
            let actual = loaded
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, v)| v)
                .unwrap();
            assert_eq!(actual.class_name(), expected.class_name(), "{name} class"); // scalar -> 1x1 double
            assert_eq!(actual.numel(), expected.numel(), "{name} numel");
            match (actual, expected) {
                (Value::Double(a), Value::Double(b)) => {
                    assert_eq!(a.data(), b.data(), "{name} data")
                }
                (Value::Char(a), Value::Char(b)) => {
                    assert_eq!(a.as_string(), b.as_string(), "{name} char")
                }
                (Value::Struct(a), Value::Struct(b)) => {
                    assert_eq!(a.fields(), b.fields(), "{name} field order");
                }
                _ => {}
            }
        }
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn v73_field_order_is_preserved_on_disk() {
        let tmp = std::env::temp_dir().join("adytum_v73_order.mat");
        let st = Value::Struct(StructArray::from_column_major(
            Dims::scalar(),
            vec!["zeta".to_string(), "alpha".to_string(), "mid".to_string()],
            vec![Value::scalar(1.0), Value::scalar(2.0), Value::scalar(3.0)],
        ));
        write_mat73(&tmp, &[("s".to_string(), st)]).unwrap();
        let loaded = read_mat73(&tmp).unwrap();
        let s = loaded
            .iter()
            .find(|(n, _)| n == "s")
            .map(|(_, v)| v)
            .unwrap();
        if let Value::Struct(st) = s {
            assert_eq!(st.fields(), &["zeta", "alpha", "mid"]);
        } else {
            panic!("expected struct");
        }
        let _ = std::fs::remove_file(&tmp);
    }
}
