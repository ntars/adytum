//! `jsonencode` / `jsondecode`: JSON ⟷ `Value` conversion.
//!
//! The mapping follows the MATLAB conventions used by the self-developed
//! corpus: numbers ↔ double, logical ↔ bool, char/string ↔ string, cell ↔
//! JSON array, struct ↔ object, numeric arrays ↔ nested arrays (row-major in
//! JSON, column-major in memory).

use adytum_core::{
    AdytumError, CellArray, CharArray, Dims, LogicalArray, NumericArray, StructArray, Value,
    rt_error,
};
use serde_json::{Map, Value as Json};

type R = Result<Value, AdytumError>;

fn first(args: &[Value]) -> Result<&Value, AdytumError> {
    args.first()
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "not enough input arguments"))
}

fn numeric_json(f: f64) -> Json {
    if !f.is_finite() {
        Json::Null
    } else if f.fract() == 0.0 && f.abs() < 9.0e15 {
        Json::Number(serde_json::Number::from(f as i64))
    } else {
        serde_json::Number::from_f64(f)
            .map(Json::Number)
            .unwrap_or(Json::Null)
    }
}

fn numeric_to_json(dims: &Dims, data: &[f64]) -> Json {
    let (r, c) = (dims.rows(), dims.cols());
    if r == 1 && c == 1 {
        return numeric_json(data[0]);
    }
    if r == 1 {
        return Json::Array((0..c).map(|j| numeric_json(data[j])).collect());
    }
    if c == 1 {
        return Json::Array((0..r).map(|i| numeric_json(data[i])).collect());
    }
    Json::Array(
        (0..r)
            .map(|i| Json::Array((0..c).map(|j| numeric_json(data[j * r + i])).collect()))
            .collect(),
    )
}

fn bool_to_json(dims: &Dims, data: &[bool]) -> Json {
    let (r, c) = (dims.rows(), dims.cols());
    if r == 1 && c == 1 {
        return Json::Bool(data[0]);
    }
    if r == 1 {
        return Json::Array((0..c).map(|j| Json::Bool(data[j])).collect());
    }
    if c == 1 {
        return Json::Array((0..r).map(|i| Json::Bool(data[i])).collect());
    }
    Json::Array(
        (0..r)
            .map(|i| Json::Array((0..c).map(|j| Json::Bool(data[j * r + i])).collect()))
            .collect(),
    )
}

fn to_json(value: &Value) -> Result<Json, AdytumError> {
    match value {
        Value::Double(a) => Ok(numeric_to_json(a.dims(), a.data())),
        Value::Single(a) => {
            let data: Vec<f64> = a.data().iter().map(|&x| x as f64).collect();
            Ok(numeric_to_json(a.dims(), &data))
        }
        Value::Int(a) => {
            let data: Vec<f64> = a.data().iter().map(|&x| x as f64).collect();
            Ok(numeric_to_json(a.dims(), &data))
        }
        Value::Logical(a) => Ok(bool_to_json(a.dims(), a.data())),
        Value::Char(a) => Ok(Json::String(a.as_string())),
        Value::String(a) => {
            if a.numel() == 1 {
                Ok(Json::String(a.data()[0].clone()))
            } else {
                Ok(Json::Array(
                    a.data().iter().cloned().map(Json::String).collect(),
                ))
            }
        }
        Value::Cell(a) => {
            let mut out = Vec::with_capacity(a.data().len());
            for element in a.data() {
                out.push(to_json(element)?);
            }
            Ok(Json::Array(out))
        }
        Value::Struct(s) => {
            let nfields = s.nfields();
            let nelem = s.numel();
            let one = |e: usize| -> Result<Json, AdytumError> {
                let mut map = Map::new();
                for (f, name) in s.fields().iter().enumerate() {
                    map.insert(name.clone(), to_json(&s.data()[e * nfields + f])?);
                }
                Ok(Json::Object(map))
            };
            if nelem == 1 {
                one(0)
            } else {
                let mut out = Vec::with_capacity(nelem);
                for e in 0..nelem {
                    out.push(one(e)?);
                }
                Ok(Json::Array(out))
            }
        }
        Value::Table(t) => {
            // Table as an array of objects, one per row.
            let mut out = Vec::with_capacity(t.nrows);
            for r in 0..t.nrows {
                let mut map = Map::new();
                for (c, name) in t.names.iter().enumerate() {
                    let col = &t.columns[c];
                    let cell = match col {
                        Value::Cell(ca) => {
                            let dims = ca.dims().clone();
                            if dims.numel() == t.nrows {
                                ca.data()[r].clone()
                            } else {
                                Value::empty_double()
                            }
                        }
                        Value::Double(a) => Value::scalar(a.data()[r]),
                        Value::Logical(a) => Value::Logical(LogicalArray::from_column_major(
                            Dims::scalar(),
                            vec![a.data()[r]],
                        )),
                        other => other.clone(),
                    };
                    map.insert(name.clone(), to_json(&cell)?);
                }
                out.push(Json::Object(map));
            }
            Ok(Json::Array(out))
        }
        Value::Sparse(sp) => {
            let (r, c, re, _) = sp.to_dense();
            Ok(numeric_to_json(&Dims::matrix(r, c), &re))
        }
        Value::Complex(_) => Err(rt_error(
            "Adytum:Unsupported",
            "jsonencode: complex values are not supported",
        )),
        Value::ClassObject(_) | Value::Handle(_) => Err(rt_error(
            "Adytum:Unsupported",
            "jsonencode: class objects and function handles are not supported",
        )),
        Value::Colon => Err(rt_error(
            "Adytum:Unsupported",
            "jsonencode: the colon operator is not a value",
        )),
    }
}

fn json_number_to_value(n: &serde_json::Number) -> Value {
    match n.as_f64() {
        Some(f) => Value::scalar(f),
        None => Value::empty_double(),
    }
}

fn all_numbers(items: &[Json]) -> bool {
    items
        .iter()
        .all(|e| matches!(e, Json::Number(_)) || matches!(e, Json::Null))
}

fn all_booleans(items: &[Json]) -> bool {
    items.iter().all(|e| matches!(e, Json::Bool(_)))
}

fn number_row(items: &[Json]) -> Vec<f64> {
    items
        .iter()
        .map(|e| match e {
            Json::Number(n) => n.as_f64().unwrap_or(f64::NAN),
            _ => f64::NAN,
        })
        .collect()
}

fn from_json(json: &Json) -> Result<Value, AdytumError> {
    match json {
        Json::Null => Ok(Value::empty_double()),
        Json::Bool(b) => Ok(Value::Logical(LogicalArray::from_column_major(
            Dims::scalar(),
            vec![*b],
        ))),
        Json::Number(n) => Ok(json_number_to_value(n)),
        Json::String(s) => Ok(Value::Char(CharArray::row(s))),
        Json::Array(items) => {
            if items.is_empty() {
                return Ok(Value::empty_double());
            }
            // Array of booleans -> logical column vector.
            if all_booleans(items) {
                let data: Vec<bool> = items
                    .iter()
                    .map(|e| matches!(e, Json::Bool(true)))
                    .collect();
                let dims = Dims::matrix(data.len(), 1);
                return Ok(Value::Logical(LogicalArray::from_column_major(dims, data)));
            }
            // Array of numbers -> column vector.
            if all_numbers(items) {
                let data = number_row(items);
                let dims = Dims::matrix(data.len(), 1);
                return Ok(Value::Double(NumericArray::from_column_major(dims, data)));
            }
            // Array of equal-length arrays of numbers -> matrix.
            if items.iter().all(|e| matches!(e, Json::Array(_))) {
                let mut rows: Vec<&Vec<Json>> = Vec::new();
                for e in items {
                    match e {
                        Json::Array(inner) => rows.push(inner),
                        _ => unreachable!(),
                    }
                }
                if rows.iter().all(|r| !r.is_empty() && all_numbers(r))
                    && rows.iter().all(|r| r.len() == rows[0].len())
                {
                    let nrows = rows.len();
                    let ncols = rows[0].len();
                    let mut data = vec![0.0; nrows * ncols];
                    for (i, row) in rows.iter().enumerate() {
                        for (j, v) in row.iter().enumerate() {
                            data[j * nrows + i] = match v {
                                Json::Number(n) => n.as_f64().unwrap_or(f64::NAN),
                                _ => f64::NAN,
                            };
                        }
                    }
                    return Ok(Value::Double(NumericArray::from_column_major(
                        Dims::matrix(nrows, ncols),
                        data,
                    )));
                }
            }
            // Array of JSON objects -> struct array (column).
            if items.iter().all(|e| matches!(e, Json::Object(_))) {
                let mut fields: Vec<String> = Vec::new();
                for e in items {
                    if let Json::Object(map) = e {
                        for k in map.keys() {
                            if !fields.contains(k) {
                                fields.push(k.clone());
                            }
                        }
                    }
                }
                let n = items.len();
                let nf = fields.len();
                let mut data: Vec<Value> = Vec::with_capacity(n * nf);
                for e in items {
                    let map = match e {
                        Json::Object(m) => m,
                        _ => unreachable!(),
                    };
                    for f in &fields {
                        match map.get(f) {
                            Some(v) => data.push(from_json(v)?),
                            None => data.push(Value::empty_double()),
                        }
                    }
                }
                return Ok(Value::Struct(StructArray::from_column_major(
                    Dims::matrix(n, 1),
                    fields,
                    data,
                )));
            }
            // Mixed array -> cell array (column).
            let mut data = Vec::with_capacity(items.len());
            for e in items {
                data.push(from_json(e)?);
            }
            Ok(Value::Cell(CellArray::from_column_major(
                Dims::matrix(data.len(), 1),
                data,
            )))
        }
        Json::Object(map) => {
            let mut fields = Vec::with_capacity(map.len());
            let mut data = Vec::with_capacity(map.len());
            for (k, v) in map {
                fields.push(k.clone());
                data.push(from_json(v)?);
            }
            Ok(Value::Struct(StructArray::from_column_major(
                Dims::scalar(),
                fields,
                data,
            )))
        }
    }
}

/// Builtin `jsonencode(value [, 'PrettyPrint', tf])`.
pub fn jsonencode(args: &[Value]) -> R {
    let value = first(args)?;
    let json = to_json(value)?;
    let mut pretty = false;
    let mut i = 1usize;
    while i + 1 < args.len() {
        let key = match &args[i] {
            Value::Char(a) => a.as_string(),
            Value::String(a) => a.data().first().cloned().unwrap_or_default(),
            _ => String::new(),
        };
        if key.eq_ignore_ascii_case("PrettyPrint") {
            pretty = args[i + 1].as_bool().unwrap_or(false);
        }
        i += 2;
    }
    let text = if pretty {
        serde_json::to_string_pretty(&json)
            .map_err(|e| rt_error("Adytum:InvalidJSON", format!("jsonencode: {e}")))?
    } else {
        json.to_string()
    };
    Ok(Value::Char(CharArray::row(&text)))
}

/// Builtin `jsondecode(text)`.
pub fn jsondecode(args: &[Value]) -> R {
    let text = match first(args)? {
        Value::Char(a) => a.as_string(),
        Value::String(a) => a.data().first().cloned().unwrap_or_default(),
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "jsondecode: expected a character vector",
            ));
        }
    };
    let json: Json = serde_json::from_str(&text)
        .map_err(|e| rt_error("Adytum:InvalidJSON", format!("jsondecode: {e}")))?;
    from_json(&json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_scalar_and_vector() {
        let v = Value::scalar(3.0);
        assert_eq!(jsonencode(&[v]).unwrap(), Value::Char(CharArray::row("3")));
        let a = Value::Double(NumericArray::from_column_major(
            Dims::matrix(1, 3),
            vec![1.0, 2.0, 3.0],
        ));
        assert_eq!(
            jsonencode(&[a]).unwrap(),
            Value::Char(CharArray::row("[1,2,3]"))
        );
    }

    #[test]
    fn decode_number_array_and_object() {
        let n = jsondecode(&[Value::Char(CharArray::row("[1,2,3]"))]).unwrap();
        match n {
            Value::Double(a) => {
                assert_eq!(a.dims(), &Dims::matrix(3, 1));
                assert_eq!(a.data(), &[1.0, 2.0, 3.0]);
            }
            other => panic!("unexpected {other:?}"),
        }
        let o = jsondecode(&[Value::Char(CharArray::row("{\"a\":1,\"b\":\"x\"}"))]).unwrap();
        match o {
            Value::Struct(s) => {
                assert_eq!(s.fields(), &["a".to_string(), "b".to_string()]);
                assert_eq!(s.data()[0], Value::scalar(1.0));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn round_trip_matrix() {
        let a = Value::Double(NumericArray::from_column_major(
            Dims::matrix(2, 2),
            vec![1.0, 2.0, 3.0, 4.0],
        ));
        let s = match jsonencode(std::slice::from_ref(&a)).unwrap() {
            Value::Char(c) => c,
            other => panic!("unexpected {other:?}"),
        };
        assert_eq!(s.as_string(), "[[1,3],[2,4]]");
        let back = jsondecode(&[Value::Char(s)]).unwrap();
        assert_eq!(back, a);
    }

    #[test]
    fn invalid_json_errors() {
        let err = jsondecode(&[Value::Char(CharArray::row("{bad"))]).unwrap_err();
        assert!(err.to_string().contains("InvalidJSON"), "{err}");
    }
}
