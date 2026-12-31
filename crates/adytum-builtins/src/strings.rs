//! MATLAB `string` class support (double-quoted literals, M6): construction,
//! conversions and the common string-array functions.

use adytum_core::{
    AdytumError, CellArray, CharArray, Dims, LogicalArray, StringArray, Value, rt_error,
};

use crate::BuiltinResult;

type R = Result<BuiltinResult, AdytumError>;

fn one(value: Value) -> R {
    Ok(BuiltinResult {
        values: vec![value],
        text: String::new(),
    })
}

fn strings_of(value: &Value) -> Option<Vec<String>> {
    match value {
        Value::String(a) => Some(a.data().to_vec()),
        Value::Cell(c) => {
            let mut out = Vec::with_capacity(c.numel());
            for el in c.data() {
                match el {
                    Value::Char(a) => out.push(a.as_string()),
                    Value::String(a) if a.numel() == 1 => {
                        out.push(a.data().first().cloned().unwrap_or_default())
                    }
                    _ => return None,
                }
            }
            Some(out)
        }
        Value::Char(a) => {
            let rows = a.dims().rows();
            let cols = a.dims().cols();
            let units = a.data();
            let mut out = Vec::with_capacity(rows);
            for r in 0..rows {
                let row: Vec<u16> = (0..cols).map(|c| units[r + c * rows]).collect();
                out.push(String::from_utf16_lossy(&row));
            }
            Some(out)
        }
        _ => None,
    }
}

fn dims_for(value: &Value) -> Dims {
    value.dims()
}

fn string_arg(args: &[Value], idx: usize, name: &str) -> Result<Value, AdytumError> {
    args.get(idx).cloned().ok_or_else(|| {
        rt_error(
            "Adytum:InvalidCall",
            format!("{name}: missing argument {}", idx + 1),
        )
    })
}

/// Builds a StringArray with the dims of `like` from strings.
fn string_array_like(like: &Value, data: Vec<String>) -> Value {
    let dims = dims_for(like);
    if dims.numel() == data.len() {
        Value::String(StringArray::from_column_major(dims, data))
    } else {
        let n = data.len();
        Value::String(StringArray::from_column_major(Dims::matrix(1, n), data))
    }
}

fn elementwise_strings<F: Fn(&str, &str) -> String>(
    a: &[String],
    b: &[String],
    f: F,
) -> Result<Vec<String>, AdytumError> {
    if a.len() == b.len() {
        Ok(a.iter().zip(b).map(|(x, y)| f(x, y)).collect())
    } else if b.len() == 1 {
        Ok(a.iter().map(|x| f(x, &b[0])).collect())
    } else if a.len() == 1 {
        Ok(b.iter().map(|y| f(&a[0], y)).collect())
    } else {
        Err(rt_error(
            "Adytum:DimensionsMismatch",
            "string operands could not be broadcast",
        ))
    }
}

fn predicate_bool(name: &str, args: &[Value]) -> Result<BuiltinResult, AdytumError> {
    let first = args.first().ok_or_else(|| {
        rt_error(
            "Adytum:InvalidCall",
            format!("{name}: missing string argument"),
        )
    })?;
    let second = args
        .get(1)
        .cloned()
        .ok_or_else(|| rt_error("Adytum:InvalidCall", format!("{name}: missing pattern")))?;
    let lhs = strings_of(first).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidArgument",
            format!("{name}: expected string or char"),
        )
    })?;
    let rhs = strings_of(&second).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidArgument",
            format!("{name}: expected string or char"),
        )
    })?;
    let flags: Vec<bool> = elementwise_strings(&lhs, &rhs, |a, b| {
        let hit = match name {
            "contains" => a.contains(b),
            "startsWith" => a.starts_with(b),
            _ => a.ends_with(b),
        };
        if hit { "1".into() } else { "0".into() }
    })?
    .into_iter()
    .map(|s| s == "1")
    .collect();
    let dims = if flags.len() == first.numel() {
        first.dims()
    } else {
        Dims::matrix(1, flags.len())
    };
    Ok(BuiltinResult {
        values: vec![Value::Logical(LogicalArray::from_column_major(dims, flags))],
        text: String::new(),
    })
}

/// Dispatches the string-class builtins. Returns `None` for other names.
pub fn dispatch(name: &str, args: &[Value]) -> Option<R> {
    match name {
        "string" => Some(string_ctor(args)),
        "char" => Some(char_ctor(args)),
        "isstring" => Some(one(Value::logical_scalar(matches!(
            args.first(),
            Some(Value::String(_))
        )))),
        "strlength" => Some(strlength(args)),
        "contains" | "startsWith" | "endsWith" => Some(predicate_bool(name, args)),
        "replace" => Some(replace_fn(args)),
        "split" => Some(split_fn(args)),
        "join" => Some(join_fn(args)),
        "extractBetween" => Some(extract_between(args)),
        "cellstr" => Some(cellstr_fn(args)),
        "pad" => Some(pad_fn(args)),
        "erase" => Some(erase_fn(args)),
        "replaceBetween" => Some(replace_between(args)),
        "regexp" | "regexpi" => Some(regexp_fn(name, args)),
        "regexprep" => Some(regexprep_fn(args)),
        _ => None,
    }
}

fn format_complex_text(z: adytum_core::Complex) -> String {
    let fmt = |x: f64| {
        if x.fract() == 0.0 && x.abs() < 1e15 {
            format!("{}", x as i64)
        } else {
            format!("{x}")
        }
    };
    if z.im == 0.0 {
        return fmt(z.re);
    }
    let im_abs = fmt(z.im.abs());
    if z.re == 0.0 {
        if z.im < 0.0 {
            format!("-{im_abs}i")
        } else {
            format!("{im_abs}i")
        }
    } else {
        let sign = if z.im < 0.0 { "-" } else { "+" };
        format!("{}{}{}i", fmt(z.re), sign, im_abs)
    }
}


fn format_duration_seconds(secs: f64) -> String {
    if secs.is_nan() {
        return "NaN".to_string();
    }
    if secs.is_infinite() {
        return if secs > 0.0 { "Inf".to_string() } else { "-Inf".to_string() };
    }
    let sign = if secs < 0.0 { "-" } else { "" };
    let abs = secs.abs();
    let total = abs.floor();
    let frac = abs - total;
    let hours = (total / 3600.0).floor() as i64;
    let minutes = ((total - hours as f64 * 3600.0) / 60.0).floor() as i64;
    let seconds = total - hours as f64 * 3600.0 - minutes as f64 * 60.0;
    if frac.abs() > 1e-12 {
        format!(
            "{sign}{:02}:{:02}:{:02}.{}",
            hours,
            minutes,
            seconds as i64,
            format!("{frac:.6}").trim_start_matches("0.").trim_end_matches('0')
        )
    } else {
        format!("{sign}{:02}:{:02}:{:02}", hours, minutes, seconds as i64)
    }
}

fn duration_string_elements(st: &adytum_core::StructArray) -> Vec<String> {
    let nf = st.nfields();
    let slot = st.slot_of("Seconds");
    (0..st.numel())
        .map(|i| {
            let secs = slot
                .and_then(|s| st.data().get(i * nf + s))
                .and_then(Value::as_f64)
                .unwrap_or(f64::NAN);
            format_duration_seconds(secs)
        })
        .collect()
}

fn string_ctor(args: &[Value]) -> R {
    let v = string_arg(args, 0, "string")?;
    match &v {
        Value::String(_) => one(v),
        Value::Char(a) => {
            let rows = a.dims().rows();
            if rows <= 1 {
                one(Value::String(StringArray::scalar(a.as_string())))
            } else {
                let data: Vec<String> = strings_of(&v).unwrap();
                one(Value::String(StringArray::from_column_major(
                    Dims::matrix(data.len(), 1),
                    data,
                )))
            }
        }
        Value::Double(a) => {
            let data: Vec<String> = a
                .data()
                .iter()
                .map(|&x| {
                    if x.fract() == 0.0 && x.abs() < 1e15 {
                        format!("{}", x as i64)
                    } else {
                        format!("{x}")
                    }
                })
                .collect();
            one(string_array_like(&v, data))
        }
        Value::Int(a) => {
            let data: Vec<String> = a.data().iter().map(|x| x.to_string()).collect();
            one(string_array_like(&v, data))
        }
        Value::Logical(a) => {
            let data: Vec<String> = a
                .data()
                .iter()
                .map(|&b| {
                    if b {
                        "true".to_string()
                    } else {
                        "false".to_string()
                    }
                })
                .collect();
            one(string_array_like(&v, data))
        }
        Value::Complex(a) => {
            let data: Vec<String> = a.data().iter().map(|z| format_complex_text(*z)).collect();
            one(string_array_like(&v, data))
        }
        Value::Struct(a) if adytum_core::is_datetime_struct(a) => {
            let data = crate::display::format_datetime_elements(a);
            one(Value::String(StringArray::from_column_major(
                a.dims().clone(),
                data,
            )))
        }
        Value::Struct(a) if adytum_core::is_duration_struct(a) => {
            let data = duration_string_elements(a);
            one(Value::String(StringArray::from_column_major(
                a.dims().clone(),
                data,
            )))
        }
        Value::Cell(c) => {
            let mut data: Vec<String> = Vec::with_capacity(c.data().len());
            for el in c.data() {
                let s = match el {
                    Value::Char(a) => a.as_string(),
                    Value::String(a) => a.data().first().cloned().unwrap_or_default(),
                    Value::Double(a) => {
                        let x = a.data().first().copied().unwrap_or(0.0);
                        if x.fract() == 0.0 && x.abs() < 1e15 {
                            format!("{}", x as i64)
                        } else {
                            format!("{x}")
                        }
                    }
                    _ => {
                        return Err(rt_error(
                            "Adytum:InvalidArgument",
                            "string: cannot convert cell element to string",
                        ));
                    }
                };
                data.push(s);
            }
            one(Value::String(StringArray::from_column_major(
                c.dims().clone(),
                data,
            )))
        }
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            format!("string: cannot convert {} to string", v.class_name()),
        )),
    }
}

fn char_rows_value(value: &Value) -> Result<Vec<String>, AdytumError> {
    match value {
        Value::Char(a) => {
            let rows = a.dims().rows().max(1);
            let cols = a.dims().cols();
            let units = a.data();
            let mut out = Vec::with_capacity(rows);
            for r in 0..rows {
                let row: Vec<u16> = (0..cols).map(|c| units[r + c * rows]).collect();
                out.push(String::from_utf16_lossy(&row));
            }
            Ok(out)
        }
        Value::String(a) => Ok(a.data().to_vec()),
        Value::Cell(c) => {
            let mut out = Vec::with_capacity(c.numel());
            for el in c.data() {
                out.push(match el {
                    Value::Char(a) => a.as_string(),
                    Value::String(a) => a.data().first().cloned().unwrap_or_default(),
                    Value::Double(a) => {
                        let x = a.data().first().copied().unwrap_or(0.0);
                        if x.fract() == 0.0 && x.abs() < 1e15 {
                            format!("{}", x as i64)
                        } else {
                            format!("{x}")
                        }
                    }
                    _ => {
                        return Err(rt_error(
                            "Adytum:InvalidArgument",
                            "char: cannot convert cell element to char",
                        ));
                    }
                });
            }
            Ok(out)
        }
        Value::Double(a) => Ok(vec![a
            .data()
            .iter()
            .filter_map(|&x| {
                if x.is_finite() && x >= 0.0 {
                    char::from_u32((x as u32).min(0xFFFF))
                } else {
                    Some('\0')
                }
            })
            .collect()]),
        other => Err(rt_error(
            "Adytum:InvalidArgument",
            format!("char: cannot convert {} to char", other.class_name()),
        )),
    }
}

fn char_matrix_from_rows(rows: &[String]) -> Value {
    let width = rows
        .iter()
        .map(|r| r.encode_utf16().count())
        .max()
        .unwrap_or(0);
    let nrows = rows.len();
    let mut units = vec![32u16; nrows * width];
    for (r, text) in rows.iter().enumerate() {
        for (j, u) in text.encode_utf16().enumerate() {
            units[r + j * nrows] = u;
        }
    }
    Value::Char(CharArray::from_column_major(
        Dims::matrix(nrows, width),
        units,
    ))
}

fn char_ctor(args: &[Value]) -> R {
    if args.len() > 1 {
        let mut rows = Vec::new();
        for arg in args {
            rows.extend(char_rows_value(arg)?);
        }
        return one(char_matrix_from_rows(&rows));
    }
    let v = string_arg(args, 0, "char")?;
    if let Value::Struct(st) = &v {
        if adytum_core::is_categorical_struct(st) {
            if let Some(slot) = st.slot_of("Values") {
                if let Some(Value::Cell(cell)) = st.data().get(slot) {
                    let rows: Vec<String> = cell
                        .data()
                        .iter()
                        .map(|e| match e {
                            Value::Char(a) => a.as_string(),
                            Value::String(a) => a.data().first().cloned().unwrap_or_default(),
                            _ => String::new(),
                        })
                        .collect();
                    if rows.len() == 1 {
                        return one(Value::Char(CharArray::row(&rows[0])));
                    }
                    let maxlen = rows
                        .iter()
                        .map(|r| r.encode_utf16().count())
                        .max()
                        .unwrap_or(0);
                    let nrows = rows.len();
                    let mut units = vec![32u16; nrows * maxlen];
                    for (r, text) in rows.iter().enumerate() {
                        for (j, u) in text.encode_utf16().enumerate() {
                            units[r + j * nrows] = u;
                        }
                    }
                    return one(Value::Char(CharArray::from_column_major(
                        Dims::matrix(nrows, maxlen),
                        units,
                    )));
                }
            }
        }
    }
    match &v {
        Value::Char(_) => one(v),
        Value::Struct(a) if adytum_core::is_datetime_struct(a) => {
            let elems = crate::display::format_datetime_elements(a);
            if elems.len() <= 1 {
                one(Value::Char(CharArray::row(
                    elems.first().map(String::as_str).unwrap_or(""),
                )))
            } else {
                let max_len = elems
                    .iter()
                    .map(|s| s.encode_utf16().count())
                    .max()
                    .unwrap_or(0);
                let nrows = elems.len();
                let mut units = vec![32u16; nrows * max_len];
                for (r, text) in elems.iter().enumerate() {
                    for (j, u) in text.encode_utf16().enumerate() {
                        units[r + j * nrows] = u;
                    }
                }
                one(Value::Char(CharArray::from_column_major(
                    Dims::matrix(nrows, max_len),
                    units,
                )))
            }
        }
        Value::String(a) => {
            if a.numel() == 1 {
                return one(Value::Char(CharArray::row(&a.data()[0])));
            }
            // String vector -> char matrix with one row per element.
            let rows = a.data();
            let max_len = rows
                .iter()
                .map(|s| s.encode_utf16().count())
                .max()
                .unwrap_or(0);
            let nrows = rows.len();
            if nrows == 0 {
                return one(Value::Char(CharArray::row("")));
            }
            let mut units = vec![32u16; nrows * max_len];
            for (r, text) in rows.iter().enumerate() {
                let row: Vec<u16> = text.encode_utf16().collect();
                for (j, ch) in row.iter().enumerate() {
                    units[r + j * nrows] = *ch;
                }
            }
            one(Value::Char(CharArray::from_column_major(
                Dims::matrix(nrows, max_len),
                units,
            )))
        }
        Value::Cell(c) => {
            let mut rows: Vec<String> = Vec::with_capacity(c.data().len());
            for el in c.data() {
                let s = match el {
                    Value::Char(a) => a.as_string(),
                    Value::String(a) => a.data().first().cloned().unwrap_or_default(),
                    Value::Double(a) => {
                        let x = a.data().first().copied().unwrap_or(0.0);
                        if x.fract() == 0.0 && x.abs() < 1e15 {
                            format!("{}", x as i64)
                        } else {
                            format!("{x}")
                        }
                    }
                    _ => {
                        return Err(rt_error(
                            "Adytum:InvalidArgument",
                            "char: cannot convert cell element to char",
                        ));
                    }
                };
                rows.push(s);
            }
            let nrows = rows.len();
            let max_len = rows
                .iter()
                .map(|s| s.encode_utf16().count())
                .max()
                .unwrap_or(0);
            let mut units = vec![32u16; nrows * max_len];
            for (r, text) in rows.iter().enumerate() {
                let row: Vec<u16> = text.encode_utf16().collect();
                for (j, ch) in row.iter().enumerate() {
                    units[r + j * nrows] = *ch;
                }
            }
            one(Value::Char(CharArray::from_column_major(
                Dims::matrix(nrows, max_len),
                units,
            )))
        }
        Value::Double(a) => {
            let units: Vec<u16> = a
                .data()
                .iter()
                .map(|&x| {
                    if x.is_finite() && x >= 0.0 {
                        (x as u32).min(0xFFFF) as u16
                    } else {
                        0
                    }
                })
                .collect();
            let dims = a.dims().clone();
            one(Value::Char(CharArray::from_column_major(dims, units)))
        }
        other => Err(rt_error(
            "Adytum:InvalidArgument",
            format!("char: cannot convert {} to char", other.class_name()),
        )),
    }
}

fn strlength(args: &[Value]) -> R {
    let v = string_arg(args, 0, "strlength")?;
    let items: Vec<String> = match &v {
        Value::Char(a) => vec![a.as_string()],
        Value::String(a) => a.data().to_vec(),
        Value::Cell(c) => c.data().iter().filter_map(strings_of).flatten().collect(),
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "strlength: expected string, char or cell",
            ));
        }
    };
    let lens: Vec<f64> = items
        .iter()
        .map(|s| s.encode_utf16().count() as f64)
        .collect();
    let value = match &v {
        Value::Char(_) => Value::scalar(lens.first().copied().unwrap_or(0.0)),
        Value::String(a) if a.numel() == lens.len() => Value::Double(
            adytum_core::NumericArray::from_column_major(a.dims().clone(), lens),
        ),
        _ => {
            let n = lens.len();
            Value::Double(adytum_core::NumericArray::from_column_major(
                Dims::matrix(n, 1),
                lens,
            ))
        }
    };
    one(value)
}

fn replace_fn(args: &[Value]) -> R {
    let v = string_arg(args, 0, "replace")?;
    let old = strings_of(&string_arg(args, 1, "replace")?)
        .ok_or_else(|| rt_error("Adytum:InvalidArgument", "replace: expected old string"))?;
    let new = strings_of(&string_arg(args, 2, "replace")?)
        .ok_or_else(|| rt_error("Adytum:InvalidArgument", "replace: expected new string"))?;
    let (from, to) = (
        old.first().cloned().unwrap_or_default(),
        new.first().cloned().unwrap_or_default(),
    );
    let items = strings_of(&v)
        .ok_or_else(|| rt_error("Adytum:InvalidArgument", "replace: expected string or char"))?;
    let out: Vec<String> = items.iter().map(|s| s.replace(&from, &to)).collect();
    let value = match &v {
        Value::Char(_) => match out.first() {
            Some(text) => Value::Char(CharArray::row(text)),
            None => Value::Char(CharArray::row("")),
        },
        Value::Cell(c) => {
            let parts: Vec<Value> = out
                .iter()
                .map(|t| Value::Char(CharArray::row(t)))
                .collect();
            Value::Cell(CellArray::from_column_major(c.dims().clone(), parts))
        }
        _ => string_array_like(&v, out),
    };
    one(value)
}

fn split_fn(args: &[Value]) -> R {
    let v = string_arg(args, 0, "split")?;
    let delim = match args.get(1) {
        Some(d) => strings_of(d)
            .and_then(|d| d.first().cloned())
            .ok_or_else(|| rt_error("Adytum:InvalidArgument", "split: expected delimiter"))?,
        None => " ".to_string(),
    };
    let text = strings_of(&v)
        .and_then(|s| s.first().cloned())
        .ok_or_else(|| rt_error("Adytum:InvalidArgument", "split: expected string or char"))?;
    let pieces: Vec<String> = if delim.is_empty() {
        text.chars().map(|c| c.to_string()).collect()
    } else {
        text.split(&delim).map(str::to_string).collect()
    };
    if matches!(v, Value::String(_)) {
        let n = pieces.len();
        one(Value::String(StringArray::from_column_major(
            Dims::matrix(n, 1),
            pieces,
        )))
    } else {
        let parts: Vec<Value> = pieces
            .into_iter()
            .map(|p| Value::Char(CharArray::row(&p)))
            .collect();
        let n = parts.len();
        one(Value::Cell(CellArray::from_column_major(
            Dims::matrix(1, n),
            parts,
        )))
    }
}

fn join_fn(args: &[Value]) -> R {
    let v = string_arg(args, 0, "join")?;
    let delim = match args.get(1) {
        Some(d) => strings_of(d)
            .and_then(|d| d.first().cloned())
            .unwrap_or_else(|| " ".to_string()),
        None => " ".to_string(),
    };
    let items: Vec<String> = match &v {
        Value::Cell(c) => c
            .data()
            .iter()
            .map(|e| {
                strings_of(e)
                    .and_then(|s| s.first().cloned())
                    .unwrap_or_else(|| stringify_any(e))
            })
            .collect(),
        Value::String(a) => a.data().to_vec(),
        Value::Char(a) => vec![a.as_string()],
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "join: expected a cell array or string array",
            ));
        }
    };
    let text = items.join(&delim);
    let value = if matches!(v, Value::String(_)) {
        Value::String(StringArray::scalar(text))
    } else {
        Value::Char(CharArray::row(&text))
    };
    one(value)
}

fn stringify_any(v: &Value) -> String {
    match v {
        Value::String(a) => a.data().first().cloned().unwrap_or_default(),
        Value::Char(a) => a.as_string(),
        other => adytum_builtins_display(other),
    }
}

fn adytum_builtins_display(v: &Value) -> String {
    crate::display::format_value(v, crate::display::Format::Short)
}

fn extract_between(args: &[Value]) -> R {
    let v = string_arg(args, 0, "extractBetween")?;
    let start_pat = strings_of(&string_arg(args, 1, "extractBetween")?)
        .and_then(|s| s.first().cloned())
        .unwrap_or_default();
    let end_pat = strings_of(&string_arg(args, 2, "extractBetween")?)
        .and_then(|s| s.first().cloned())
        .unwrap_or_default();
    let items = strings_of(&v).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidArgument",
            "extractBetween: expected string or char",
        )
    })?;
    let mut out: Vec<String> = Vec::new();
    for text in &items {
        let mut found = Vec::new();
        let mut pos = 0usize;
        while pos <= text.len() {
            let Some(i) = text[pos..].find(&start_pat) else {
                break;
            };
            let s = pos + i + start_pat.len();
            if let Some(j) = text[s..].find(&end_pat) {
                let e = s + j;
                found.push(text[s..e].to_string());
                pos = e + end_pat.len().max(1);
            } else {
                found.push(text[s..].to_string());
                break;
            }
        }
        if found.is_empty() {
            found.push(String::new());
        }
        out.extend(found);
    }
    let value = match &v {
        Value::Char(_) => {
            let parts: Vec<Value> = out
                .iter()
                .map(|s| Value::Char(CharArray::row(s)))
                .collect();
            let n = parts.len();
            Value::Cell(CellArray::from_column_major(Dims::matrix(1, n), parts))
        }
        Value::String(a) if a.numel() == 1 && out.len() == 1 => {
            Value::String(StringArray::scalar(out[0].clone()))
        }
        _ => {
            let n = out.len();
            Value::String(StringArray::from_column_major(Dims::matrix(1, n), out))
        }
    };
    one(value)
}

/// Parses values from `text` using a MATLAB-style format (`%d`, `%f`, `%s`,
/// `%c`, widths, literal separators). Returns one `Value` per conversion.
pub fn scanf_bytes(text: &str, fmt: &str, max_items: Option<usize>) -> Vec<Value> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    let fbytes = fmt.as_bytes();
    loop {
        let start_pos = pos;
        let start_len = out.len();
        let mut i = 0usize;
        'fmt: while i < fbytes.len() {
            let b = fbytes[i];
            if b != b'%' {
                // Literal: skip whitespace in both, or require exact match.
                if b.is_ascii_whitespace() {
                    while pos < text.len() && text.as_bytes()[pos].is_ascii_whitespace() {
                        pos += 1;
                    }
                } else if text.as_bytes().get(pos) == Some(&b) {
                    pos += 1;
                }
                i += 1;
                continue;
            }
            i += 1;
            if i < fbytes.len() && fbytes[i] == b'%' {
                out.push(Value::empty_double());
                i += 1;
                continue;
            }
            // width
            let mut width = 0usize;
            while i < fbytes.len() && fbytes[i].is_ascii_digit() {
                width = width * 10 + (fbytes[i] - b'0') as usize;
                i += 1;
            }
            if i >= fbytes.len() {
                break;
            }
            let conv = fbytes[i];
            i += 1;
            while pos < text.len() && text.as_bytes()[pos].is_ascii_whitespace() {
                pos += 1;
            }
            if pos >= text.len() {
                break;
            }
            let rest = &text[pos..];
            match conv {
                b'd' | b'i' | b'u' => {
                    let mut end = rest.len();
                    if width > 0 {
                        end = end.min(width);
                    }
                    end = rest[..end]
                        .find(|c: char| !c.is_ascii_digit() && c != '-' && c != '+')
                        .unwrap_or(end);
                    if let Ok(v) = rest[..end].parse::<f64>() {
                        out.push(Value::scalar(v));
                        pos += end;
                    } else {
                        break 'fmt;
                    }
                }
                b'f' | b'e' | b'g' | b'E' | b'G' => {
                    let mut end = rest.len();
                    if width > 0 {
                        end = end.min(width);
                    }
                    end = rest[..end]
                        .find(|c: char| {
                            !c.is_ascii_digit() && !matches!(c, '.' | 'e' | 'E' | '+' | '-')
                        })
                        .unwrap_or(end);
                    if let Ok(v) = rest[..end].parse::<f64>() {
                        out.push(Value::scalar(v));
                        pos += end;
                    } else {
                        break 'fmt;
                    }
                }
                b's' => {
                    let mut end = rest.len();
                    if width > 0 {
                        end = end.min(width);
                    }
                    end = rest[..end].find(char::is_whitespace).unwrap_or(end);
                    if end == 0 {
                        break 'fmt;
                    }
                    out.push(Value::Char(CharArray::row(&rest[..end])));
                    pos += end;
                }
                b'c' => {
                    let n = if width > 0 {
                        width.min(rest.chars().count())
                    } else {
                        1
                    };
                    let s: String = rest.chars().take(n).collect();
                    if s.is_empty() {
                        break 'fmt;
                    }
                    out.push(Value::Char(CharArray::row(&s)));
                    pos += s.len();
                }
                _ => {}
            }
            if let Some(n) = max_items {
                if out.len() >= n {
                    break;
                }
            }
        }
        if let Some(n) = max_items {
            if out.len() >= n {
                break;
            }
        }
        // Stop when no progress (end of input or format could not match).
        if pos == start_pos && out.len() == start_len {
            break;
        }
        while pos < text.len() && text.as_bytes()[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= text.len() {
            break;
        }
    }
    out
}

fn cellstr_fn(args: &[Value]) -> R {
    let v = string_arg(args, 0, "cellstr")?;
    match &v {
        Value::Cell(_) => one(v),
        Value::Char(a) => {
            let rows = a.dims().rows();
            let cols = a.dims().cols();
            let units = a.data();
            let mut data = Vec::with_capacity(rows);
            for r in 0..rows {
                let row: Vec<u16> = (0..cols).map(|c| units[r + c * rows]).collect();
                let text = String::from_utf16_lossy(&row);
                data.push(Value::Char(CharArray::row(text.trim_end())));
            }
            let n = data.len();
            one(Value::Cell(CellArray::from_column_major(
                Dims::matrix(n, 1),
                data,
            )))
        }
        Value::String(a) => {
            let data: Vec<Value> = a
                .data()
                .iter()
                .map(|s| Value::Char(CharArray::row(s)))
                .collect();
            let n = data.len();
            one(Value::Cell(CellArray::from_column_major(
                Dims::matrix(n, 1),
                data,
            )))
        }
        other => Err(rt_error(
            "Adytum:InvalidArgument",
            format!(
                "cellstr: expected char or string, got {}",
                other.class_name()
            ),
        )),
    }
}

fn pad_fn(args: &[Value]) -> R {
    let v = string_arg(args, 0, "pad")?;
    let width = args.get(1).and_then(Value::as_f64).unwrap_or(0.0) as usize;
    let opt_text = |idx: usize| -> String {
        args.get(idx)
            .and_then(strings_of)
            .and_then(|v| v.first().cloned())
            .unwrap_or_default()
    };
    let side = opt_text(2).to_lowercase();
    let padchars = opt_text(3);
    let padchar: char = padchars.chars().next().unwrap_or(' ');
    let items = strings_of(&v)
        .ok_or_else(|| rt_error("Adytum:InvalidArgument", "pad: expected string or char"))?;
    let out: Vec<String> = items
        .iter()
        .map(|s| {
            let len = s.chars().count();
            if len >= width {
                return s.clone();
            }
            let total = width - len;
            let mk = |n: usize| -> String { std::iter::repeat_n(padchar, n).collect() };
            match side.as_str() {
                "left" => format!("{}{}", mk(total), s),
                "both" => {
                    let left = total - total / 2;
                    let right = total / 2;
                    format!("{}{}{}", mk(left), s, mk(right))
                }
                _ => format!("{}{}", s, mk(total)),
            }
        })
        .collect();
    let value = match &v {
        Value::Char(_) => Value::Char(CharArray::row(
            out.first().cloned().unwrap_or_default().as_str(),
        )),
        Value::Cell(c) => {
            let parts: Vec<Value> = out
                .iter()
                .map(|t| Value::Char(CharArray::row(t)))
                .collect();
            Value::Cell(CellArray::from_column_major(c.dims().clone(), parts))
        }
        _ => string_array_like(&v, out),
    };
    one(value)
}

fn erase_fn(args: &[Value]) -> R {
    let v = string_arg(args, 0, "erase")?;
    let pat = strings_of(&string_arg(args, 1, "erase")?)
        .and_then(|s| s.first().cloned())
        .unwrap_or_default();
    let items = strings_of(&v)
        .ok_or_else(|| rt_error("Adytum:InvalidArgument", "erase: expected string or char"))?;
    let out: Vec<String> = items.iter().map(|s| s.replace(&pat, "")).collect();
    let value = match &v {
        Value::Char(_) => Value::Char(CharArray::row(
            out.first().cloned().unwrap_or_default().as_str(),
        )),
        Value::Cell(c) => {
            let parts: Vec<Value> = out
                .iter()
                .map(|t| Value::Char(CharArray::row(t)))
                .collect();
            Value::Cell(CellArray::from_column_major(c.dims().clone(), parts))
        }
        _ => string_array_like(&v, out),
    };
    one(value)
}

fn replace_between(args: &[Value]) -> R {
    let v = string_arg(args, 0, "replaceBetween")?;
    let start_pat = strings_of(&string_arg(args, 1, "replaceBetween")?)
        .and_then(|s| s.first().cloned())
        .unwrap_or_default();
    let end_pat = strings_of(&string_arg(args, 2, "replaceBetween")?)
        .and_then(|s| s.first().cloned())
        .unwrap_or_default();
    let new_text = strings_of(&string_arg(args, 3, "replaceBetween")?)
        .and_then(|s| s.first().cloned())
        .unwrap_or_default();
    let items = strings_of(&v).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidArgument",
            "replaceBetween: expected string or char",
        )
    })?;
    let out: Vec<String> = items
        .iter()
        .map(|text| {
            let Some(i) = text.find(&start_pat) else {
                return text.clone();
            };
            let after = i + start_pat.len();
            let rest = &text[after..];
            let Some(j) = rest.find(&end_pat) else {
                return text.clone();
            };
            format!("{}{}{}", &text[..after], new_text, &rest[j..])
        })
        .collect();
    let value = match &v {
        Value::Char(_) => Value::Char(CharArray::row(
            out.first().cloned().unwrap_or_default().as_str(),
        )),
        _ => string_array_like(&v, out),
    };
    one(value)
}

/// MATLAB-style regular expression helpers (`regexp`, `regexpi`, `regexprep`)
/// built on the Rust `regex` crate.
struct RegexOpts {
    once: bool,
    mode: String,
    case_insensitive: bool,
    lineanchors: bool,
    dotall: bool,
}

fn parse_regexp_opts(args: &[Value], start: usize, name: &str) -> RegexOpts {
    let mut opts = RegexOpts {
        once: false,
        mode: String::from("start"),
        case_insensitive: name == "regexpi",
        lineanchors: false,
        dotall: false,
    };
    for arg in args.iter().skip(start) {
        let text = match arg {
            Value::Char(a) => a.as_string(),
            Value::String(a) => a.data().first().cloned().unwrap_or_default(),
            _ => continue,
        };
        match text.as_str() {
            "once" => opts.once = true,
            "match" | "split" | "tokens" | "start" | "end" | "names" => opts.mode = text,
            "ignorecase" => opts.case_insensitive = true,
            "matchcase" => opts.case_insensitive = false,
            "lineanchors" => opts.lineanchors = true,
            "dotall" => opts.dotall = true,
            "dotexceptnewline" => opts.dotall = false,
            _ => {}
        }
    }
    opts
}

fn build_regex(pattern: &str, opts: &RegexOpts, name: &str) -> Result<regex::Regex, AdytumError> {
    regex::RegexBuilder::new(pattern)
        .case_insensitive(opts.case_insensitive)
        .multi_line(opts.lineanchors)
        .dot_matches_new_line(opts.dotall)
        .build()
        .map_err(|e| rt_error("Adytum:InvalidArgument", format!("{name}: {e}")))
}

fn char_position(text: &str, byte: usize) -> usize {
    text[..byte].chars().count()
}

fn regexp_fn(name: &str, args: &[Value]) -> R {
    let text = char_value(&string_arg(args, 0, name)?);
    let pattern = char_value(&string_arg(args, 1, name)?);
    let opts = parse_regexp_opts(args, 2, name);
    let once = opts.once;
    let re = build_regex(&pattern, &opts, name)?;
    let matches: Vec<(usize, usize, String)> = re
        .find_iter(&text)
        .map(|m| (m.start(), m.end(), m.as_str().to_string()))
        .collect();
    match opts.mode.as_str() {
        "match" => {
            let data: Vec<Value> = matches
                .iter()
                .map(|(_, _, m)| Value::Char(CharArray::row(m)))
                .collect();
            if once {
                one(data
                    .into_iter()
                    .next()
                    .unwrap_or_else(|| Value::Char(CharArray::row(""))))
            } else {
                let n = data.len();
                one(Value::Cell(CellArray::from_column_major(
                    Dims::matrix(1, n),
                    data,
                )))
            }
        }
        "split" => {
            let mut parts: Vec<Value> = Vec::new();
            let mut last = 0usize;
            for (s, e, _) in &matches {
                parts.push(Value::Char(CharArray::row(&text[last..*s])));
                last = *e;
            }
            parts.push(Value::Char(CharArray::row(&text[last..])));
            let n = parts.len();
            one(Value::Cell(CellArray::from_column_major(
                Dims::matrix(1, n),
                parts,
            )))
        }
        "tokens" => {
            // Each match's capture groups as a nested cell.
            let mut groups: Vec<Value> = Vec::new();
            for caps in re.captures_iter(&text) {
                let mut inner = Vec::new();
                for i in 1..caps.len() {
                    inner.push(Value::Char(CharArray::row(
                        caps.get(i).map(|m| m.as_str()).unwrap_or(""),
                    )));
                }
                let n = inner.len();
                groups.push(Value::Cell(CellArray::from_column_major(
                    Dims::matrix(1, n),
                    inner,
                )));
            }
            if once {
                one(groups
                    .into_iter()
                    .next()
                    .unwrap_or_else(Value::empty_double))
            } else {
                let n = groups.len();
                one(Value::Cell(CellArray::from_column_major(
                    Dims::matrix(1, n),
                    groups,
                )))
            }
        }
        "names" => {
            let names: Vec<String> = re
                .capture_names()
                .skip(1)
                .flatten()
                .map(|s| s.to_string())
                .collect();
            let mut rows: Vec<Vec<Value>> = Vec::new();
            for caps in re.captures_iter(&text) {
                if once && !rows.is_empty() {
                    break;
                }
                let mut row = Vec::with_capacity(names.len());
                for n in &names {
                    let s = caps.name(n).map(|m| m.as_str()).unwrap_or("");
                    row.push(Value::Char(CharArray::row(s)));
                }
                rows.push(row);
            }
            if rows.is_empty() {
                rows.push(vec![Value::Char(CharArray::row("")); names.len()]);
            }
            let n = rows.len();
            let nf = names.len();
            let mut data: Vec<Value> = Vec::with_capacity(n * nf);
            for row in rows {
                data.extend(row);
            }
            one(Value::Struct(adytum_core::StructArray::from_column_major(
                Dims::matrix(1, n),
                names,
                data,
            )))
        }
        "end" => {
            let idx: Vec<f64> = matches
                .iter()
                .map(|(_, e, _)| char_position(&text, *e) as f64)
                .collect();
            if once {
                one(Value::scalar(idx.first().copied().unwrap_or(0.0)))
            } else {
                one(Value::Double(adytum_core::NumericArray::from_column_major(
                    Dims::matrix(1, idx.len()),
                    idx,
                )))
            }
        }
        _ => {
            let idx: Vec<f64> = matches
                .iter()
                .map(|(s, _, _)| (char_position(&text, *s) + 1) as f64)
                .collect();
            if once {
                one(Value::scalar(idx.first().copied().unwrap_or(0.0)))
            } else {
                one(Value::Double(adytum_core::NumericArray::from_column_major(
                    Dims::matrix(1, idx.len()),
                    idx,
                )))
            }
        }
    }
}

fn char_value(value: &Value) -> String {
    strings_of(value)
        .and_then(|s| s.first().cloned())
        .unwrap_or_default()
}

fn regexprep_fn(args: &[Value]) -> R {
    let v = string_arg(args, 0, "regexprep")?;
    let pattern = char_value(&string_arg(args, 1, "regexprep")?);
    let replacement = char_value(&string_arg(args, 2, "regexprep")?);
    let opts = parse_regexp_opts(args, 3, "regexprep");
    let re = build_regex(&pattern, &opts, "regexprep")?;
    let items = strings_of(&v).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidArgument",
            "regexprep: expected char or string",
        )
    })?;
    let out: Vec<String> = items
        .iter()
        .map(|text| {
            if opts.once {
                re.replace(text, replacement.as_str()).into_owned()
            } else {
                re.replace_all(text, replacement.as_str()).into_owned()
            }
        })
        .collect();
    let value = match &v {
        Value::Char(_) => Value::Char(CharArray::row(
            out.first().cloned().unwrap_or_default().as_str(),
        )),
        Value::Cell(c) => {
            let parts: Vec<Value> = out
                .iter()
                .map(|t| Value::Char(CharArray::row(t)))
                .collect();
            Value::Cell(CellArray::from_column_major(c.dims().clone(), parts))
        }
        _ => string_array_like(&v, out),
    };
    one(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::call;

    fn ev(name: &str, args: &[Value]) -> Value {
        call(name, args, 1)
            .unwrap()
            .values
            .into_iter()
            .next()
            .unwrap()
    }

    fn s(x: &str) -> Value {
        Value::String(StringArray::scalar(x))
    }

    #[test]
    fn string_functions() {
        assert_eq!(ev("string", &[Value::Char(CharArray::row("hi"))]), s("hi"));
        match ev("char", &[s("hi")]) {
            Value::Char(a) => assert_eq!(a.as_string(), "hi"),
            other => panic!("unexpected {other:?}"),
        }
        match ev(
            "strlength",
            &[Value::String(StringArray::from_column_major(
                Dims::matrix(1, 2),
                vec!["ab".into(), "cdef".into()],
            ))],
        ) {
            Value::Double(a) => assert_eq!(a.data(), &[2.0, 4.0]),
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(
            ev("contains", &[s("hello"), s("ell")]),
            Value::logical_scalar(true)
        );
        assert_eq!(
            ev(
                "startsWith",
                &[s("hello"), Value::Char(CharArray::row("he"))]
            ),
            Value::logical_scalar(true)
        );
        assert_eq!(ev("replace", &[s("banana"), s("a"), s("o")]), s("bonono"));
        match ev("join", &[ev("split", &[s("a,b,c"), s(",")]), s("-")]) {
            Value::String(a) => assert_eq!(a.data(), &["a-b-c".to_string()]),
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(
            ev("extractBetween", &[s("abc[def]ghi"), s("["), s("]")]),
            s("def")
        );
        assert_eq!(ev("isstring", &[s("x")]), Value::logical_scalar(true));
        // String concatenation and comparison through the VM.
        assert_eq!(
            crate::call("contains", &[s("hello"), s("xyz")], 1)
                .unwrap()
                .values[0],
            Value::logical_scalar(false)
        );
    }
}
