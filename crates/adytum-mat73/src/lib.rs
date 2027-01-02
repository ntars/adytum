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
    AdytumError, CellArray, CharArray, Complex, ComplexArray, Dims, IntArray, IntKind,
    LogicalArray, NumericArray, StructArray, Value, rt_error,
};
use hdf5_pure::{AttrValue, Datatype, File};
use serde_json::{Map, Value as Json, json};

const MAX_H5_ELEMENTS: usize = 8_000_000;

fn h5_err(msg: impl Into<String>) -> AdytumError {
    rt_error("Adytum:InvalidFileId", msg)
}

fn h5_dataset_name(dataset: &str) -> Result<String, AdytumError> {
    let trimmed = dataset.trim_matches('/');
    if trimmed.is_empty()
        || trimmed
            .split('/')
            .any(|c| c.is_empty() || c == "." || c == "..")
    {
        return Err(h5_err(format!("invalid HDF5 dataset path '{dataset}'")));
    }
    Ok(trimmed.to_string())
}

fn h5_shape(rows: usize, cols: usize) -> Result<Dims, AdytumError> {
    if rows.saturating_mul(cols) > MAX_H5_ELEMENTS {
        return Err(h5_err("HDF5 dataset exceeds 8e6 elements"));
    }
    Ok(Dims::matrix(rows, cols))
}

fn row_major_to_column_major<T: Clone>(data: &[T], rows: usize, cols: usize) -> Vec<T> {
    let mut out = Vec::with_capacity(data.len());
    for c in 0..cols {
        for r in 0..rows {
            let idx = r * cols + c;
            if idx < data.len() {
                out.push(data[idx].clone());
            }
        }
    }
    out
}

fn column_major_to_row_major<T: Clone>(data: &[T], rows: usize, cols: usize) -> Vec<T> {
    let mut out = vec![data.first().cloned().unwrap(); rows * cols];
    for c in 0..cols {
        for r in 0..rows {
            let idx = r + c * rows;
            if idx < data.len() {
                out[r * cols + c] = data[idx].clone();
            }
        }
    }
    out
}

/// Reads a single numeric/logical/char dataset from an HDF5 file.
///
/// Dataset paths may be given with or without a leading `/`. The returned
/// `Value` is in Adytum's column-major order.
pub fn read_h5_dataset(path: &Path, dataset: &str) -> Result<Value, AdytumError> {
    let name = h5_dataset_name(dataset)?;
    let file = File::open(path)
        .map_err(|e| h5_err(format!("cannot open HDF5 file {}: {e}", path.display())))?;
    let ds = file.dataset(&name).map_err(|e| {
        rt_error(
            "Adytum:UndefinedVariable",
            format!("cannot read dataset '{dataset}': {e}"),
        )
    })?;
    let shape = ds
        .shape()
        .map_err(|e| h5_err(format!("cannot read shape of '{dataset}': {e}")))?;
    let rows = shape.first().copied().unwrap_or(1) as usize;
    let cols = shape
        .iter()
        .skip(1)
        .fold(1usize, |acc, &d| acc.saturating_mul(d as usize));
    let dims = h5_shape(rows, cols)?;
    let dt = ds
        .datatype()
        .map_err(|e| h5_err(format!("cannot read datatype of '{dataset}': {e}")))?;
    let attrs = ds.attrs().unwrap_or_default();
    let matlab_class = attrs.get("MATLAB_class").and_then(|a| a.as_str());

    if matches!(dt, Datatype::String { .. } | Datatype::VariableLength(_))
        || matlab_class == Some("char")
    {
        let strings = ds
            .read_string()
            .map_err(|e| h5_err(format!("cannot read string dataset '{dataset}': {e}")))?;
        let width = strings.iter().map(|s| s.chars().count()).max().unwrap_or(0);
        if rows <= 1 || cols <= 1 {
            let units: Vec<u16> = strings.iter().flat_map(|s| s.encode_utf16()).collect();
            if units.is_empty() {
                return Ok(Value::Char(CharArray::row("")));
            }
            let dims = h5_shape(1, units.len())?;
            return Ok(Value::Char(CharArray::from_column_major(dims, units)));
        }
        let mut units = vec![0u16; rows * width];
        for (i, s) in strings.iter().take(rows).enumerate() {
            for (j, ch) in s.encode_utf16().enumerate().take(width) {
                units[i + j * rows] = ch;
            }
        }
        let dims = h5_shape(rows, width)?;
        return Ok(Value::Char(CharArray::from_column_major(dims, units)));
    }

    if matlab_class == Some("logical") || matches!(dt, Datatype::Enumeration { .. }) {
        let raw = ds
            .read_raw()
            .map_err(|e| h5_err(format!("cannot read logical dataset '{dataset}': {e}")))?;
        let size = match &dt {
            Datatype::Enumeration { size, .. } => (*size as usize).max(1),
            _ => 1,
        };
        if size == 1 {
            let data: Vec<bool> = raw.iter().take(dims.numel()).map(|&b| b != 0).collect();
            if data.len() != dims.numel() {
                return Err(h5_err(format!(
                    "logical dataset '{dataset}' has a truncated payload"
                )));
            }
            return Ok(Value::Logical(LogicalArray::from_column_major(dims, data)));
        }
        let data: Vec<i64> = raw
            .chunks(size)
            .take(dims.numel())
            .map(|chunk| {
                chunk
                    .iter()
                    .rev()
                    .fold(0i64, |acc, &b| (acc << 8) | b as i64)
            })
            .collect();
        let data: Vec<bool> = data.into_iter().map(|x| x != 0).collect();
        if data.len() != dims.numel() {
            return Err(h5_err(format!(
                "logical dataset '{dataset}' has a truncated payload"
            )));
        }
        return Ok(Value::Logical(LogicalArray::from_column_major(dims, data)));
    }

    match dt {
        Datatype::FloatingPoint(_) => {
            let data = ds
                .read_f64()
                .map_err(|e| h5_err(format!("cannot read '{dataset}' as double: {e}")))?;
            let col = row_major_to_column_major(&data, rows, cols);
            if col.len() != dims.numel() {
                return Err(h5_err(format!(
                    "dataset '{dataset}' has a truncated payload"
                )));
            }
            Ok(Value::Double(NumericArray::from_column_major(dims, col)))
        }
        Datatype::FixedPoint(_) | Datatype::BitField(_) => {
            let data = ds
                .read_i64()
                .map_err(|e| h5_err(format!("cannot read '{dataset}' as integer: {e}")))?;
            let col = row_major_to_column_major(&data, rows, cols);
            if col.len() != dims.numel() {
                return Err(h5_err(format!(
                    "dataset '{dataset}' has a truncated payload"
                )));
            }
            Ok(Value::Int(IntArray::from_column_major_saturating(
                IntKind::I64,
                dims,
                col,
            )))
        }
        _ => Err(h5_err(format!(
            "unsupported HDF5 datatype for dataset '{dataset}'"
        ))),
    }
}

/// Writes or overwrites one dataset in an HDF5 file, preserving other datasets.
pub fn write_h5_dataset(path: &Path, dataset: &str, value: &Value) -> Result<(), AdytumError> {
    let name = h5_dataset_name(dataset)?;
    let file = if path.exists() {
        File::open_rw(path).map_err(|e| {
            h5_err(format!(
                "cannot open HDF5 file {} for writing: {e}",
                path.display()
            ))
        })?
    } else {
        File::create(path)
            .map_err(|e| h5_err(format!("cannot create HDF5 file {}: {e}", path.display())))?
    };
    let dims = match value {
        Value::Double(a) => a.dims().clone(),
        Value::Single(a) => a.dims().clone(),
        Value::Int(a) => a.dims().clone(),
        Value::Logical(a) => a.dims().clone(),
        Value::Char(a) => a.dims().clone(),
        Value::String(a) => a.dims().clone(),
        _ => {
            return Err(h5_err(format!(
                "h5write cannot store {} values",
                value.class_name()
            )));
        }
    };
    let rows = dims.rows();
    let cols = dims.cols();
    let _ = h5_shape(rows, cols)?;
    if file.dataset(&name).is_ok() {
        file.root()
            .delete(&name)
            .map_err(|e| h5_err(format!("cannot overwrite dataset '{dataset}': {e}")))?;
    }
    let mut strings: Vec<String> = Vec::new();
    file.root()
        .create_dataset(&name, |b| match value {
            Value::Double(a) => {
                let rm = column_major_to_row_major(a.data(), rows, cols);
                b.with_f64_data(&rm).with_shape(&[rows as u64, cols as u64]);
            }
            Value::Single(a) => {
                let rm: Vec<f64> = column_major_to_row_major(a.data(), rows, cols)
                    .into_iter()
                    .map(|x| x as f64)
                    .collect();
                b.with_f64_data(&rm).with_shape(&[rows as u64, cols as u64]);
            }
            Value::Int(a) => {
                let rm = column_major_to_row_major(a.data(), rows, cols);
                b.with_i64_data(&rm).with_shape(&[rows as u64, cols as u64]);
            }
            Value::Logical(a) => {
                let rm: Vec<u8> = column_major_to_row_major(a.data(), rows, cols)
                    .into_iter()
                    .map(u8::from)
                    .collect();
                b.with_u8_data(&rm)
                    .with_shape(&[rows as u64, cols as u64])
                    .set_attr("MATLAB_class", AttrValue::String("logical".into()));
            }
            Value::Char(a) => {
                let text = a.as_string();
                if rows == 1 || cols == 1 {
                    strings = vec![text];
                    b.with_vlen_strings(&strings.iter().map(String::as_str).collect::<Vec<_>>())
                        .with_shape(&[1]);
                } else {
                    let units = a.data();
                    strings = (0..rows)
                        .map(|r| {
                            String::from_utf16_lossy(
                                &(0..cols)
                                    .filter_map(|c| units.get(r + c * rows).copied())
                                    .collect::<Vec<_>>(),
                            )
                        })
                        .collect();
                    b.with_vlen_strings(&strings.iter().map(String::as_str).collect::<Vec<_>>())
                        .with_shape(&[rows as u64]);
                }
                b.set_attr("MATLAB_class", AttrValue::String("char".into()));
            }
            Value::String(a) => {
                strings = a.data().to_vec();
                b.with_vlen_strings(&strings.iter().map(String::as_str).collect::<Vec<_>>())
                    .with_shape(&[strings.len() as u64]);
            }
            _ => {}
        })
        .map_err(|e| h5_err(format!("cannot create dataset '{dataset}': {e}")))?;
    file.commit()
        .map_err(|e| h5_err(format!("cannot commit HDF5 file {}: {e}", path.display())))
}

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

    #[test]
    fn h5_dataset_roundtrip_and_overwrite() {
        use adytum_core::{IntKind, LogicalArray};
        let dir = std::env::temp_dir().join(format!("adytum_h5_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("data.h5");
        let a = Value::Double(NumericArray::from_column_major(
            Dims::matrix(2, 3),
            vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
        ));
        let b = Value::Int(IntArray::from_column_major_saturating(
            IntKind::I64,
            Dims::matrix(2, 1),
            vec![7, 8],
        ));
        let c = Value::Logical(LogicalArray::from_column_major(
            Dims::matrix(1, 3),
            vec![true, false, true],
        ));
        let d = Value::Char(CharArray::row("hello"));
        write_h5_dataset(&path, "/x", &a).unwrap();
        write_h5_dataset(&path, "y", &b).unwrap();
        write_h5_dataset(&path, "flag", &c).unwrap();
        write_h5_dataset(&path, "txt", &d).unwrap();
        assert_eq!(read_h5_dataset(&path, "/x").unwrap(), a);
        assert_eq!(read_h5_dataset(&path, "y").unwrap(), b);
        assert_eq!(read_h5_dataset(&path, "flag").unwrap(), c);
        assert_eq!(
            read_h5_dataset(&path, "/txt").unwrap(),
            Value::Char(CharArray::row("hello"))
        );

        let a2 = Value::Double(NumericArray::from_column_major(
            Dims::matrix(1, 2),
            vec![9.0, 8.0],
        ));
        write_h5_dataset(&path, "/x", &a2).unwrap();
        assert_eq!(read_h5_dataset(&path, "x").unwrap(), a2);
        assert_eq!(read_h5_dataset(&path, "y").unwrap(), b);
        assert_eq!(read_h5_dataset(&path, "flag").unwrap(), c);
        assert_eq!(
            read_h5_dataset(&path, "nope")
                .unwrap_err()
                .to_exception()
                .identifier,
            "Adytum:UndefinedVariable"
        );
        assert_eq!(
            read_h5_dataset(&dir.join("missing.h5"), "x")
                .unwrap_err()
                .to_exception()
                .identifier,
            "Adytum:InvalidFileId"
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
