//! Display formatting for values (`format short` / `format long`, `disp`).

use adytum_core::{CellArray, CharArray, Complex, Dims, NumericArray, StructArray, Value};

/// Display precision mode (MATLAB `format short` / `format long`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Format {
    /// Default: 4 decimal digits, switching to scientific outside 1e-5..1e5.
    #[default]
    Short,
    /// 15 significant digits.
    Long,
}

/// Formats a scalar double following `format short` / `format long`.
pub fn format_scalar(x: f64, format: Format) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Inf".into() } else { "-Inf".into() };
    }
    if x == 0.0 {
        return "0".into();
    }
    match format {
        Format::Short => {
            let ax = x.abs();
            if (1e-5..1e5).contains(&ax) {
                if x.fract() == 0.0 {
                    format!("{x:.0}")
                } else {
                    format!("{x:.4}")
                }
            } else {
                format!("{x:.4e}")
            }
        }
        Format::Long => {
            let s = format!("{x:.15}");
            trim_zeros(&s)
        }
    }
}

fn trim_zeros(s: &str) -> String {
    if s.contains('e') || s.contains('E') || !s.contains('.') {
        return s.to_string();
    }
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() || trimmed == "-" {
        "0".into()
    } else {
        trimmed.to_string()
    }
}

fn format_complex(z: Complex, format: Format) -> String {
    let norm = |x: f64| if x == 0.0 { 0.0 } else { x };
    let (re_v, im_v) = (norm(z.re), norm(z.im));
    let (re, im_abs) = match format {
        Format::Short => (format!("{:.4}", re_v), format!("{:.4}", im_v.abs())),
        Format::Long => (format!("{:.15}", re_v), format!("{:.15}", im_v.abs())),
    };
    let sign = if im_v < 0.0 { '-' } else { '+' };
    format!("{re} {sign} {im_abs}i")
}

/// Display width of one character (self-developed small wcwidth table):
/// 2 for East Asian wide/fullwidth, 0 for combining marks, 1 otherwise.
fn char_width(c: char) -> usize {
    let u = c as u32;
    if u == 0 {
        return 0;
    }
    if (0x0300..=0x036F).contains(&u) {
        return 0;
    }
    let wide = (0x1100..=0x115F).contains(&u)
        || (0x2E80..=0xA4CF).contains(&u)
        || (0xAC00..=0xD7A3).contains(&u)
        || (0xF900..=0xFAFF).contains(&u)
        || (0xFE30..=0xFE4F).contains(&u)
        || (0xFF00..=0xFF60).contains(&u)
        || (0xFFE0..=0xFFE6).contains(&u)
        || (0x20000..=0x3FFFD).contains(&u);
    if wide { 2 } else { 1 }
}

/// Display width of a string in terminal columns (CJK-aware).
pub fn display_width(text: &str) -> usize {
    text.chars().map(char_width).sum()
}

fn max_width(lines: &[String]) -> usize {
    lines.iter().map(|l| display_width(l)).max().unwrap_or(0)
}

/// Formats a value the way `disp` prints it (no variable name, no final
/// blank line).
pub fn format_value(value: &Value, format: Format) -> String {
    match value {
        Value::Double(a) => format_real_matrix(a.data(), a.dims(), format),
        Value::Complex(a) => format_complex_matrix(a.data(), a.dims(), format),
        Value::Single(a) => {
            let data: Vec<f64> = a.data().iter().map(|&v| v as f64).collect();
            format_real_matrix(&data, a.dims(), format)
        }
        Value::Int(a) => {
            let data: Vec<f64> = a.data().iter().map(|&v| v as f64).collect();
            format_real_matrix(&data, a.dims(), format)
        }
        Value::Logical(a) => {
            let data: Vec<f64> = a
                .data()
                .iter()
                .map(|&v| if v { 1.0 } else { 0.0 })
                .collect();
            format_real_matrix(&data, a.dims(), format)
        }
        Value::Char(a) => format_char(a),
        Value::String(a) => format_string_array(a),
        Value::Cell(a) => format_cell(a, format),
        Value::Struct(a) if adytum_core::is_duration_struct(a) => format_duration(a),
        Value::Struct(a) if adytum_core::is_datetime_struct(a) && datetime_nat(a) => {
            "NaT".to_string()
        }
        Value::Struct(a) => format_struct(a, format),
        Value::Sparse(sp) => {
            let (rows, cols) = (sp.rows(), sp.cols());
            format!(
                "sparse: {}/{} ({:.4}% dense) {}x{}",
                sp.nnz(),
                rows * cols,
                sp.density() * 100.0,
                rows,
                cols
            )
        }
        Value::Table(t) => {
            if t.names.is_empty() {
                "[]".into()
            } else {
                let mut out = String::from("    ");
                out.push_str(&t.names.join("    "));
                out.push_str(&format!("\n    {} rows", t.nrows));
                out
            }
        }
        Value::ClassObject(a) => format!(
            "{} with properties: {}",
            a.class,
            a.entries()
                .iter()
                .map(|(k, _)| k.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Handle(_) => "@handle".into(),
        Value::Colon => ":".into(),
    }
}

fn format_real_matrix(data: &[f64], dims: &Dims, format: Format) -> String {
    if dims.numel() == 0 {
        return "[]".into();
    }
    // MATLAB/Octave `disp` picks one numeric format for the whole matrix:
    // integers stay integer-formatted, mixed/non-integer values share 4
    // decimals (or scientific notation outside the short range).
    let all_finite = data.iter().all(|x| x.is_finite());
    // Integer-valued matrices print as plain integers up to 2^53 (never in
    // scientific notation); only non-integers use the float formatting rules.
    let all_integer = all_finite
        && data
            .iter()
            .all(|x| x.fract() == 0.0 && x.abs() < 9_007_199_254_740_992.0);
    let cells: Vec<String> = if all_integer {
        data.iter()
            .map(|&x| {
                let v = if x == 0.0 { 0.0 } else { x };
                format!("{v:.0}")
            })
            .collect()
    } else if format == Format::Short && all_finite {
        let max_abs = data.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        let min_nonzero = data
            .iter()
            .filter(|x| **x != 0.0)
            .fold(f64::INFINITY, |m, x| m.min(x.abs()));
        let sci = max_abs >= 1e5 || min_nonzero < 1e-3;
        data.iter()
            .map(|&x| {
                if sci {
                    format_scientific_four(x)
                } else {
                    format!("{x:.4}")
                }
            })
            .collect()
    } else {
        data.iter().map(|&x| format_scalar(x, format)).collect()
    };
    let width = max_width(&cells);
    let rows = dims.rows();
    let cols = dims.cols();
    let mut out = Vec::new();
    for r in 0..rows {
        let mut line = String::new();
        for c in 0..cols {
            let idx = c * rows + r;
            let cell = &cells[idx];
            if c > 0 {
                line.push_str("  ");
            }
            for _ in 0..width.saturating_sub(display_width(cell)) {
                line.push(' ');
            }
            line.push_str(cell);
        }
        out.push(line);
    }
    out.join("\n")
}

/// `1.0000e+10` style (C/Octave exponent with sign and at least two digits).
fn format_scientific_four(x: f64) -> String {
    let raw = format!("{x:.4e}");
    match raw.split_once('e') {
        Some((mantissa, exp)) => {
            let value: i32 = exp.parse().unwrap_or(0);
            format!("{mantissa}e{value:+03}")
        }
        None => raw,
    }
}

fn format_complex_matrix(data: &[Complex], dims: &Dims, format: Format) -> String {
    if dims.numel() == 0 {
        return "[]".into();
    }
    let cells: Vec<String> = data.iter().map(|&z| format_complex(z, format)).collect();
    let width = max_width(&cells);
    let rows = dims.rows();
    let cols = dims.cols();
    let mut out = Vec::new();
    for r in 0..rows {
        let mut line = String::new();
        for c in 0..cols {
            let idx = c * rows + r;
            let cell = &cells[idx];
            if c > 0 {
                line.push_str("  ");
            }
            for _ in 0..width.saturating_sub(display_width(cell)) {
                line.push(' ');
            }
            line.push_str(cell);
        }
        out.push(line);
    }
    out.join("\n")
}

fn format_char(a: &CharArray) -> String {
    if a.numel() == 0 {
        return "''".into();
    }
    let rows = a.dims().rows();
    let cols = a.dims().cols();
    let units = a.data();
    let mut lines = Vec::new();
    for r in 0..rows {
        let mut line = String::new();
        for c in 0..cols {
            let unit = units[c * rows + r];
            if let Some(ch) = char::from_u32(unit as u32) {
                line.push(ch);
            } else {
                line.push('?');
            }
        }
        lines.push(line);
    }
    lines.join("\n")
}

fn format_string_array(a: &adytum_core::StringArray) -> String {
    if a.numel() == 0 {
        return "[]".into();
    }
    let quoted: Vec<String> = a.data().iter().map(|s| format!("\"{s}\"")).collect();
    if a.numel() == 1 {
        quoted[0].clone()
    } else if a.dims().rows() == 1 {
        format!("[{}]", quoted.join("    "))
    } else {
        quoted.join("\n")
    }
}

fn format_cell(a: &CellArray, format: Format) -> String {
    if a.numel() == 0 {
        return "{}".into();
    }
    let mut parts = Vec::new();
    for value in a.data() {
        parts.push(format_value(value, format));
    }
    format!("{{{}}}", parts.join("  "))
}

fn datetime_nat(st: &StructArray) -> bool {
    st.slot_of("NaT")
        .and_then(|i| st.data().get(i))
        .map(|v| match v {
            Value::Logical(l) => l.data().first().copied().unwrap_or(false),
            Value::Double(a) => a.data().first().map(|x| *x != 0.0).unwrap_or(false),
            _ => false,
        })
        .unwrap_or(false)
}

/// Compact numeric formatting for duration display (no trailing zeros).
fn compact_number(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x == 0.0 {
        return "0".into();
    }
    if x.fract() == 0.0 && x.abs() < 1e15 {
        return format!("{x:.0}");
    }
    let s = format!("{x:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Duration display rules (custom; see docs/compat.md):
/// <60s -> "N sec", <3600 -> "N min", <86400 -> "N hr", else "N days".
fn format_duration(a: &StructArray) -> String {
    let secs = a
        .slot_of("Seconds")
        .and_then(|i| a.data().get(i))
        .and_then(|v| v.as_f64())
        .unwrap_or(f64::NAN);
    if secs.is_nan() {
        return "NaN".into();
    }
    let sign = if secs < 0.0 { "-" } else { "" };
    let abs = secs.abs();
    let (value, unit) = if abs < 60.0 {
        (abs, "sec")
    } else if abs < 3600.0 {
        (abs / 60.0, "min")
    } else if abs < 86400.0 {
        (abs / 3600.0, "hr")
    } else {
        (abs / 86400.0, "days")
    };
    format!("{sign}{} {unit}", compact_number(value))
}

fn format_struct(a: &StructArray, format: Format) -> String {
    let mut lines = Vec::new();
    let nfields = a.nfields();
    for (index, field) in a.fields().iter().enumerate() {
        let value = &a.data()[index % a.data().len().max(1).max(nfields)];
        let _ = value;
        lines.push(format!("    {field}"));
    }
    let mut out = String::new();
    if a.numel() == 1 {
        for (index, field) in a.fields().iter().enumerate() {
            let value = &a.data()[index];
            let text = format_value(value, format);
            out.push_str(&format!("    {field}: {text}\n"));
        }
    } else {
        out.push_str(&format!(
            "{}x{} struct array",
            a.dims().rows(),
            a.dims().cols()
        ));
    }
    out
}

/// Builds a `1 x n` double row vector.
pub fn row_value(data: Vec<f64>) -> Value {
    let n = data.len();
    Value::Double(NumericArray::from_column_major(Dims::matrix(1, n), data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_format_short() {
        assert_eq!(format_scalar(1.0, Format::Short), "1");
        assert_eq!(format_scalar(3.5, Format::Short), "3.5000");
        assert_eq!(format_scalar(0.0, Format::Short), "0");
        assert_eq!(format_scalar(-2.25, Format::Short), "-2.2500");
        assert_eq!(format_scalar(1e-6, Format::Short), "1.0000e-6");
        assert_eq!(format_scalar(f64::NAN, Format::Short), "NaN");
        assert_eq!(format_scalar(f64::INFINITY, Format::Short), "Inf");
    }

    #[test]
    fn scalar_format_long() {
        assert_eq!(format_scalar(1.5, Format::Long), "1.5");
        assert_eq!(
            format_scalar(std::f64::consts::PI, Format::Long),
            "3.141592653589793"
        );
    }

    #[test]
    fn matrix_columns_aligned() {
        let v = Value::Double(NumericArray::from_column_major(
            Dims::matrix(2, 2),
            vec![1.0, 20.0, 300.0, 4.0],
        ));
        let text = format_value(&v, Format::Short);
        assert_eq!(text, "  1  300\n 20    4");
    }

    #[test]
    fn complex_scalar_and_char() {
        let z = Value::complex_scalar(Complex::new(1.0, -2.0));
        assert_eq!(format_value(&z, Format::Short), "1.0000 - 2.0000i");
        let s = Value::Char(CharArray::row("hi"));
        assert_eq!(format_value(&s, Format::Short), "hi");
        let e = Value::empty_double();
        assert_eq!(format_value(&e, Format::Short), "[]");
    }

    #[test]
    fn complex_display_short_format() {
        let z = Value::complex_scalar(Complex::new(1.0, 2.0));
        assert_eq!(format_value(&z, Format::Short), "1.0000 + 2.0000i");
        let z = Value::complex_scalar(Complex::new(1.0, -2.0));
        assert_eq!(format_value(&z, Format::Short), "1.0000 - 2.0000i");
        // complex storage with zero imaginary part still shows + 0.0000i
        let z = Value::complex_scalar(Complex::new(0.0, 0.0));
        assert_eq!(format_value(&z, Format::Short), "0.0000 + 0.0000i");
        let z = Value::complex_scalar(Complex::new(-0.0, -0.0));
        assert_eq!(format_value(&z, Format::Short), "0.0000 + 0.0000i");
        let m = Value::Complex(adytum_core::ComplexArray::from_column_major(
            Dims::matrix(1, 2),
            vec![Complex::new(1.0, -2.0), Complex::new(3.0, 4.0)],
        ));
        let text = format_value(&m, Format::Short);
        assert!(text.contains("1.0000 - 2.0000i"), "{text}");
        assert!(text.contains("3.0000 + 4.0000i"), "{text}");
    }

    #[test]
    fn display_integer_values_plain() {
        assert_eq!(
            format_value(&Value::scalar(1234567.0), Format::Short),
            "1234567"
        );
        assert_eq!(
            format_value(&Value::scalar(999999.0), Format::Short),
            "999999"
        );
        assert_eq!(
            format_value(&Value::scalar(100000.0), Format::Short),
            "100000"
        );
        assert_eq!(format_value(&Value::scalar(-0.0), Format::Short), "0");
        let v = Value::Double(NumericArray::from_column_major(
            Dims::matrix(2, 2),
            vec![1.0, 3.0, 2.0, 4.0],
        ));
        assert_eq!(format_value(&v, Format::Short), "1  2\n3  4");
        // non-integer outside the short range still uses scientific notation
        let t = format_value(&Value::scalar(1234567.5), Format::Short);
        assert!(t.contains('e'), "{t}");
        // format long prints more digits for non-integers, integers stay plain
        let lo = format_value(&Value::scalar(std::f64::consts::PI), Format::Long);
        assert_eq!(lo, "3.141592653589793");
        assert_eq!(
            format_value(&Value::scalar(1234567.0), Format::Long),
            "1234567"
        );
    }

    #[test]
    fn cjk_display_width_is_two_columns() {
        assert_eq!(display_width("abc"), 3);
        assert_eq!(display_width("中文"), 4);
        assert_eq!(display_width("a中b"), 4);
        assert_eq!(display_width(""), 0);
    }
}
