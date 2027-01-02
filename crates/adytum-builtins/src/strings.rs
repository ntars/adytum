//! MATLAB `string` class support (double-quoted literals, M6): construction,
//! conversions and the common string-array functions.

use adytum_core::{
    AdytumError, CellArray, CharArray, Dims, LogicalArray, StringArray, Value, rt_error,
};

use crate::BuiltinResult;

type R = Result<BuiltinResult, AdytumError>;

/// Payload used by `missing()` to mark a numeric missing sentinel (a quiet NaN
/// with low mantissa bit set).
pub const MISSING_NAN_BITS: u64 = 0x7ff8_0000_0000_0001;
/// Internal string-array element representing `<missing>` (NUL code unit).
pub const MISSING_STRING: &str = "\u{0}";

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
            if a.dims().numel() == 0 {
                return Some(vec![String::new()]);
            }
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
    let mut ignore_case = false;
    let mut oi = 2usize;
    while oi < args.len() {
        if let Some(key) = strings_of(&args[oi]).and_then(|v| v.first().cloned()) {
            if key.eq_ignore_ascii_case("IgnoreCase") {
                ignore_case = args.get(oi + 1).and_then(Value::as_bool).unwrap_or(false);
                oi += 2;
                continue;
            }
        }
        oi += 1;
    }
    let flags: Vec<bool> = elementwise_strings(&lhs, &rhs, |a, b| {
        let (a2, b2) = if ignore_case {
            (a.to_lowercase(), b.to_lowercase())
        } else {
            (a.to_string(), b.to_string())
        };
        let hit = match name {
            "contains" => a2.contains(&b2),
            "startsWith" => a2.starts_with(&b2),
            _ => a2.ends_with(&b2),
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
        return if secs > 0.0 {
            "Inf".to_string()
        } else {
            "-Inf".to_string()
        };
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
            format!("{frac:.6}")
                .trim_start_matches("0.")
                .trim_end_matches('0')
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
                    if x.to_bits() == MISSING_NAN_BITS {
                        MISSING_STRING.to_string()
                    } else if x.fract() == 0.0 && x.abs() < 1e15 {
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
        Value::Struct(a) if adytum_core::is_categorical_struct(a) => {
            if let Some(slot) = a.slot_of("Values") {
                if let Some(Value::Cell(cell)) = a.data().get(slot) {
                    let data: Vec<String> = cell
                        .data()
                        .iter()
                        .map(|e| match e {
                            Value::Char(c) => c.as_string(),
                            Value::String(sa) => sa.data().first().cloned().unwrap_or_default(),
                            _ => String::new(),
                        })
                        .collect();
                    return one(Value::String(StringArray::from_column_major(
                        cell.dims().clone(),
                        data,
                    )));
                }
            }
            Err(rt_error(
                "Adytum:InvalidArgument",
                "string: malformed categorical array",
            ))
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
        Value::Double(a) => Ok(vec![
            a.data()
                .iter()
                .filter_map(|&x| {
                    if x.is_finite() && x >= 0.0 {
                        char::from_u32((x as u32).min(0xFFFF))
                    } else {
                        Some('\0')
                    }
                })
                .collect(),
        ]),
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
        Value::Struct(a) if adytum_core::is_calendar_duration_struct(a) => {
            let num = |name: &str| -> f64 {
                a.slot_of(name)
                    .and_then(|i| a.data().get(i))
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0)
            };
            let months = num("Months");
            let days = num("Days");
            let ms = num("Milliseconds");
            let mut parts: Vec<String> = Vec::new();
            if months != 0.0 {
                parts.push(format!("{}mo", months as i64));
            }
            if days != 0.0 || (months == 0.0 && ms == 0.0) {
                parts.push(format!("{}d", days as i64));
            }
            if ms != 0.0 {
                let secs = ms / 1000.0;
                if secs.fract() == 0.0 {
                    parts.push(format!("{}s", secs as i64));
                } else {
                    parts.push(format!("{secs}s"));
                }
            }
            one(Value::Char(CharArray::row(&parts.join(" "))))
        }
        Value::Struct(a) if adytum_core::is_duration_struct(a) => {
            let elems = duration_string_elements(a);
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
        .map(|s| {
            if s == MISSING_STRING {
                0.0
            } else {
                s.encode_utf16().count() as f64
            }
        })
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
            let parts: Vec<Value> = out.iter().map(|t| Value::Char(CharArray::row(t))).collect();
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
    // MATLAB collapses consecutive delimiters by default
    // (CollapseDelimiters = true); 'CollapseDelimiters', false keeps empties.
    let mut collapse = true;
    let mut i = 2usize;
    while i + 1 < args.len() {
        let key = strings_of(&args[i])
            .and_then(|s| s.first().cloned())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if key == "collapsedelimiters" {
            collapse = args[i + 1].as_bool().unwrap_or(true);
            i += 2;
            continue;
        }
        i += 1;
    }
    let pieces: Vec<String> = if delim.is_empty() {
        text.chars().map(|c| c.to_string()).collect()
    } else if collapse {
        text.split(&delim)
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect()
    } else {
        text.split(&delim).map(str::to_string).collect()
    };
    if matches!(v, Value::String(_)) {
        // MATLAB returns a 1-by-N row string array for a scalar input.
        let n = pieces.len();
        one(Value::String(StringArray::from_column_major(
            Dims::matrix(1, n),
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
            let parts: Vec<Value> = out.iter().map(|s| Value::Char(CharArray::row(s))).collect();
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
        Value::Struct(st) if adytum_core::is_categorical_struct(st) => {
            if let Some(slot) = st.slot_of("Values") {
                if let Some(Value::Cell(cell)) = st.data().get(slot) {
                    let data: Vec<Value> = cell
                        .data()
                        .iter()
                        .map(|e| match e {
                            Value::Char(ch) => Value::Char(CharArray::row(&ch.as_string())),
                            Value::String(sa) => Value::Char(CharArray::row(
                                &sa.data().first().cloned().unwrap_or_default(),
                            )),
                            other => other.clone(),
                        })
                        .collect();
                    return one(Value::Cell(CellArray::from_column_major(
                        cell.dims().clone(),
                        data,
                    )));
                }
            }
            Err(rt_error(
                "Adytum:InvalidArgument",
                "cellstr: malformed categorical array",
            ))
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
            let parts: Vec<Value> = out.iter().map(|t| Value::Char(CharArray::row(t))).collect();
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
            let parts: Vec<Value> = out.iter().map(|t| Value::Char(CharArray::row(t))).collect();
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
/// built on the Rust `regex` crate with a self-authored backtracking fallback
/// for look-around and backreference patterns.
struct RegexOpts {
    once: bool,
    modes: Vec<String>,
    case_insensitive: bool,
    lineanchors: bool,
    dotall: bool,
}

fn parse_regexp_opts(args: &[Value], start: usize, name: &str) -> RegexOpts {
    let mut opts = RegexOpts {
        once: false,
        modes: Vec::new(),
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
            "match" | "split" | "tokens" | "start" | "end" | "names" => opts.modes.push(text),
            "ignorecase" => opts.case_insensitive = true,
            "matchcase" => opts.case_insensitive = false,
            "lineanchors" => opts.lineanchors = true,
            "dotall" => opts.dotall = true,
            "dotexceptnewline" => opts.dotall = false,
            _ => {}
        }
    }
    if opts.modes.is_empty() {
        opts.modes.push("start".to_string());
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

// ---------------------------------------------------------------------------
// Self-authored backtracking engine (look-around, backreferences, captures)
// ---------------------------------------------------------------------------

#[derive(Clone)]
enum ClassItem {
    Char(char),
    Range(char, char),
    Digit,
    NotDigit,
    Word,
    NotWord,
    Space,
    NotSpace,
}

#[derive(Clone)]
enum Node {
    Empty,
    Literal(char),
    Any,
    Class {
        neg: bool,
        items: Vec<ClassItem>,
    },
    AnchorStart,
    AnchorEnd,
    Seq(Vec<Node>),
    Alt(Vec<Node>),
    Group {
        index: Option<usize>,
        node: Box<Node>,
    },
    Repeat {
        node: Box<Node>,
        min: usize,
        max: Option<usize>,
        greedy: bool,
    },
    BackRef(usize),
    Look {
        ahead: bool,
        positive: bool,
        node: Box<Node>,
    },
}

struct MiniRegex {
    root: Node,
    ngroups: usize,
    names: Vec<(usize, String)>,
}

struct MiniParser {
    chars: Vec<char>,
    pos: usize,
    ngroups: usize,
    names: Vec<(usize, String)>,
}

impl MiniParser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }
    fn parse_alt(&mut self) -> Node {
        let mut branches = vec![self.parse_seq()];
        while self.peek() == Some('|') {
            self.bump();
            branches.push(self.parse_seq());
        }
        if branches.len() == 1 {
            branches.pop().unwrap()
        } else {
            Node::Alt(branches)
        }
    }
    fn parse_seq(&mut self) -> Node {
        let mut items = Vec::new();
        while let Some(c) = self.peek() {
            if c == ')' || c == '|' {
                break;
            }
            let atom = self.parse_atom();
            let node = self.parse_quantifier(atom);
            items.push(node);
        }
        if items.is_empty() {
            Node::Empty
        } else if items.len() == 1 {
            items.pop().unwrap()
        } else {
            Node::Seq(items)
        }
    }
    fn parse_number(&mut self) -> Option<usize> {
        let mut n = 0usize;
        let mut any = false;
        while let Some(c) = self.peek() {
            if let Some(d) = c.to_digit(10) {
                n = n * 10 + d as usize;
                any = true;
                self.bump();
            } else {
                break;
            }
        }
        if any { Some(n) } else { None }
    }
    fn parse_quantifier(&mut self, atom: Node) -> Node {
        let (min, max) = match self.peek() {
            Some('*') => {
                self.bump();
                (0, None)
            }
            Some('+') => {
                self.bump();
                (1, None)
            }
            Some('?') => {
                self.bump();
                (0, Some(1))
            }
            Some('{') => {
                let save = self.pos;
                self.bump();
                if let Some(m) = self.parse_number() {
                    let mut max = Some(m);
                    if self.peek() == Some(',') {
                        self.bump();
                        max = self.parse_number();
                    }
                    if self.peek() == Some('}') {
                        self.bump();
                        (m, max)
                    } else {
                        self.pos = save;
                        return atom;
                    }
                } else {
                    self.pos = save;
                    return atom;
                }
            }
            _ => return atom,
        };
        let mut greedy = true;
        if self.peek() == Some('?') {
            self.bump();
            greedy = false;
        }
        Node::Repeat {
            node: Box::new(atom),
            min,
            max,
            greedy,
        }
    }
    fn parse_class(&mut self) -> Node {
        let mut neg = false;
        if self.peek() == Some('^') {
            self.bump();
            neg = true;
        }
        let mut items = Vec::new();
        let mut first = true;
        while let Some(c) = self.bump() {
            if c == ']' && !first {
                break;
            }
            first = false;
            let item = if c == '\\' {
                self.escape_item()
            } else {
                ClassItem::Char(c)
            };
            if let ClassItem::Char(start) = item {
                if self.peek() == Some('-') {
                    let save = self.pos;
                    self.bump();
                    if let Some(endc) = self.bump() {
                        if endc != ']' {
                            items.push(ClassItem::Range(start, endc));
                            continue;
                        } else {
                            items.push(ClassItem::Char(start));
                            items.push(ClassItem::Char('-'));
                            return Node::Class { neg, items };
                        }
                    } else {
                        self.pos = save;
                    }
                }
                items.push(ClassItem::Char(start));
            } else {
                items.push(item);
            }
        }
        Node::Class { neg, items }
    }
    fn escape_item(&mut self) -> ClassItem {
        match self.bump() {
            Some('d') => ClassItem::Digit,
            Some('D') => ClassItem::NotDigit,
            Some('w') => ClassItem::Word,
            Some('W') => ClassItem::NotWord,
            Some('s') => ClassItem::Space,
            Some('S') => ClassItem::NotSpace,
            Some('n') => ClassItem::Char('\n'),
            Some('t') => ClassItem::Char('\t'),
            Some('r') => ClassItem::Char('\r'),
            Some(c) => ClassItem::Char(c),
            None => ClassItem::Char('\\'),
        }
    }
    fn parse_atom(&mut self) -> Node {
        let Some(c) = self.bump() else {
            return Node::Empty;
        };
        match c {
            '.' => Node::Any,
            '^' => Node::AnchorStart,
            '$' => Node::AnchorEnd,
            '[' => self.parse_class(),
            '\\' => match self.peek() {
                Some(d) if d.is_ascii_digit() && d != '0' => {
                    let n = self.parse_number().unwrap_or(1);
                    Node::BackRef(n)
                }
                Some('b') => {
                    self.bump();
                    Node::Class {
                        neg: false,
                        items: vec![ClassItem::Word],
                    }
                }
                _ => {
                    let item = self.escape_item();
                    match item {
                        ClassItem::Char(ch) => Node::Literal(ch),
                        other => Node::Class {
                            neg: false,
                            items: vec![other],
                        },
                    }
                }
            },
            '(' => {
                if self.peek() == Some('?') {
                    self.bump();
                    match self.peek() {
                        Some(':') => {
                            self.bump();
                            let inner = self.parse_alt();
                            if self.peek() == Some(')') {
                                self.bump();
                            }
                            inner
                        }
                        Some('=') => {
                            self.bump();
                            let inner = self.parse_alt();
                            if self.peek() == Some(')') {
                                self.bump();
                            }
                            Node::Look {
                                ahead: true,
                                positive: true,
                                node: Box::new(inner),
                            }
                        }
                        Some('!') => {
                            self.bump();
                            let inner = self.parse_alt();
                            if self.peek() == Some(')') {
                                self.bump();
                            }
                            Node::Look {
                                ahead: true,
                                positive: false,
                                node: Box::new(inner),
                            }
                        }
                        Some('<') => {
                            self.bump();
                            match self.peek() {
                                Some('=') | Some('!') => {
                                    let positive = self.peek() == Some('=');
                                    self.bump();
                                    let inner = self.parse_alt();
                                    if self.peek() == Some(')') {
                                        self.bump();
                                    }
                                    Node::Look {
                                        ahead: false,
                                        positive,
                                        node: Box::new(inner),
                                    }
                                }
                                _ => {
                                    let mut name = String::new();
                                    while let Some(ch) = self.peek() {
                                        if ch == '>' {
                                            break;
                                        }
                                        name.push(ch);
                                        self.bump();
                                    }
                                    if self.peek() == Some('>') {
                                        self.bump();
                                    }
                                    self.ngroups += 1;
                                    let idx = self.ngroups;
                                    self.names.push((idx, name));
                                    let inner = self.parse_alt();
                                    if self.peek() == Some(')') {
                                        self.bump();
                                    }
                                    Node::Group {
                                        index: Some(idx),
                                        node: Box::new(inner),
                                    }
                                }
                            }
                        }
                        _ => {
                            let inner = self.parse_alt();
                            if self.peek() == Some(')') {
                                self.bump();
                            }
                            inner
                        }
                    }
                } else {
                    self.ngroups += 1;
                    let idx = self.ngroups;
                    let inner = self.parse_alt();
                    if self.peek() == Some(')') {
                        self.bump();
                    }
                    Node::Group {
                        index: Some(idx),
                        node: Box::new(inner),
                    }
                }
            }
            other => Node::Literal(other),
        }
    }
}

fn mini_parse(pattern: &str) -> MiniRegex {
    let mut p = MiniParser {
        chars: pattern.chars().collect(),
        pos: 0,
        ngroups: 0,
        names: Vec::new(),
    };
    let root = p.parse_alt();
    MiniRegex {
        root,
        ngroups: p.ngroups,
        names: p.names,
    }
}

struct MiniCtx<'a> {
    chars: &'a [char],
    ci: bool,
    dotall: bool,
    lineanchors: bool,
}

impl<'a> MiniCtx<'a> {
    fn eqc(&self, a: char, b: char) -> bool {
        if self.ci {
            a.to_lowercase().eq(b.to_lowercase())
        } else {
            a == b
        }
    }
    fn is_word(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }
    fn class_match(&self, neg: bool, items: &[ClassItem], c: char) -> bool {
        let mut hit = false;
        for it in items {
            let m = match it {
                ClassItem::Char(x) => self.eqc(c, *x),
                ClassItem::Range(a, b) => {
                    if self.ci {
                        let lc = c.to_ascii_lowercase();
                        lc >= a.to_ascii_lowercase() && lc <= b.to_ascii_lowercase()
                    } else {
                        c >= *a && c <= *b
                    }
                }
                ClassItem::Digit => c.is_ascii_digit(),
                ClassItem::NotDigit => !c.is_ascii_digit(),
                ClassItem::Word => Self::is_word(c),
                ClassItem::NotWord => !Self::is_word(c),
                ClassItem::Space => c.is_whitespace(),
                ClassItem::NotSpace => !c.is_whitespace(),
            };
            if m {
                hit = true;
                break;
            }
        }
        if neg { !hit } else { hit }
    }
    fn slice_text(&self, s: usize, e: usize) -> String {
        self.chars[s..e].iter().collect()
    }
    fn match_node(
        &self,
        node: &Node,
        pos: usize,
        caps: &[Option<(usize, usize)>],
    ) -> Vec<MatchState> {
        match node {
            Node::Empty => vec![(pos, caps.to_vec())],
            Node::Literal(ch) => {
                if pos < self.chars.len() && self.eqc(self.chars[pos], *ch) {
                    vec![(pos + 1, caps.to_vec())]
                } else {
                    Vec::new()
                }
            }
            Node::Any => {
                if pos < self.chars.len() && (self.dotall || self.chars[pos] != '\n') {
                    vec![(pos + 1, caps.to_vec())]
                } else {
                    Vec::new()
                }
            }
            Node::Class { neg, items } => {
                if pos < self.chars.len() && self.class_match(*neg, items, self.chars[pos]) {
                    vec![(pos + 1, caps.to_vec())]
                } else {
                    Vec::new()
                }
            }
            Node::AnchorStart => {
                if pos == 0 || (self.lineanchors && pos > 0 && self.chars[pos - 1] == '\n') {
                    vec![(pos, caps.to_vec())]
                } else {
                    Vec::new()
                }
            }
            Node::AnchorEnd => {
                if pos == self.chars.len()
                    || (self.lineanchors && pos < self.chars.len() && self.chars[pos] == '\n')
                {
                    vec![(pos, caps.to_vec())]
                } else {
                    Vec::new()
                }
            }
            Node::Seq(items) => {
                let mut states = vec![(pos, caps.to_vec())];
                for it in items {
                    let mut next = Vec::new();
                    for (p, c) in states {
                        next.extend(self.match_node(it, p, &c));
                    }
                    states = next;
                    if states.is_empty() {
                        break;
                    }
                }
                states
            }
            Node::Alt(branches) => {
                let mut out = Vec::new();
                for b in branches {
                    out.extend(self.match_node(b, pos, caps));
                }
                out
            }
            Node::Group { index, node } => {
                let inner = self.match_node(node, pos, caps);
                let mut out = Vec::new();
                for (end, mut c) in inner {
                    if let Some(idx) = index {
                        if *idx >= 1 && *idx <= c.len() {
                            c[*idx - 1] = Some((pos, end));
                        }
                    }
                    out.push((end, c));
                }
                out
            }
            Node::Repeat {
                node,
                min,
                max,
                greedy,
            } => {
                let mut out = Vec::new();
                self.repeat_collect(node, pos, caps, 0, *min, *max, *greedy, &mut out);
                out
            }
            Node::BackRef(idx) => {
                if *idx >= 1 && *idx <= caps.len() {
                    if let Some((s, e)) = caps[*idx - 1] {
                        let len = e - s;
                        if pos + len <= self.chars.len() {
                            let mut ok = true;
                            for k in 0..len {
                                if !self.eqc(self.chars[s + k], self.chars[pos + k]) {
                                    ok = false;
                                    break;
                                }
                            }
                            if ok {
                                return vec![(pos + len, caps.to_vec())];
                            }
                        }
                    }
                }
                Vec::new()
            }
            Node::Look {
                ahead,
                positive,
                node,
            } => {
                let hit = if *ahead {
                    !self.match_node(node, pos, caps).is_empty()
                } else {
                    let mut found = false;
                    for start in 0..=pos {
                        for (end, _) in self.match_node(node, start, caps) {
                            if end == pos {
                                found = true;
                                break;
                            }
                        }
                        if found {
                            break;
                        }
                    }
                    found
                };
                if hit == *positive {
                    vec![(pos, caps.to_vec())]
                } else {
                    Vec::new()
                }
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn repeat_collect(
        &self,
        node: &Node,
        pos: usize,
        caps: &[Option<(usize, usize)>],
        count: usize,
        min: usize,
        max: Option<usize>,
        greedy: bool,
        out: &mut Vec<MatchState>,
    ) {
        let can_more = max.map(|m| count < m).unwrap_or(true);
        let mut deeper: Vec<MatchState> = Vec::new();
        if can_more {
            for (p2, c2) in self.match_node(node, pos, caps) {
                if p2 == pos {
                    if count < min {
                        self.repeat_collect(node, p2, &c2, count + 1, min, max, greedy, out);
                    }
                    continue;
                }
                self.repeat_collect(node, p2, &c2, count + 1, min, max, greedy, &mut deeper);
            }
        }
        let mut base = Vec::new();
        if count >= min {
            base.push((pos, caps.to_vec()));
        }
        if greedy {
            out.extend(deeper);
            out.extend(base);
        } else {
            out.extend(base);
            out.extend(deeper);
        }
    }
}

type MatchState = (usize, Vec<Option<(usize, usize)>>);

struct MatchInfo {
    start: usize,
    end: usize,
    text: String,
    groups: Vec<String>,
    named: Vec<(String, String)>,
}

fn mini_find_all(
    pattern: &str,
    text: &str,
    opts: &RegexOpts,
) -> Result<Vec<MatchInfo>, AdytumError> {
    let re = mini_parse(pattern);
    let chars: Vec<char> = text.chars().collect();
    let mut byte_of: Vec<usize> = text.char_indices().map(|(b, _)| b).collect();
    byte_of.push(text.len());
    let ctx = MiniCtx {
        chars: &chars,
        ci: opts.case_insensitive,
        dotall: opts.dotall,
        lineanchors: opts.lineanchors,
    };
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos <= chars.len() {
        let mut found_any = false;
        let mut next_pos = pos;
        for start in pos..=chars.len() {
            let caps = vec![None; re.ngroups];
            if let Some((end, c)) = ctx.match_node(&re.root, start, &caps).into_iter().next() {
                let mut groups = Vec::with_capacity(re.ngroups);
                for cap in c.iter().take(re.ngroups) {
                    if let Some((gs, ge)) = *cap {
                        groups.push(ctx.slice_text(gs, ge));
                    } else {
                        groups.push(String::new());
                    }
                }
                let named: Vec<(String, String)> = re
                    .names
                    .iter()
                    .map(|(idx, name)| {
                        let v = if *idx >= 1 && *idx <= groups.len() {
                            groups[*idx - 1].clone()
                        } else {
                            String::new()
                        };
                        (name.clone(), v)
                    })
                    .collect();
                out.push(MatchInfo {
                    start: byte_of[start],
                    end: byte_of[end],
                    text: ctx.slice_text(start, end),
                    groups,
                    named,
                });
                next_pos = if end > start { end } else { start + 1 };
                found_any = true;
                break;
            }
        }
        if !found_any {
            break;
        }
        pos = next_pos;
        if opts.once {
            break;
        }
    }
    Ok(out)
}

fn regexp_fn(name: &str, args: &[Value]) -> R {
    let text = char_value(&string_arg(args, 0, name)?);
    let pattern = char_value(&string_arg(args, 1, name)?);
    let opts = parse_regexp_opts(args, 2, name);
    let once = opts.once;
    let needs_mini = pattern.contains("(?=")
        || pattern.contains("(?!")
        || pattern.contains("(?<=")
        || pattern.contains("(?<!")
        || has_backreference(&pattern);
    let matches: Vec<MatchInfo> = if needs_mini {
        mini_find_all(&pattern, &text, &opts)?
    } else {
        let re = build_regex(&pattern, &opts, name)?;
        let names: Vec<String> = re
            .capture_names()
            .skip(1)
            .flatten()
            .map(|s| s.to_string())
            .collect();
        let mut infos = Vec::new();
        for caps in re.captures_iter(&text) {
            let Some(m) = caps.get(0) else { continue };
            let groups: Vec<String> = (1..caps.len())
                .map(|i| {
                    caps.get(i)
                        .map(|x| x.as_str().to_string())
                        .unwrap_or_default()
                })
                .collect();
            let mut named = Vec::new();
            for nm in &names {
                let v = caps
                    .name(nm)
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default();
                named.push((nm.clone(), v));
            }
            infos.push(MatchInfo {
                start: m.start(),
                end: m.end(),
                text: m.as_str().to_string(),
                groups,
                named,
            });
        }
        infos
    };
    let mode_value = |mode: &str| -> Value {
        match mode {
            "match" => {
                let data: Vec<Value> = matches
                    .iter()
                    .map(|m| Value::Char(CharArray::row(&m.text)))
                    .collect();
                if once {
                    data.into_iter()
                        .next()
                        .unwrap_or_else(|| Value::Char(CharArray::row("")))
                } else {
                    let n = data.len();
                    Value::Cell(CellArray::from_column_major(Dims::matrix(1, n), data))
                }
            }
            "split" => {
                let mut parts: Vec<Value> = Vec::new();
                let mut last = 0usize;
                for m in &matches {
                    parts.push(Value::Char(CharArray::row(&text[last..m.start])));
                    last = m.end;
                }
                parts.push(Value::Char(CharArray::row(&text[last..])));
                let n = parts.len();
                Value::Cell(CellArray::from_column_major(Dims::matrix(1, n), parts))
            }
            "tokens" => {
                let mut groups: Vec<Value> = Vec::new();
                for m in &matches {
                    let inner: Vec<Value> = m
                        .groups
                        .iter()
                        .map(|g| Value::Char(CharArray::row(g)))
                        .collect();
                    let n = inner.len();
                    groups.push(Value::Cell(CellArray::from_column_major(
                        Dims::matrix(1, n),
                        inner,
                    )));
                }
                if once {
                    groups
                        .into_iter()
                        .next()
                        .unwrap_or_else(Value::empty_double)
                } else {
                    let n = groups.len();
                    Value::Cell(CellArray::from_column_major(Dims::matrix(1, n), groups))
                }
            }
            "names" => {
                let field_names: Vec<String> = matches
                    .first()
                    .map(|m| m.named.iter().map(|(n, _)| n.clone()).collect())
                    .unwrap_or_default();
                let mut data: Vec<Value> = Vec::new();
                let mut n = 0usize;
                for m in &matches {
                    for (_, v) in &m.named {
                        data.push(Value::Char(CharArray::row(v)));
                    }
                    n += 1;
                }
                if n == 0 {
                    let empty = vec![Value::Char(CharArray::row("")); field_names.len()];
                    data = empty;
                    n = 1;
                }
                Value::Struct(adytum_core::StructArray::from_column_major(
                    Dims::matrix(1, n),
                    field_names,
                    data,
                ))
            }
            "end" => {
                let idx: Vec<f64> = matches
                    .iter()
                    .map(|m| char_position(&text, m.end) as f64)
                    .collect();
                if once {
                    Value::scalar(idx.first().copied().unwrap_or(0.0))
                } else {
                    Value::Double(adytum_core::NumericArray::from_column_major(
                        Dims::matrix(1, idx.len()),
                        idx,
                    ))
                }
            }
            _ => {
                let idx: Vec<f64> = matches
                    .iter()
                    .map(|m| (char_position(&text, m.start) + 1) as f64)
                    .collect();
                if once {
                    Value::scalar(idx.first().copied().unwrap_or(0.0))
                } else {
                    Value::Double(adytum_core::NumericArray::from_column_major(
                        Dims::matrix(1, idx.len()),
                        idx,
                    ))
                }
            }
        }
    };
    let mut values = Vec::new();
    for mode in &opts.modes {
        values.push(mode_value(mode));
    }
    Ok(BuiltinResult {
        values,
        text: String::new(),
    })
}

fn has_backreference(pattern: &str) -> bool {
    let chars: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    let mut in_class = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            let n = chars[i + 1];
            if !in_class && n.is_ascii_digit() && n != '0' {
                return true;
            }
            i += 2;
            continue;
        }
        if c == '[' {
            in_class = true;
        } else if c == ']' {
            in_class = false;
        }
        i += 1;
    }
    false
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
            let parts: Vec<Value> = out.iter().map(|t| Value::Char(CharArray::row(t))).collect();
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
