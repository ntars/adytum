//! M3 builtin functions: sets, sorting, strings, structs, cells, shape
//! manipulation and the remaining math. All functions are pure over `Value`
//! inputs; functions needing VM context (`feval`, `eval`, file IO) live in
//! the VM's frame-aware dispatch.

#![allow(clippy::needless_range_loop)]

use adytum_core::{
    AdytumError, CellArray, CharArray, Complex, ComplexArray, Dims, IntArray, LogicalArray,
    NumericArray, StringArray, StructArray, Value, rt_error,
};

type R = Result<Value, AdytumError>;

fn first(args: &[Value]) -> Result<&Value, AdytumError> {
    args.first()
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "not enough input arguments"))
}

fn second(args: &[Value]) -> Result<&Value, AdytumError> {
    args.get(1)
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "not enough input arguments"))
}

fn int_of(v: &Value, name: &str) -> Result<usize, AdytumError> {
    v.as_f64()
        .filter(|x| x.is_finite() && *x >= 0.0 && x.fract() == 0.0)
        .map(|x| x as usize)
        .ok_or_else(|| {
            rt_error(
                "Adytum:InvalidArgument",
                format!("{name}: expected a non-negative integer"),
            )
        })
}

fn real_data(v: &Value) -> Result<(Dims, Vec<f64>), AdytumError> {
    match v {
        Value::Double(a) => Ok((a.dims().clone(), a.data().to_vec())),
        Value::Single(a) => Ok((
            a.dims().clone(),
            a.data().iter().map(|&x| x as f64).collect(),
        )),
        Value::Int(a) => Ok((
            a.dims().clone(),
            a.data().iter().map(|&x| x as f64).collect(),
        )),
        Value::Logical(a) => Ok((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&b| if b { 1.0 } else { 0.0 })
                .collect(),
        )),
        Value::Char(a) => Ok((
            a.dims().clone(),
            a.data().iter().map(|&u| u as f64).collect(),
        )),
        Value::Sparse(sp) => {
            let (_, _, re, _) = sp.to_dense();
            Ok((sp.dims().clone(), re))
        }
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            "expected a real numeric array",
        )),
    }
}

fn row(data: Vec<f64>) -> Value {
    let n = data.len();
    Value::Double(NumericArray::from_column_major(Dims::matrix(1, n), data))
}

fn col(data: Vec<f64>) -> Value {
    let n = data.len();
    Value::Double(NumericArray::from_column_major(Dims::matrix(n, 1), data))
}

fn is_row_vector(dims: &Dims) -> bool {
    dims.ndims() == 2 && dims.rows() == 1
}

fn is_col_vector(dims: &Dims) -> bool {
    dims.ndims() == 2 && dims.cols() == 1
}

/// Text of a char or scalar string argument.
fn text_arg(v: &Value, name: &str) -> Result<String, AdytumError> {
    match v {
        Value::Char(a) => Ok(a.as_string()),
        Value::String(a) if a.numel() == 1 => Ok(a.data()[0].clone()),
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            format!("{name}: expected a char or string scalar"),
        )),
    }
}

fn as_text(v: &Value, name: &str) -> Result<String, AdytumError> {
    match v {
        Value::Char(a) => Ok(a.as_string()),
        Value::String(a) if a.numel() == 1 => Ok(a.data().first().cloned().unwrap_or_default()),
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            format!("{name}: expected a char or string value"),
        )),
    }
}

// ---------------------------------------------------------------------------
// Logic, sets and sorting
// ---------------------------------------------------------------------------

/// Builtin `any`.
fn cdefault_dim(dims: &Dims) -> usize {
    dims.as_slice()
        .iter()
        .position(|&d| d != 1)
        .map(|i| i + 1)
        .unwrap_or(1)
}

fn along_dim_complex(dims: &Dims, data: &[Complex], dim: usize) -> (Dims, Vec<Vec<Complex>>) {
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let len = shape[d];
    let stride: usize = shape[..d].iter().product::<usize>();
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out_dims = shape.clone();
    out_dims[d] = 1;
    let mut slices = Vec::with_capacity(stride * outer);
    for o in 0..outer {
        for s in 0..stride {
            let mut v = Vec::with_capacity(len);
            for k in 0..len {
                v.push(data[o * stride * len + k * stride + s]);
            }
            slices.push(v);
        }
    }
    (Dims::new(out_dims), slices)
}

fn complex_cmul(a: Complex, b: Complex) -> Complex {
    a * b
}

fn cmedian(mut v: Vec<Complex>) -> Complex {
    if v.is_empty() {
        return Complex::new(f64::NAN, 0.0);
    }
    v.sort_by(|x, y| {
        x.abs()
            .partial_cmp(&y.abs())
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(
                x.arg()
                    .partial_cmp(&y.arg())
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
    });
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]).scale(0.5)
    }
}

fn cvalue(dims: Dims, data: Vec<Complex>) -> Value {
    Value::Complex(ComplexArray::from_column_major(dims, data))
}

/// Slices `data` along the 1-based `dim` into column-major vectors.
fn along_dim(dims: &Dims, data: &[f64], dim: usize) -> (Dims, Vec<Vec<f64>>) {
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let len = shape[d];
    let stride: usize = shape[..d].iter().product::<usize>();
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out_dims = shape.clone();
    out_dims[d] = 1;
    let mut slices = Vec::with_capacity(stride * outer);
    for o in 0..outer {
        for s in 0..stride {
            let mut v = Vec::with_capacity(len);
            for k in 0..len {
                v.push(data[o * stride * len + k * stride + s]);
            }
            slices.push(v);
        }
    }
    (Dims::new(out_dims), slices)
}

/// Builtin `any` (first non-singleton dimension by default; optional dim arg).
pub fn any(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    if let Some(dim) = args.get(1).and_then(|v| v.as_f64()) {
        let (out_dims, slices) = along_dim(&dims, &data, dim.max(1.0) as usize);
        let out: Vec<bool> = slices.iter().map(|v| v.iter().any(|&x| x != 0.0)).collect();
        return Ok(Value::Logical(LogicalArray::from_column_major(
            out_dims, out,
        )));
    }
    let truth = |v: &Value| -> Result<Vec<bool>, AdytumError> {
        Ok(real_data(v)?.1.iter().map(|&x| x != 0.0).collect())
    };
    let _ = truth;
    if dims.numel() == 0 && dims.as_slice().iter().all(|&d| d == 0) {
        return Ok(Value::logical_scalar(false));
    }
    if is_row_vector(&dims) || is_col_vector(&dims) || dims.is_scalar() {
        return Ok(Value::logical_scalar(data.iter().any(|&x| x != 0.0)));
    }
    let rows = dims.rows();
    let cols = dims.cols();
    let mut out = Vec::with_capacity(cols);
    for c in 0..cols {
        out.push(data[c * rows..(c + 1) * rows].iter().any(|&x| x != 0.0));
    }
    Ok(Value::Logical(LogicalArray::from_column_major(
        Dims::matrix(1, cols),
        out,
    )))
}

/// Builtin `all`.
pub fn all(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    if let Some(dim) = args.get(1).and_then(|v| v.as_f64()) {
        let (out_dims, slices) = along_dim(&dims, &data, dim.max(1.0) as usize);
        let out: Vec<bool> = slices.iter().map(|v| v.iter().all(|&x| x != 0.0)).collect();
        return Ok(Value::Logical(LogicalArray::from_column_major(
            out_dims, out,
        )));
    }
    if dims.numel() == 0 && dims.as_slice().iter().all(|&d| d == 0) {
        return Ok(Value::logical_scalar(true));
    }
    if is_row_vector(&dims) || is_col_vector(&dims) || dims.is_scalar() {
        return Ok(Value::logical_scalar(data.iter().all(|&x| x != 0.0)));
    }
    let rows = dims.rows();
    let cols = dims.cols();
    let mut out = Vec::with_capacity(cols);
    for c in 0..cols {
        out.push(data[c * rows..(c + 1) * rows].iter().all(|&x| x != 0.0));
    }
    Ok(Value::Logical(LogicalArray::from_column_major(
        Dims::matrix(1, cols),
        out,
    )))
}

/// Builtin `nnz`.
pub fn nnz(args: &[Value]) -> R {
    let (_, data) = real_data(first(args)?)?;
    Ok(Value::scalar(
        data.iter().filter(|&&x| x != 0.0).count() as f64
    ))
}

/// Comparator for `sort`: NaN sorts last regardless of direction.
fn sort_cmp(a: f64, b: f64, descend: bool) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (a.is_nan(), b.is_nan()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        _ => {
            let o = a.partial_cmp(&b).unwrap_or(Ordering::Equal);
            if descend { o.reverse() } else { o }
        }
    }
}

/// Sorts arbitrary cloneable elements along a dimension (column-major layout).
fn sort_items<T: Clone>(
    items: &[T],
    dims: &Dims,
    args: &[Value],
    cmp: impl Fn(&T, &T) -> std::cmp::Ordering,
    wrap: impl FnOnce(Dims, Vec<T>) -> Value,
) -> R {
    let (dim_opt, descend) = sort_options(args);
    let dim = dim_opt.unwrap_or_else(|| {
        dims.as_slice()
            .iter()
            .position(|&d| d != 1)
            .map(|i| i + 1)
            .unwrap_or(1)
    });
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let len = shape[d];
    if len <= 1 {
        return Ok(wrap(Dims::new(shape), items.to_vec()));
    }
    let stride: usize = shape[..d].iter().product::<usize>();
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out = items.to_vec();
    for o in 0..outer {
        for s in 0..stride {
            let base = o * stride * len + s;
            let mut slice: Vec<T> = (0..len).map(|k| items[base + k * stride].clone()).collect();
            slice.sort_by(|a, b| if descend { cmp(b, a) } else { cmp(a, b) });
            for k in 0..len {
                out[base + k * stride] = slice[k].clone();
            }
        }
    }
    Ok(wrap(Dims::new(shape), out))
}

/// Sort index output for arbitrary keys along a dimension (1-based).
fn sort_items_indices<T>(
    items: &[T],
    dims: &Dims,
    args: &[Value],
    cmp: impl Fn(&T, &T) -> std::cmp::Ordering,
) -> R {
    let (dim_opt, descend) = sort_options(args);
    let dim = dim_opt.unwrap_or_else(|| {
        dims.as_slice()
            .iter()
            .position(|&d| d != 1)
            .map(|i| i + 1)
            .unwrap_or(1)
    });
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let len = shape[d];
    let stride: usize = shape[..d].iter().product::<usize>();
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out = vec![0.0; items.len()];
    for o in 0..outer {
        for s in 0..stride {
            let base = o * stride * len + s;
            let mut pairs: Vec<(usize, usize)> = (0..len).map(|k| (k, base + k * stride)).collect();
            pairs.sort_by(|&(ia, ka), &(ib, kb)| {
                let o = cmp(&items[ka], &items[kb]);
                if descend { o.reverse() } else { o }.then_with(|| ia.cmp(&ib))
            });
            for k in 0..len {
                out[base + k * stride] = (pairs[k].0 + 1) as f64;
            }
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::new(shape),
        out,
    )))
}

/// Total ordering key for cell elements (text first by content, then others).
fn cell_order_key(v: &Value) -> String {
    match v {
        Value::Char(c) => format!("0:{}", c.as_string()),
        Value::String(s) => format!("0:{}", s.data().first().cloned().unwrap_or_default()),
        Value::Logical(a) => format!("1:{:?}", a.data()),
        Value::Double(a) => format!("2:{:?}", a.data()),
        Value::Single(a) => format!("2:{:?}", a.data()),
        Value::Int(a) => format!("2:{:?}", a.data()),
        Value::Complex(a) => format!("3:{:?}", a.data()),
        other => format!("4:{other:?}"),
    }
}

fn sort_options(args: &[Value]) -> (Option<usize>, bool) {
    let mut dim = None;
    let mut descend = false;
    for a in args.iter().skip(1) {
        match a {
            Value::Char(c) => {
                if c.as_string().eq_ignore_ascii_case("descend") {
                    descend = true;
                }
            }
            Value::String(sv) => {
                if sv
                    .data()
                    .first()
                    .map(|t| t.eq_ignore_ascii_case("descend"))
                    .unwrap_or(false)
                {
                    descend = true;
                }
            }
            _ => {
                if let Some(d) = a.as_f64() {
                    dim = Some(d.max(1.0) as usize);
                }
            }
        }
    }
    (dim, descend)
}

fn is_datetime_like(st: &adytum_core::StructArray) -> bool {
    st.slot_of("Year").is_some()
        && st.slot_of("Month").is_some()
        && st.slot_of("Day").is_some()
        && st.slot_of("Hour").is_some()
        && st.slot_of("Minute").is_some()
        && st.slot_of("Second").is_some()
}

fn datetime_serial_at(st: &adytum_core::StructArray, elem: usize) -> Option<f64> {
    let nf = st.nfields();
    let get = |name: &str| -> Option<f64> {
        st.slot_of(name)
            .and_then(|slot| st.data().get(elem * nf + slot)?.as_f64())
    };
    let year = get("Year")?;
    let month = get("Month")?;
    let day = get("Day")?;
    let hour = get("Hour").unwrap_or(0.0);
    let minute = get("Minute").unwrap_or(0.0);
    let second = get("Second").unwrap_or(0.0);
    let (mut y, mut m) = (year, month);
    if m <= 2.0 {
        y -= 1.0;
        m += 12.0;
    }
    let a = (y / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    let jd = (365.25 * (y + 4716.0)).floor() + (30.6001 * (m + 1.0)).floor() + day + b - 1524.5;
    Some(jd - 1721058.5 + (hour + minute / 60.0 + second / 3600.0) / 24.0)
}

/// Sorts a datetime struct array by serial date (NaN/unparsable last).
fn sort_datetime_struct(st: &adytum_core::StructArray, descend: bool) -> R {
    let n = st.numel();
    let nf = st.nfields();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&x, &y| {
        let sx = datetime_serial_at(st, x).unwrap_or(f64::NAN);
        let sy = datetime_serial_at(st, y).unwrap_or(f64::NAN);
        match (sx.is_nan(), sy.is_nan()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Greater,
            (false, true) => std::cmp::Ordering::Less,
            _ => sx.partial_cmp(&sy).unwrap_or(std::cmp::Ordering::Equal),
        }
    });
    if descend {
        let (mut vals, mut nans): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
        for i in order {
            let is_nan = datetime_serial_at(st, i)
                .map(|x| x.is_nan())
                .unwrap_or(true);
            if is_nan {
                nans.push(i);
            } else {
                vals.push(i);
            }
        }
        vals.reverse();
        vals.extend(nans);
        order = vals;
    }
    let mut data = Vec::with_capacity(n * nf);
    for &i in &order {
        for f in 0..nf {
            data.push(st.data()[i * nf + f].clone());
        }
    }
    Ok(Value::Struct(adytum_core::StructArray::from_column_major(
        st.dims().clone(),
        st.fields().to_vec(),
        data,
    )))
}

fn complex_sort_cmp(a: Complex, b: Complex, descend: bool) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (aa, ab) = (a.abs(), b.abs());
    let o = match (aa.is_nan(), ab.is_nan()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        _ => {
            let c = aa.partial_cmp(&ab).unwrap_or(Ordering::Equal);
            if c != Ordering::Equal {
                c
            } else {
                let (ga, gb) = (a.arg(), b.arg());
                match (ga.is_nan(), gb.is_nan()) {
                    (true, true) => Ordering::Equal,
                    (true, false) => Ordering::Greater,
                    (false, true) => Ordering::Less,
                    _ => ga.partial_cmp(&gb).unwrap_or(Ordering::Equal),
                }
            }
        }
    };
    if descend && !aa.is_nan() && !ab.is_nan() {
        o.reverse()
    } else {
        o
    }
}

fn sort_complex_values(a: &ComplexArray, args: &[Value]) -> R {
    let dims = a.dims().clone();
    let data = a.data().to_vec();
    let (dim_opt, descend) = sort_options(args);
    let dim = dim_opt.unwrap_or_else(|| {
        dims.as_slice()
            .iter()
            .position(|&d| d != 1)
            .map(|i| i + 1)
            .unwrap_or(1)
    });
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let len = shape[d];
    let stride: usize = shape[..d].iter().product::<usize>();
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out = data.clone();
    for o in 0..outer {
        for s in 0..stride {
            let mut slice: Vec<Complex> = Vec::with_capacity(len);
            for k in 0..len {
                slice.push(data[o * stride * len + k * stride + s]);
            }
            slice.sort_by(|x, y| complex_sort_cmp(*x, *y, descend));
            for k in 0..len {
                out[o * stride * len + k * stride + s] = slice[k];
            }
        }
    }
    Ok(Value::Complex(ComplexArray::from_column_major(
        Dims::new(shape),
        out,
    )))
}

fn sort_complex_indices(a: &ComplexArray, args: &[Value]) -> R {
    let dims = a.dims().clone();
    let data = a.data().to_vec();
    let (dim_opt, descend) = sort_options(args);
    let dim = dim_opt.unwrap_or_else(|| {
        dims.as_slice()
            .iter()
            .position(|&d| d != 1)
            .map(|i| i + 1)
            .unwrap_or(1)
    });
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let len = shape[d];
    let stride: usize = shape[..d].iter().product::<usize>();
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out = vec![0.0; data.len()];
    for o in 0..outer {
        for s in 0..stride {
            let mut pairs: Vec<(Complex, usize)> = (0..len)
                .map(|k| (data[o * stride * len + k * stride + s], k))
                .collect();
            pairs.sort_by(|x, y| complex_sort_cmp(x.0, y.0, descend));
            for k in 0..len {
                out[o * stride * len + k * stride + s] = (pairs[k].1 + 1) as f64;
            }
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::new(shape),
        out,
    )))
}

fn unique_complex_values(a: &ComplexArray) -> Result<Vec<(Complex, usize)>, AdytumError> {
    let data = a.data();
    let mut pairs: Vec<(Complex, usize)> = data
        .iter()
        .copied()
        .enumerate()
        .map(|(i, v)| (v, i))
        .collect();
    pairs.sort_by(|x, y| complex_sort_cmp(x.0, y.0, false));
    let mut uniq: Vec<(Complex, usize)> = Vec::new();
    for (v, i) in pairs {
        let is_new = match uniq.last() {
            None => true,
            Some((u, _)) => !(u.re == v.re && u.im == v.im),
        };
        if is_new {
            uniq.push((v, i));
        }
    }
    Ok(uniq)
}

fn complex_unique_array(a: &ComplexArray) -> Result<Value, AdytumError> {
    let dims = a.dims().clone();
    let uniq = unique_complex_values(a)?;
    let vals: Vec<Complex> = uniq.iter().map(|x| x.0).collect();
    let d = if is_row_vector(&dims) {
        Dims::matrix(1, vals.len())
    } else {
        Dims::matrix(vals.len(), 1)
    };
    Ok(Value::Complex(ComplexArray::from_column_major(d, vals)))
}

fn complex_unique_outputs(a: &ComplexArray) -> Result<Vec<Value>, AdytumError> {
    let dims = a.dims().clone();
    let data = a.data().to_vec();
    let uniq = unique_complex_values(a)?;
    let vals: Vec<Complex> = uniq.iter().map(|x| x.0).collect();
    let d = if is_row_vector(&dims) {
        Dims::matrix(1, vals.len())
    } else {
        Dims::matrix(vals.len(), 1)
    };
    let c = Value::Complex(ComplexArray::from_column_major(d, vals));
    let ia: Vec<f64> = uniq.iter().map(|x| (x.1 + 1) as f64).collect();
    let ia_val = Value::Double(NumericArray::from_column_major(
        if is_row_vector(&dims) {
            Dims::matrix(1, ia.len())
        } else {
            Dims::matrix(ia.len(), 1)
        },
        ia,
    ));
    let mut ic = vec![0.0; data.len()];
    for (j, v) in data.iter().enumerate() {
        for (k, (u, _)) in uniq.iter().enumerate() {
            if u.re == v.re && u.im == v.im {
                ic[j] = (k + 1) as f64;
                break;
            }
        }
    }
    let ic_val = Value::Double(NumericArray::from_column_major(
        Dims::new(dims.as_slice().to_vec()),
        ic,
    ));
    Ok(vec![c, ia_val, ic_val])
}

/// Builtin `sort`: ascending/descending along a dimension (`sort(X)`,
/// `sort(X,'descend')`, `sort(X,dim)`; NaN last in both directions).
pub fn sort(args: &[Value]) -> R {
    if let Some(Value::Struct(st)) = args.first() {
        if is_datetime_like(st) {
            let (_, descend) = sort_options(args);
            return sort_datetime_struct(st, descend);
        }
    }
    if let Some(Value::Cell(c)) = args.first() {
        return sort_cellstr(c, args);
    }
    if let Some(Value::String(sa)) = args.first() {
        let dims = sa.dims().clone();
        let texts = sa.data().to_vec();
        return sort_items(
            &texts,
            &dims,
            args,
            |a, b| a.cmp(b),
            |d, data| Value::String(StringArray::from_column_major(d, data)),
        );
    }
    if let Some(Value::Complex(a)) = args.first() {
        return sort_complex_values(a, args);
    }
    if let Some(Value::Char(a)) = args.first() {
        let dims = a.dims().clone();
        let chars = a.data().to_vec();
        return sort_items(
            &chars,
            &dims,
            args,
            |x, y| sort_cmp(*x as f64, *y as f64, false),
            |d, data| Value::Char(CharArray::from_column_major(d, data)),
        );
    }
    let (dims, data) = real_data(first(args)?)?;
    let (dim_opt, descend) = sort_options(args);
    let dim = dim_opt.unwrap_or_else(|| {
        dims.as_slice()
            .iter()
            .position(|&d| d != 1)
            .map(|i| i + 1)
            .unwrap_or(1)
    });
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let len = shape[d];
    if len <= 1 {
        return Ok(Value::Double(NumericArray::from_column_major(
            Dims::new(shape),
            data,
        )));
    }
    let stride: usize = shape[..d].iter().product::<usize>();
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out = vec![0.0; data.len()];
    for o in 0..outer {
        for s in 0..stride {
            let mut slice: Vec<f64> = Vec::with_capacity(len);
            for k in 0..len {
                slice.push(data[o * stride * len + k * stride + s]);
            }
            slice.sort_by(|a, b| sort_cmp(*a, *b, descend));
            for k in 0..len {
                out[o * stride * len + k * stride + s] = slice[k];
            }
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::new(shape),
        out,
    )))
}

fn sort_cellstr(c: &CellArray, args: &[Value]) -> R {
    let dims = c.dims().clone();
    let keys: Vec<String> = c.data().iter().map(cell_order_key).collect();
    let idx_val = sort_items_indices(&keys, &dims, args, |a, b| a.cmp(b))?;
    let Value::Double(idx) = idx_val else {
        unreachable!()
    };
    let out = idx
        .data()
        .iter()
        .map(|&i| c.data()[(i as usize).saturating_sub(1)].clone())
        .collect();
    Ok(Value::Cell(CellArray::from_column_major(
        idx.dims().clone(),
        out,
    )))
}

/// Index output of `sort` (`[sorted, idx] = sort(X, ...)`, 1-based).
pub fn sort_indices(args: &[Value]) -> R {
    if let Some(Value::Complex(a)) = args.first() {
        return sort_complex_indices(a, args);
    }
    if let Some(Value::String(sa)) = args.first() {
        let texts = sa.data().to_vec();
        return sort_items_indices(&texts, sa.dims(), args, |a, b| a.cmp(b));
    }
    if let Some(Value::Cell(c)) = args.first() {
        let keys: Vec<String> = c.data().iter().map(cell_order_key).collect();
        return sort_items_indices(&keys, c.dims(), args, |a, b| a.cmp(b));
    }
    let (dims, data) = real_data(first(args)?)?;
    let (dim_opt, descend) = sort_options(args);
    let dim = dim_opt.unwrap_or_else(|| {
        dims.as_slice()
            .iter()
            .position(|&d| d != 1)
            .map(|i| i + 1)
            .unwrap_or(1)
    });
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let len = shape[d];
    let stride: usize = shape[..d].iter().product::<usize>();
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out = vec![0.0; data.len()];
    for o in 0..outer {
        for s in 0..stride {
            let mut pairs: Vec<(f64, usize)> = (0..len)
                .map(|k| (data[o * stride * len + k * stride + s], k))
                .collect();
            pairs.sort_by(|a, b| sort_cmp(a.0, b.0, descend));
            for k in 0..len {
                out[o * stride * len + k * stride + s] = (pairs[k].1 + 1) as f64;
            }
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::new(shape),
        out,
    )))
}

/// Builtin `sortrows`.
pub fn sortrows(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    let rows = dims.rows();
    let cols = dims.cols();
    if rows == 0 || cols == 0 {
        return Ok(Value::Double(NumericArray::zeros(dims)));
    }
    let row_at = |r: usize| -> Vec<f64> { (0..cols).map(|c| data[r + c * rows]).collect() };
    let mut order: Vec<usize> = (0..rows).collect();
    order.sort_by(|&a, &b| {
        let ra = row_at(a);
        let rb = row_at(b);
        ra.iter()
            .zip(rb.iter())
            .map(|(x, y)| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal))
            .find(|o| o.is_ne())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut out = vec![0.0; rows * cols];
    for (new_r, &src) in order.iter().enumerate() {
        for c in 0..cols {
            out[new_r + c * rows] = data[src + c * rows];
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(dims, out)))
}

fn unique_last_flag(args: &[Value]) -> bool {
    args.iter().skip(1).any(|v| match v {
        Value::Char(a) => a.as_string().eq_ignore_ascii_case("last"),
        Value::String(a) => a
            .data()
            .first()
            .is_some_and(|s| s.eq_ignore_ascii_case("last")),
        _ => false,
    })
}

fn unique_stable_flag(args: &[Value]) -> bool {
    args.iter().skip(1).any(|v| match v {
        Value::Char(a) => a.as_string().eq_ignore_ascii_case("stable"),
        Value::String(a) => a
            .data()
            .first()
            .is_some_and(|s| s.eq_ignore_ascii_case("stable")),
        _ => false,
    })
}

fn same_api_number(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || a == b
}

/// Unique elements of a datetime struct array; returns (C, ia, ic).
fn datetime_unique_outputs(st: &adytum_core::StructArray, stable: bool) -> (Value, Value, Value) {
    let n = st.numel();
    let nf = st.nfields();
    let mut order: Vec<usize> = (0..n).collect();
    if !stable {
        order.sort_by(|&x, &y| {
            let sx = datetime_serial_at(st, x).unwrap_or(f64::NAN);
            let sy = datetime_serial_at(st, y).unwrap_or(f64::NAN);
            match (sx.is_nan(), sy.is_nan()) {
                (true, true) => std::cmp::Ordering::Equal,
                (true, false) => std::cmp::Ordering::Greater,
                (false, true) => std::cmp::Ordering::Less,
                _ => sx.partial_cmp(&sy).unwrap_or(std::cmp::Ordering::Equal),
            }
        });
    }
    let mut uniq_order: Vec<usize> = Vec::new();
    let mut uniq_serial: Vec<f64> = Vec::new();
    let mut ic = vec![0.0f64; n];
    for &idx in &order {
        let serial = datetime_serial_at(st, idx).unwrap_or(f64::NAN);
        let found = uniq_serial.iter().position(|&u| same_api_number(u, serial));
        if let Some(pos) = found {
            ic[idx] = (pos + 1) as f64;
        } else {
            let pos = uniq_order.len();
            uniq_order.push(idx);
            uniq_serial.push(serial);
            ic[idx] = (pos + 1) as f64;
        }
    }
    let k = uniq_order.len();
    let mut data = Vec::with_capacity(k * nf);
    for &idx in &uniq_order {
        data.extend_from_slice(&st.data()[idx * nf..(idx + 1) * nf]);
    }
    let dims = if st.dims().rows() == 1 && st.dims().cols() > 1 {
        Dims::matrix(1, k)
    } else {
        Dims::matrix(k, 1)
    };
    let c_val = Value::Struct(adytum_core::StructArray::from_column_major(
        dims,
        st.fields().to_vec(),
        data,
    ));
    let ia: Vec<f64> = uniq_order.iter().map(|&i| (i + 1) as f64).collect();
    let ia_val = Value::Double(NumericArray::from_column_major(
        Dims::matrix(1, ia.len()),
        ia,
    ));
    let ic_val = Value::Double(NumericArray::from_column_major(Dims::matrix(n, 1), ic));
    (c_val, ia_val, ic_val)
}
fn unique_rows_flag(args: &[Value]) -> bool {
    args.iter().skip(1).any(|v| match v {
        Value::Char(a) => a.as_string().eq_ignore_ascii_case("rows"),
        Value::String(a) => a
            .data()
            .first()
            .is_some_and(|s| s.eq_ignore_ascii_case("rows")),
        _ => false,
    })
}

fn unique_values(data: &[f64], stable: bool) -> Vec<f64> {
    if stable {
        let mut seen: Vec<f64> = Vec::new();
        for &v in data {
            if !seen.iter().any(|&u| same_number(u, v)) {
                seen.push(v);
            }
        }
        seen
    } else {
        let mut sorted = data.to_vec();
        // NaN sorts last (MATLAB/Octave), and duplicate NaNs collapse.
        sorted.sort_by(|a, b| match (a.is_nan(), b.is_nan()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Greater,
            (false, true) => std::cmp::Ordering::Less,
            _ => a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal),
        });
        sorted.dedup();
        sorted
    }
}

fn unique_rows_core(
    dims: &Dims,
    data: &[f64],
    stable: bool,
) -> (Vec<f64>, Vec<f64>, Vec<f64>, Dims) {
    let rows = dims.rows();
    let cols = dims.cols();
    let mut order: Vec<usize> = (0..rows).collect();
    if !stable {
        order.sort_by(|&a, &b| {
            for c in 0..cols {
                let x = data[a + c * rows];
                let y = data[b + c * rows];
                let o = match (x.is_nan(), y.is_nan()) {
                    (true, true) => std::cmp::Ordering::Equal,
                    (true, false) => std::cmp::Ordering::Greater,
                    (false, true) => std::cmp::Ordering::Less,
                    _ => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
                };
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
            }
            std::cmp::Ordering::Equal
        });
    }
    let mut uniq_rows: Vec<usize> = Vec::new();
    let mut ic = vec![0.0f64; rows];
    for &r in &order {
        let mut found: Option<usize> = None;
        for (k, &u) in uniq_rows.iter().enumerate() {
            let mut same = true;
            for c in 0..cols {
                let x = data[r + c * rows];
                let y = data[u + c * rows];
                if !(same_number(x, y)) {
                    same = false;
                    break;
                }
            }
            if same {
                found = Some(k);
                break;
            }
        }
        match found {
            Some(k) => ic[r] = (k + 1) as f64,
            None => {
                uniq_rows.push(r);
                ic[r] = uniq_rows.len() as f64;
            }
        }
    }
    let k = uniq_rows.len();
    let mut out = Vec::with_capacity(k * cols);
    for c in 0..cols {
        for &r in &uniq_rows {
            out.push(data[r + c * rows]);
        }
    }
    let ia: Vec<f64> = uniq_rows.iter().map(|&r| (r + 1) as f64).collect();
    (out, ia, ic, Dims::matrix(k, cols))
}

/// Keys and original elements for string arrays and cell arrays in `unique`.
fn textish_input(args: &[Value]) -> Option<(Vec<String>, Vec<Value>, bool, Dims)> {
    match args.first()? {
        Value::String(sa) => Some((
            sa.data().to_vec(),
            sa.data()
                .iter()
                .map(|s| Value::String(StringArray::scalar(s.clone())))
                .collect(),
            false,
            sa.dims().clone(),
        )),
        Value::Cell(c) => Some((
            c.data().iter().map(cell_order_key).collect(),
            c.data().to_vec(),
            true,
            c.dims().clone(),
        )),
        _ => None,
    }
}

fn unique_textish_indices(
    keys: &[String],
    stable: bool,
    last: bool,
) -> (Vec<usize>, Vec<f64>, Vec<f64>) {
    let mut pairs: Vec<(String, usize)> = keys
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, s)| (s, i))
        .collect();
    if !stable {
        pairs.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    }
    let mut uniq: Vec<(String, usize)> = Vec::new();
    for pair in pairs {
        if !uniq.iter().any(|u| u.0 == pair.0) {
            uniq.push(pair);
        }
    }
    let ia: Vec<f64> = uniq
        .iter()
        .map(|(key, idx)| {
            let pos = if last {
                keys.iter().rposition(|k| k == key).unwrap_or(*idx)
            } else {
                *idx
            };
            (pos + 1) as f64
        })
        .collect();
    let mut ic = vec![0.0; keys.len()];
    for (j, key) in keys.iter().enumerate() {
        if let Some(k) = uniq.iter().position(|u| &u.0 == key) {
            ic[j] = (k + 1) as f64;
        }
    }
    let positions: Vec<usize> = uniq.into_iter().map(|(_, i)| i).collect();
    (positions, ia, ic)
}

fn textish_value(positions: &[usize], items: &[Value], is_cell: bool, row_in: bool) -> Value {
    let n = positions.len();
    let dims = if row_in {
        Dims::matrix(1, n)
    } else {
        Dims::matrix(n, 1)
    };
    let out: Vec<Value> = positions.iter().map(|&i| items[i].clone()).collect();
    if is_cell {
        Value::Cell(CellArray::from_column_major(dims, out))
    } else {
        Value::String(StringArray::from_column_major(
            dims,
            out.iter()
                .map(|v| match v {
                    Value::String(sa) => sa.data().first().cloned().unwrap_or_default(),
                    _ => String::new(),
                })
                .collect(),
        ))
    }
}

/// Builtin `unique`: sorted unique elements (supports datetime arrays).
pub fn unique(args: &[Value]) -> R {
    if let Some(Value::Complex(a)) = args.first() {
        return complex_unique_array(a);
    }
    if let Some((keys, items, is_cell, dims)) = textish_input(args) {
        let (positions, _, _) = unique_textish_indices(&keys, unique_stable_flag(args), false);
        return Ok(textish_value(
            &positions,
            &items,
            is_cell,
            is_row_vector(&dims),
        ));
    }
    if let Some(Value::Struct(st)) = args.first() {
        if is_datetime_like(st) {
            let stable = unique_stable_flag(args);
            let (c, _, _) = datetime_unique_outputs(st, stable);
            return Ok(c);
        }
    }
    if unique_rows_flag(args) {
        let (dims, data) = real_data(first(args)?)?;
        let (out, _, _, out_dims) = unique_rows_core(&dims, &data, unique_stable_flag(args));
        return Ok(Value::Double(NumericArray::from_column_major(
            out_dims, out,
        )));
    }
    if let Some(Value::Char(a)) = args.first() {
        let dims = a.dims().clone();
        let data: Vec<f64> = a.data().iter().map(|&u| u as f64).collect();
        let sorted = unique_values(&data, unique_stable_flag(args));
        let n = sorted.len();
        let out_dims = if is_row_vector(&dims) {
            Dims::matrix(1, n)
        } else {
            Dims::matrix(n, 1)
        };
        return Ok(Value::Char(CharArray::from_column_major(
            out_dims,
            sorted.iter().map(|&x| x as u16).collect(),
        )));
    }
    let (dims, data) = real_data(first(args)?)?;
    let stable = unique_stable_flag(args);
    let sorted = unique_values(&data, stable);
    if is_row_vector(&dims) {
        Ok(row(sorted))
    } else {
        Ok(col(sorted))
    }
}

fn element_set(values: &Value) -> Result<(Vec<f64>, bool), AdytumError> {
    let (dims, data) = real_data(values)?;
    Ok((data, is_row_vector(&dims)))
}

fn same_number(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || a == b
}

/// Multi-output `unique`: returns `[C, ia, ic]`.
pub fn unique_outputs(args: &[Value]) -> Result<Vec<Value>, AdytumError> {
    if let Some(Value::Complex(a)) = args.first() {
        return complex_unique_outputs(a);
    }
    if let Some((keys, items, is_cell, dims)) = textish_input(args) {
        let row_in = is_row_vector(&dims);
        let (positions, ia, ic) =
            unique_textish_indices(&keys, unique_stable_flag(args), unique_last_flag(args));
        let out_shape = |len: usize| {
            if row_in {
                Dims::matrix(1, len)
            } else {
                Dims::matrix(len, 1)
            }
        };
        return Ok(vec![
            textish_value(&positions, &items, is_cell, row_in),
            Value::Double(NumericArray::from_column_major(out_shape(ia.len()), ia)),
            Value::Double(NumericArray::from_column_major(out_shape(ic.len()), ic)),
        ]);
    }
    if let Some(Value::Struct(st)) = args.first() {
        if is_datetime_like(st) {
            let stable = unique_stable_flag(args);
            let (c, ia, ic) = datetime_unique_outputs(st, stable);
            return Ok(vec![c, ia, ic]);
        }
    }
    let stable = unique_stable_flag(args);
    if unique_rows_flag(args) {
        let (dims, data) = real_data(first(args)?)?;
        let (out, ia, ic, out_dims) = unique_rows_core(&dims, &data, stable);
        let k = out_dims.rows();
        return Ok(vec![
            Value::Double(NumericArray::from_column_major(out_dims, out)),
            Value::Double(NumericArray::from_column_major(Dims::matrix(k, 1), ia)),
            Value::Double(NumericArray::from_column_major(
                Dims::matrix(dims.rows(), 1),
                ic,
            )),
        ]);
    }
    let is_char = matches!(args.first(), Some(Value::Char(_)));
    let (dims, data) = if let Some(Value::Char(a)) = args.first() {
        (
            a.dims().clone(),
            a.data().iter().map(|&u| u as f64).collect(),
        )
    } else {
        real_data(first(args)?)?
    };
    let mut pairs: Vec<(f64, usize)> = data
        .iter()
        .copied()
        .enumerate()
        .map(|(i, v)| (v, i))
        .collect();
    if !stable {
        pairs.sort_by(|a, b| sort_cmp(a.0, b.0, false));
    }
    let mut uniq: Vec<(f64, usize)> = Vec::new();
    for &(v, i) in &pairs {
        if !uniq.iter().any(|&(u, _)| same_number(u, v)) {
            uniq.push((v, i));
        }
    }
    let c_vals: Vec<f64> = uniq.iter().map(|p| p.0).collect();
    let last = unique_last_flag(args);
    let ia: Vec<f64> = uniq
        .iter()
        .map(|p| {
            if last {
                // 'last': index of the final occurrence of the value.
                let k = data
                    .iter()
                    .rposition(|&v| same_number(v, p.0))
                    .unwrap_or(p.1);
                (k + 1) as f64
            } else {
                (p.1 + 1) as f64
            }
        })
        .collect();
    let mut ic = vec![0.0; data.len()];
    for (j, &v) in data.iter().enumerate() {
        for (k, &(u, _)) in uniq.iter().enumerate() {
            if same_number(u, v) {
                ic[j] = (k + 1) as f64;
                break;
            }
        }
    }
    let n = c_vals.len();
    let row_in = is_row_vector(&dims);
    let c_val = if is_char {
        let cdims = if row_in {
            Dims::matrix(1, n)
        } else {
            Dims::matrix(n, 1)
        };
        Value::Char(CharArray::from_column_major(
            cdims,
            c_vals.iter().map(|&x| x as u16).collect(),
        ))
    } else if row_in {
        Value::Double(NumericArray::from_column_major(Dims::matrix(1, n), c_vals))
    } else {
        Value::Double(NumericArray::from_column_major(Dims::matrix(n, 1), c_vals))
    };
    let out_shape = |len: usize| {
        if row_in {
            Dims::matrix(1, len)
        } else {
            Dims::matrix(len, 1)
        }
    };
    let ia_val = Value::Double(NumericArray::from_column_major(out_shape(ia.len()), ia));
    let ic_val = Value::Double(NumericArray::from_column_major(out_shape(ic.len()), ic));
    Ok(vec![c_val, ia_val, ic_val])
}

/// Whether the call carries a `'rows'` option flag (case-insensitive).
pub fn rows_flag(args: &[Value]) -> bool {
    args.iter().skip(1).any(|v| match v {
        Value::Char(a) => a.as_string().eq_ignore_ascii_case("rows"),
        Value::String(a) => a
            .data()
            .first()
            .is_some_and(|s| s.eq_ignore_ascii_case("rows")),
        _ => false,
    })
}

/// Multi-output `ismember`: returns `[tf, loc]`.
/// Text list from char/string/cellstr (for set operations on text).
fn text_set_items(v: &Value) -> Option<(Dims, Vec<String>)> {
    match v {
        Value::Cell(c) => {
            let mut out = Vec::with_capacity(c.numel());
            for item in c.data() {
                match item {
                    Value::Char(ch) => out.push(ch.as_string()),
                    Value::String(sa) => out.push(sa.data().first().cloned().unwrap_or_default()),
                    _ => return None,
                }
            }
            Some((c.dims().clone(), out))
        }
        Value::String(sa) => Some((sa.dims().clone(), sa.data().to_vec())),
        Value::Char(a) => Some((Dims::scalar(), vec![a.as_string()])),
        _ => None,
    }
}

/// Builtin `ismember` with `[tf, loc]` outputs (text sets supported).
pub fn ismember_outputs(args: &[Value]) -> Result<Vec<Value>, AdytumError> {
    let a = first(args)?;
    let b = second(args)?;
    if matches!(b, Value::Cell(_) | Value::String(_)) {
        if let Some((_, list)) = text_set_items(b) {
            if let Some((dims, items)) = text_set_items(a) {
                let flags: Vec<bool> = items.iter().map(|s| list.contains(s)).collect();
                let loc: Vec<f64> = items
                    .iter()
                    .map(|s| {
                        list.iter()
                            .position(|x| x == s)
                            .map(|k| (k + 1) as f64)
                            .unwrap_or(0.0)
                    })
                    .collect();
                return Ok(vec![
                    Value::Logical(LogicalArray::from_column_major(dims.clone(), flags)),
                    Value::Double(NumericArray::from_column_major(dims, loc)),
                ]);
            }
        }
    }
    if rows_flag(args) {
        let (da_dims, da) = real_data(a)?;
        let (db_dims, db) = real_data(b)?;
        let ca = da_dims.cols();
        let ra = da_dims.rows();
        let rb = db_dims.rows();
        let mut flags = vec![false; ra];
        let mut loc = vec![0.0; ra];
        for r in 0..ra {
            for r2 in 0..rb {
                let mut same = true;
                for c in 0..ca {
                    if !same_number(da[r + c * ra], db[r2 + c * rb]) {
                        same = false;
                        break;
                    }
                }
                if same {
                    flags[r] = true;
                    loc[r] = (r2 + 1) as f64;
                    break;
                }
            }
        }
        return Ok(vec![
            Value::Logical(LogicalArray::from_column_major(Dims::matrix(ra, 1), flags)),
            Value::Double(NumericArray::from_column_major(Dims::matrix(ra, 1), loc)),
        ]);
    }
    let (dims, da) = real_data(a)?;
    let (db, _) = element_set(b)?;
    let flags: Vec<bool> = da
        .iter()
        .map(|&x| db.iter().any(|&y| same_number(x, y)))
        .collect();
    let loc: Vec<f64> = da
        .iter()
        .map(|&x| {
            db.iter()
                .position(|&y| same_number(x, y))
                .map(|k| (k + 1) as f64)
                .unwrap_or(0.0)
        })
        .collect();
    Ok(vec![
        Value::Logical(LogicalArray::from_column_major(dims.clone(), flags)),
        Value::Double(NumericArray::from_column_major(dims, loc)),
    ])
}

/// Builtin `ismember`.
pub fn ismember(args: &[Value]) -> R {
    let a = first(args)?;
    let b = second(args)?;
    if matches!(b, Value::Cell(_) | Value::String(_)) {
        if let Some((_, list)) = text_set_items(b) {
            if let Some((dims, items)) = text_set_items(a) {
                let flags: Vec<bool> = items.iter().map(|s| list.contains(s)).collect();
                return Ok(Value::Logical(LogicalArray::from_column_major(dims, flags)));
            }
        }
    }
    if rows_flag(args) {
        let (da_dims, da) = real_data(a)?;
        let (db_dims, db) = real_data(b)?;
        let ca = da_dims.cols();
        let ra = da_dims.rows();
        let rb = db_dims.rows();
        let mut flags = vec![false; ra];
        for r in 0..ra {
            for r2 in 0..rb {
                let mut same = true;
                for c in 0..ca {
                    if !same_number(da[r + c * ra], db[r2 + c * rb]) {
                        same = false;
                        break;
                    }
                }
                if same {
                    flags[r] = true;
                    break;
                }
            }
        }
        return Ok(Value::Logical(LogicalArray::from_column_major(
            Dims::matrix(ra, 1),
            flags,
        )));
    }
    let (dims, da) = real_data(a)?;
    let (db, _) = element_set(b)?;
    let flags: Vec<bool> = da.iter().map(|&x| db.contains(&x)).collect();
    Ok(Value::Logical(LogicalArray::from_column_major(dims, flags)))
}

fn text_set_result(items: Vec<String>, want_cell: bool) -> Value {
    let n = items.len();
    let dims = Dims::matrix(n, 1);
    if want_cell {
        Value::Cell(CellArray::from_column_major(
            dims,
            items
                .into_iter()
                .map(|t| Value::Char(CharArray::row(&t)))
                .collect(),
        ))
    } else {
        Value::String(adytum_core::StringArray::from_column_major(dims, items))
    }
}

fn set_text_pair(args: &[Value]) -> Option<(Vec<String>, Vec<String>, bool)> {
    let a = args.first()?;
    let b = args.get(1)?;
    let a_text = matches!(a, Value::Cell(_) | Value::String(_));
    let b_text = matches!(b, Value::Cell(_) | Value::String(_));
    if !a_text && !b_text {
        return None;
    }
    let (_, va) = text_set_items(a)?;
    let (_, vb) = text_set_items(b)?;
    let want_cell = matches!(a, Value::Cell(_)) || matches!(b, Value::Cell(_));
    Some((va, vb, want_cell))
}

/// Builtin `setdiff`.
pub fn setdiff(args: &[Value]) -> R {
    let a = first(args)?;
    let b = second(args)?;
    if let Some((va, vb, want_cell)) = set_text_pair(args) {
        let mut out: Vec<String> = va.into_iter().filter(|x| !vb.contains(x)).collect();
        out.sort();
        out.dedup();
        return Ok(text_set_result(out, want_cell));
    }
    let (da, _) = element_set(a)?;
    let (db, _) = element_set(b)?;
    let mut out: Vec<f64> = da.iter().filter(|&x| !db.contains(x)).copied().collect();
    out.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    out.dedup();
    Ok(row(out))
}

/// Builtin `union`.
pub fn union(args: &[Value]) -> R {
    let a = first(args)?;
    let b = second(args)?;
    if let Some((va, vb, want_cell)) = set_text_pair(args) {
        let mut out: Vec<String> = va.into_iter().chain(vb).collect();
        out.sort();
        out.dedup();
        return Ok(text_set_result(out, want_cell));
    }
    let (da, _) = element_set(a)?;
    let (db, _) = element_set(b)?;
    let mut out: Vec<f64> = da.iter().chain(db.iter()).copied().collect();
    out.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    out.dedup();
    Ok(row(out))
}

/// Multi-output `intersect` (rows mode): returns `[C, ia, ib]`.
pub fn intersect_outputs(args: &[Value]) -> Result<Vec<Value>, AdytumError> {
    if !rows_flag(args) {
        // fallback: delegate single? just empty
        let c = intersect(args)?;
        return Ok(vec![c]);
    }
    let (ad, da) = real_data(first(args)?)?;
    let (bd, db) = real_data(second(args)?)?;
    let ca = ad.cols();
    let ra = ad.rows();
    let rb = bd.rows();
    // collect matching unique rows
    let mut matches: Vec<(usize, usize)> = Vec::new(); // (rowA, rowB)
    let mut seen_rows: Vec<Vec<f64>> = Vec::new();
    for r in 0..ra {
        let rowa: Vec<f64> = (0..ca).map(|c| da[r + c * ra]).collect();
        // find in B
        let mut found_b = None;
        for r2 in 0..rb {
            let mut same = true;
            for c in 0..ca {
                if !same_number(da[r + c * ra], db[r2 + c * rb]) {
                    same = false;
                    break;
                }
            }
            if same {
                found_b = Some(r2);
                break;
            }
        }
        if let Some(r2) = found_b {
            if !seen_rows.iter().any(|v| v == &rowa) {
                seen_rows.push(rowa);
                matches.push((r, r2));
            }
        }
    }
    // sort by row values
    let mut order: Vec<usize> = (0..matches.len()).collect();
    order.sort_by(|&i, &j| {
        let ra_i = matches[i].0;
        let ra_j = matches[j].0;
        for c in 0..ca {
            let x = da[ra_i + c * ra];
            let y = da[ra_j + c * ra];
            let o = match (x.is_nan(), y.is_nan()) {
                (true, true) => std::cmp::Ordering::Equal,
                (true, false) => std::cmp::Ordering::Greater,
                (false, true) => std::cmp::Ordering::Less,
                _ => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
            };
            if o != std::cmp::Ordering::Equal {
                return o;
            }
        }
        std::cmp::Ordering::Equal
    });
    let k = order.len();
    let mut out = vec![0.0; k * ca];
    let mut ia = vec![0.0; k];
    let mut ib = vec![0.0; k];
    for (idx, &oi) in order.iter().enumerate() {
        let (r, r2) = matches[oi];
        for c in 0..ca {
            out[idx + c * k] = da[r + c * ra];
        }
        ia[idx] = (r + 1) as f64;
        ib[idx] = (r2 + 1) as f64;
    }
    Ok(vec![
        Value::Double(NumericArray::from_column_major(Dims::matrix(k, ca), out)),
        Value::Double(NumericArray::from_column_major(Dims::matrix(k, 1), ia)),
        Value::Double(NumericArray::from_column_major(Dims::matrix(k, 1), ib)),
    ])
}

/// Builtin `intersect`.
pub fn intersect(args: &[Value]) -> R {
    let a = first(args)?;
    let b = second(args)?;
    if let Some((va, vb, want_cell)) = set_text_pair(args) {
        let mut out: Vec<String> = va.into_iter().filter(|x| vb.contains(x)).collect();
        out.sort();
        out.dedup();
        return Ok(text_set_result(out, want_cell));
    }
    let (da, _) = element_set(a)?;
    let (db, _) = element_set(b)?;
    let mut out: Vec<f64> = da.iter().filter(|x| db.contains(x)).copied().collect();
    out.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    out.dedup();
    Ok(row(out))
}

// ---------------------------------------------------------------------------
// Number theory and extra math
// ---------------------------------------------------------------------------

/// Builtin `factorial`.
pub fn factorial(args: &[Value]) -> R {
    let value = first(args)?;
    let compute = |n: f64| -> f64 {
        if n < 0.0 || n.fract() != 0.0 {
            return f64::NAN;
        }
        if n > 170.0 {
            return f64::INFINITY;
        }
        let mut acc = 1.0f64;
        let mut k = 2.0f64;
        while k <= n {
            acc *= k;
            k += 1.0;
        }
        acc
    };
    let (dims, data) = real_data(value)?;
    let out: Vec<f64> = data.iter().map(|&x| compute(x)).collect();
    Ok(Value::Double(NumericArray::from_column_major(dims, out)))
}

/// Builtin `nchoosek`.
pub fn nchoosek(args: &[Value]) -> R {
    let first_arg = first(args)?;
    let k = int_of(second(args)?, "nchoosek")?;
    // Vector input: all k-element combinations as rows.
    if let Value::Double(arr) = first_arg {
        if arr.numel() > 1 {
            let n = arr.numel();
            if k > n {
                return Ok(Value::Double(NumericArray::zeros(Dims::matrix(0, k))));
            }
            if k == 0 {
                return Ok(Value::Double(NumericArray::zeros(Dims::matrix(1, 0))));
            }
            let data = arr.data();
            let mut combos: Vec<Vec<usize>> = Vec::new();
            let mut cur: Vec<usize> = Vec::with_capacity(k);
            fn rec(
                start: usize,
                n: usize,
                k: usize,
                cur: &mut Vec<usize>,
                out: &mut Vec<Vec<usize>>,
            ) {
                if cur.len() == k {
                    out.push(cur.clone());
                    return;
                }
                let need = k - cur.len();
                for i in start..=(n - need) {
                    cur.push(i);
                    rec(i + 1, n, k, cur, out);
                    cur.pop();
                }
            }
            rec(0, n, k, &mut cur, &mut combos);
            let rows = combos.len();
            let mut out = vec![0.0; rows * k];
            for (r, combo) in combos.iter().enumerate() {
                for (c, &idx) in combo.iter().enumerate() {
                    out[c * rows + r] = data[idx];
                }
            }
            return Ok(Value::Double(NumericArray::from_column_major(
                Dims::matrix(rows, k),
                out,
            )));
        }
    }
    let n = int_of(first_arg, "nchoosek")? as u64;
    let k = k as u64;
    if k > n {
        return Ok(Value::scalar(0.0));
    }
    let k = k.min(n - k);
    let mut result: u128 = 1;
    for i in 0..k {
        result = result * (n - i) as u128 / (i + 1) as u128;
    }
    Ok(Value::scalar(result as f64))
}

/// Builtin `primes`.
pub fn primes(args: &[Value]) -> R {
    let n = int_of(first(args)?, "primes")?;
    if n < 2 {
        return Ok(Value::Double(NumericArray::zeros(Dims::matrix(1, 0))));
    }
    let mut sieve = vec![true; n + 1];
    sieve[0] = false;
    sieve[1] = false;
    let mut p = 2usize;
    while p * p <= n {
        if sieve[p] {
            (p * p..=n).step_by(p).for_each(|i| sieve[i] = false);
        }
        p += 1;
    }
    let out: Vec<f64> = sieve
        .iter()
        .enumerate()
        .filter(|(_, b)| **b)
        .map(|(i, _)| i as f64)
        .collect();
    Ok(row(out))
}

/// Builtin `isprime`.
pub fn isprime(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    let check = |x: f64| -> bool {
        if x < 2.0 || x.fract() != 0.0 || x > u32::MAX as f64 {
            return false;
        }
        let n = x as u64;
        if n < 2 {
            return false;
        }
        if n % 2 == 0 {
            return n == 2;
        }
        let mut i = 3u64;
        while i * i <= n {
            if n % i == 0 {
                return false;
            }
            i += 2;
        }
        true
    };
    let out: Vec<bool> = data.iter().map(|&x| check(x)).collect();
    Ok(Value::Logical(LogicalArray::from_column_major(dims, out)))
}

/// Builtin `gcd` (elementwise with scalar expansion).
pub fn gcd(args: &[Value]) -> R {
    let a = first(args)?;
    let b = second(args)?;
    let (da, va) = real_data(a)?;
    let (db, vb) = real_data(b)?;
    let res = broadcast_shape(&da, &db)?;
    let n = res.numel();
    let g = |x: f64, y: f64| -> f64 {
        let (mut a, mut b) = (x.abs(), y.abs());
        while b > 0.0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let x = va[bcast_index(i, &res, &da)];
        let y = vb[bcast_index(i, &res, &db)];
        out.push(g(x, y));
    }
    Ok(Value::Double(NumericArray::from_column_major(res, out)))
}

/// Builtin `lcm` (elementwise with scalar expansion).
pub fn lcm(args: &[Value]) -> R {
    let a = first(args)?;
    let b = second(args)?;
    let (da, va) = real_data(a)?;
    let (db, vb) = real_data(b)?;
    let res = broadcast_shape(&da, &db)?;
    let n = res.numel();
    let g = |x: f64, y: f64| -> f64 {
        let (mut a, mut b) = (x.abs(), y.abs());
        while b > 0.0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let x = va[bcast_index(i, &res, &da)];
        let y = vb[bcast_index(i, &res, &db)];
        let d = g(x, y);
        out.push(if d == 0.0 { 0.0 } else { x.abs() / d * y.abs() });
    }
    Ok(Value::Double(NumericArray::from_column_major(res, out)))
}

/// Extra unary real math: `asin acos atan sinh cosh tanh hypot` (hypot is
/// binary and dispatched separately).
pub fn real_math(name: &str, args: &[Value]) -> R {
    let f: fn(f64) -> f64 = match name {
        "asin" => f64::asin,
        "acos" => f64::acos,
        "atan" => f64::atan,
        "sinh" => f64::sinh,
        "cosh" => f64::cosh,
        "tanh" => f64::tanh,
        _ => return Err(rt_error("Adytum:UndefinedFunction", format!("'{name}'"))),
    };
    let (dims, data) = real_data(first(args)?)?;
    let out: Vec<f64> = data.iter().map(|&x| f(x)).collect();
    Ok(Value::Double(NumericArray::from_column_major(dims, out)))
}

/// Builtin `atan2`.
pub fn atan2(args: &[Value]) -> R {
    let (da, va) = real_data(first(args)?)?;
    let (_, vb) = real_data(second(args)?)?;
    let out = va
        .iter()
        .zip(vb.iter())
        .map(|(&y, &x)| y.atan2(x))
        .collect();
    Ok(Value::Double(NumericArray::from_column_major(da, out)))
}

/// Builtin `hypot`.
pub fn hypot(args: &[Value]) -> R {
    let (da, va) = real_data(first(args)?)?;
    let (_, vb) = real_data(second(args)?)?;
    let out = va
        .iter()
        .zip(vb.iter())
        .map(|(&a, &b)| a.hypot(b))
        .collect();
    Ok(Value::Double(NumericArray::from_column_major(da, out)))
}

/// Builtin `power`.
pub fn power(args: &[Value]) -> R {
    let (da, va) = real_data(first(args)?)?;
    let (_, vb) = real_data(second(args)?)?;
    let out = va.iter().zip(vb.iter()).map(|(&a, &b)| a.powf(b)).collect();
    Ok(Value::Double(NumericArray::from_column_major(da, out)))
}

// ---------------------------------------------------------------------------
// Shape manipulation
// ---------------------------------------------------------------------------

fn cat_typed(
    out_shape: Vec<usize>,
    out: Vec<f64>,
    all_logical: bool,
    any_char: bool,
    int_kind: Option<adytum_core::IntKind>,
    any_single: bool,
) -> Value {
    let dims = Dims::new(out_shape);
    if all_logical {
        Value::Logical(LogicalArray::from_column_major(
            dims,
            out.iter().map(|&x| x != 0.0).collect(),
        ))
    } else if any_char {
        Value::Char(CharArray::from_column_major(
            dims,
            out.iter().map(|&x| x.clamp(0.0, 65535.0) as u16).collect(),
        ))
    } else if let Some(kind) = int_kind {
        Value::Int(adytum_core::IntArray::from_column_major_saturating(
            kind,
            dims,
            out.iter().map(|&x| x.round() as i64).collect(),
        ))
    } else if any_single {
        Value::Single(adytum_core::SingleArray::from_column_major(
            dims,
            out.iter().map(|&x| x as f32).collect(),
        ))
    } else {
        Value::Double(NumericArray::from_column_major(dims, out))
    }
}

fn cat_along(dim: usize, args: &[Value]) -> R {
    let dim = dim.max(1);
    let all_logical = !args.is_empty() && args.iter().all(|v| matches!(v, Value::Logical(_)));
    let any_char = args.iter().any(|v| matches!(v, Value::Char(_)));
    let int_kind = args.iter().find_map(|v| match v {
        Value::Int(a) => Some(a.kind()),
        _ => None,
    });
    let any_single = args.iter().any(|v| matches!(v, Value::Single(_)));
    let arrays: Vec<(Dims, Vec<f64>)> = args.iter().map(real_data).collect::<Result<_, _>>()?;
    if arrays.is_empty() {
        return Ok(Value::empty_double());
    }
    // Number of dimensions of the result: at least 2, the requested dim, and
    // any trailing dimension present in an input (e.g. 3-D arrays under
    // cat(1,...)/cat(2,...)).
    let nd = arrays
        .iter()
        .map(|(d, _)| d.ndims())
        .max()
        .unwrap_or(2)
        .max(dim)
        .max(2);
    let mut out_shape = vec![1usize; nd];
    let mut dim_total = 0usize;
    let mut any_nonempty = false;
    for (d, _) in &arrays {
        if d.numel() > 0 {
            any_nonempty = true;
        }
        let ds = d.as_slice();
        for k in 0..nd {
            let v = ds.get(k).copied().unwrap_or(1);
            if k == dim - 1 {
                dim_total += v;
            } else if v > out_shape[k] {
                out_shape[k] = v;
            }
        }
    }
    out_shape[dim - 1] = dim_total;
    // All non-concatenated dimensions must match across non-empty inputs.
    for (d, _) in &arrays {
        if d.numel() == 0 {
            continue;
        }
        let ds = d.as_slice();
        for k in 0..nd {
            if k == dim - 1 {
                continue;
            }
            let v = ds.get(k).copied().unwrap_or(1);
            if v != out_shape[k] {
                return Err(rt_error(
                    "Adytum:DimensionsMismatch",
                    format!(
                        "cat: dimension {} of input is {}, expected {}",
                        k + 1,
                        v,
                        out_shape[k]
                    ),
                ));
            }
        }
    }
    if !any_nonempty {
        let total: usize = out_shape.iter().product();
        return Ok(cat_typed(
            out_shape,
            vec![0.0; total],
            all_logical,
            any_char,
            int_kind,
            any_single,
        ));
    }
    let total: usize = out_shape.iter().product();
    let mut out = vec![0.0; total];
    let mut offset = 0usize;
    for (d, data) in &arrays {
        let ds = d.as_slice();
        let dim_len = ds.get(dim - 1).copied().unwrap_or(1);
        if d.numel() > 0 {
            for (lin, &val) in data.iter().enumerate() {
                let mut rem = lin;
                let mut dst = 0usize;
                let mut stride_out = 1usize;
                for k in 0..nd {
                    let len = ds.get(k).copied().unwrap_or(1);
                    let idx = rem % len;
                    rem /= len;
                    let dst_idx = if k == dim - 1 { idx + offset } else { idx };
                    dst += dst_idx * stride_out;
                    stride_out *= out_shape[k];
                }
                if dst < out.len() {
                    out[dst] = val;
                }
            }
        }
        offset += dim_len;
    }
    Ok(cat_typed(
        out_shape,
        out,
        all_logical,
        any_char,
        int_kind,
        any_single,
    ))
}

/// Builtin `cat`.
pub fn cat(args: &[Value]) -> R {
    let dim = int_of(first(args)?, "cat")?;
    cat_along(dim, &args[1..])
}

/// Builtin `horzcat_fn`.
pub fn horzcat_fn(args: &[Value]) -> R {
    cat_along(2, args)
}

/// Builtin `vertcat_fn`.
pub fn vertcat_fn(args: &[Value]) -> R {
    cat_along(1, args)
}

fn reorder_value(value: &Value, out_dims: Dims, src: &[usize]) -> R {
    match value {
        Value::Double(a) => Ok(Value::Double(NumericArray::from_column_major(
            out_dims,
            src.iter().map(|&i| a.data()[i]).collect(),
        ))),
        Value::Single(a) => Ok(Value::Single(adytum_core::SingleArray::from_column_major(
            out_dims,
            src.iter().map(|&i| a.data()[i]).collect(),
        ))),
        Value::Int(a) => Ok(Value::Int(
            adytum_core::IntArray::from_column_major_saturating(
                a.kind(),
                out_dims,
                src.iter().map(|&i| a.data()[i]).collect(),
            ),
        )),
        Value::Logical(a) => Ok(Value::Logical(LogicalArray::from_column_major(
            out_dims,
            src.iter().map(|&i| a.data()[i]).collect(),
        ))),
        Value::Char(a) => Ok(Value::Char(CharArray::from_column_major(
            out_dims,
            src.iter().map(|&i| a.data()[i]).collect(),
        ))),
        Value::Complex(a) => Ok(Value::Complex(ComplexArray::from_column_major(
            out_dims,
            src.iter().map(|&i| a.data()[i]).collect(),
        ))),
        Value::Cell(c) => Ok(Value::Cell(CellArray::from_column_major(
            out_dims,
            src.iter().map(|&i| c.data()[i].clone()).collect(),
        ))),
        other => Err(rt_error(
            "Adytum:InvalidArgument",
            format!("flip/circshift: unsupported {} input", other.class_name()),
        )),
    }
}

fn flip_axis(value: &Value, axis: usize) -> R {
    let dims = value.dims();
    let rows = dims.rows();
    let cols = dims.cols();
    let mut src = Vec::with_capacity(rows * cols);
    for c in 0..cols {
        for r in 0..rows {
            let sr = if axis == 1 { rows - 1 - r } else { r };
            let sc = if axis == 2 { cols - 1 - c } else { c };
            src.push(sr + sc * rows);
        }
    }
    reorder_value(value, dims, &src)
}

/// Builtin `flipud`.
pub fn flipud(args: &[Value]) -> R {
    flip_axis(first(args)?, 1)
}

/// Builtin `fliplr`.
pub fn fliplr(args: &[Value]) -> R {
    flip_axis(first(args)?, 2)
}

/// Builtin `flip`.
pub fn flip(args: &[Value]) -> R {
    let value = first(args)?;
    let dim = match args.get(1) {
        Some(d) => int_of(d, "flip")?,
        None => {
            let dims = value.dims();
            if is_row_vector(&dims) { 2 } else { 1 }
        }
    };
    if dim == 1 { flipud(args) } else { fliplr(args) }
}

/// Builtin `rot90`.
pub fn rot90(args: &[Value]) -> R {
    let value = first(args)?;
    let k = match args.get(1) {
        Some(v) => int_of(v, "rot90")? as i64,
        None => 1,
    };
    let mut current = value.clone();
    let turns = ((k % 4) + 4) % 4;
    for _ in 0..turns {
        // rot90 = flipud(transpose(A))
        let t = transpose_double(&current)?;
        current = flipud(std::slice::from_ref(&t))?;
    }
    Ok(current)
}

fn transpose_double(value: &Value) -> R {
    if let Value::Char(a) = value {
        let dims = a.dims().clone();
        let rows = dims.rows();
        let cols = dims.cols();
        let data = a.data();
        let mut out = vec![0u16; data.len()];
        for c in 0..cols {
            for r in 0..rows {
                out[c + r * cols] = data[r + c * rows];
            }
        }
        return Ok(Value::Char(CharArray::from_column_major(
            Dims::matrix(cols, rows),
            out,
        )));
    }
    let (dims, data) = real_data(value)?;
    let rows = dims.rows();
    let cols = dims.cols();
    let mut out = vec![0.0; data.len()];
    for c in 0..cols {
        for r in 0..rows {
            out[c + r * cols] = data[r + c * rows];
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::matrix(cols, rows),
        out,
    )))
}

/// Builtin `circshift`.
pub fn circshift(args: &[Value]) -> R {
    let value = first(args)?;
    let dims = value.dims();
    let rows = dims.rows();
    let cols = dims.cols();
    let shift = second(args)?.as_f64().unwrap_or(0.0) as i64;
    let mut src = Vec::with_capacity(rows * cols);
    if rows == 1 {
        let n = cols as i64;
        if n == 0 {
            return reorder_value(value, dims, &[]);
        }
        let s = ((shift % n) + n) % n;
        for c in 0..cols {
            let sc = ((c as i64 - s).rem_euclid(n)) as usize;
            src.push(sc);
        }
    } else {
        let n = rows as i64;
        if n == 0 {
            return reorder_value(value, dims, &[]);
        }
        let s = ((shift % n) + n) % n;
        for c in 0..cols {
            for r in 0..rows {
                let sr = ((r as i64 - s).rem_euclid(n)) as usize;
                src.push(sr + c * rows);
            }
        }
    }
    reorder_value(value, dims, &src)
}

/// Builtin `permute`.
pub fn permute(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    let order: Vec<usize> = match args.get(1) {
        Some(Value::Double(a)) => a.data().iter().map(|&x| x as usize).collect(),
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "permute needs an order vector",
            ));
        }
    };
    let shape0: Vec<usize> = dims.as_slice().to_vec();
    let n = shape0.len().max(order.len()).max(2);
    let mut shape = shape0.clone();
    shape.resize(n, 1);
    if order.len() < n || order.len() != n {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "permute: order must be a permutation of 1:ndims(A)",
        ));
    }
    let mut seen = vec![false; n];
    for &o in &order {
        if o < 1 || o > n || seen[o - 1] {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "permute: order must be a permutation of 1:ndims(A)",
            ));
        }
        seen[o - 1] = true;
    }
    let mut old_stride = vec![1usize; n];
    for k in 1..n {
        old_stride[k] = old_stride[k - 1] * shape[k - 1];
    }
    let mut new_shape = vec![1usize; n];
    for k in 0..n {
        new_shape[k] = shape[order[k] - 1];
    }
    let mut new_stride = vec![1usize; n];
    for k in 1..n {
        new_stride[k] = new_stride[k - 1] * new_shape[k - 1];
    }
    let total = shape.iter().product::<usize>();
    let mut out = vec![0.0f64; total];
    for idx in 0..total {
        let mut rem = idx;
        let mut new_idx = 0usize;
        for k in 0..n {
            let c = rem % shape[k];
            rem /= shape[k];
            // old dim k maps to new dimension position where order[pos]-1 == k
            let pos = order.iter().position(|&o| o == k + 1).unwrap();
            new_idx += c * new_stride[pos];
        }
        out[new_idx] = data[idx];
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::new(new_shape),
        out,
    )))
}

/// Builtin `ipermute`.
pub fn ipermute(args: &[Value]) -> R {
    let order: Vec<f64> = match args.get(1) {
        Some(Value::Double(a)) => a.data().to_vec(),
        _ => {
            return Err(rt_error(
                "Adytum::InvalidArgument",
                "ipermute needs an order vector",
            ));
        }
    };
    let n = order.len();
    let mut inv = vec![0.0; n];
    for (i, &o) in order.iter().enumerate() {
        let oi = o as usize;
        if oi < 1 || oi > n {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "ipermute: invalid order",
            ));
        }
        inv[oi - 1] = (i + 1) as f64;
    }
    let inv_val = Value::Double(NumericArray::from_column_major(Dims::matrix(1, n), inv));
    permute(&[first(args)?.clone(), inv_val])
}

/// Builtin `squeeze`.
pub fn squeeze(args: &[Value]) -> R {
    let value = first(args)?;
    let dims = value.dims();
    if dims.ndims() <= 2 {
        return Ok(value.clone());
    }
    let mut kept: Vec<usize> = dims
        .as_slice()
        .iter()
        .copied()
        .filter(|&d| d != 1)
        .collect();
    if kept.is_empty() {
        kept = vec![1, 1];
    } else if kept.len() == 1 {
        kept.push(1);
    }
    let new_dims = Dims::new(kept);
    let (_, data) = real_data(value)?;
    Ok(Value::Double(NumericArray::from_column_major(
        new_dims, data,
    )))
}

/// Builtin `tril`.
pub fn tril(args: &[Value]) -> R {
    triangular(first(args)?, args.get(1), true)
}

/// Builtin `triu`.
pub fn triu(args: &[Value]) -> R {
    triangular(first(args)?, args.get(1), false)
}

fn triangular(value: &Value, k: Option<&Value>, lower: bool) -> R {
    let (dims, data) = real_data(value)?;
    let k = k.and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
    let rows = dims.rows();
    let cols = dims.cols();
    let mut out = vec![0.0; data.len()];
    for c in 0..cols {
        for r in 0..rows {
            let dist = r as i64 - c as i64;
            let keep = if lower { dist >= -k } else { dist <= -k };
            if keep {
                out[r + c * rows] = data[r + c * rows];
            }
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(dims, out)))
}

/// Builtin `logspace_fn`.
pub fn logspace_fn(args: &[Value]) -> R {
    let a = first(args)?
        .as_f64()
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "logspace: missing a"))?;
    let b = second(args)?
        .as_f64()
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "logspace: missing b"))?;
    let n = match args.get(2) {
        Some(v) => int_of(v, "logspace")?,
        None => 50,
    };
    if n == 0 {
        return Ok(Value::Double(NumericArray::zeros(Dims::matrix(1, 0))));
    }
    if n == 1 {
        return Ok(Value::scalar(10f64.powf(b)));
    }
    let step = (b - a) / (n as f64 - 1.0);
    let mut data: Vec<f64> = (0..n).map(|i| 10f64.powf(a + step * i as f64)).collect();
    data[n - 1] = 10f64.powf(b);
    Ok(row(data))
}

/// Builtin `meshgrid`.
pub fn meshgrid(args: &[Value], nout: usize) -> Result<Vec<Value>, AdytumError> {
    let x = real_data(first(args)?)?.1;
    let y = match args.get(1) {
        Some(v) => real_data(v)?.1,
        None => x.clone(),
    };
    let cols = x.len();
    let rows = y.len();
    if args.len() >= 3 {
        let z = real_data(&args[2])?.1;
        let pages = z.len();
        let total = rows * cols * pages;
        let mut xm = vec![0.0; total];
        let mut ym = vec![0.0; total];
        let mut zm = vec![0.0; total];
        for p in 0..pages {
            for c in 0..cols {
                for r in 0..rows {
                    let i = r + c * rows + p * rows * cols;
                    xm[i] = x[c];
                    ym[i] = y[r];
                    zm[i] = z[p];
                }
            }
        }
        let dims = Dims::new(vec![rows, cols, pages]);
        let vx = Value::Double(NumericArray::from_column_major(dims.clone(), xm));
        let vy = Value::Double(NumericArray::from_column_major(dims.clone(), ym));
        let vz = Value::Double(NumericArray::from_column_major(dims, zm));
        let mut out = vec![vx];
        if nout >= 2 {
            out.push(vy);
        }
        if nout >= 3 {
            out.push(vz);
        }
        return Ok(out);
    }
    let mut xm = vec![0.0; rows * cols];
    let mut ym = vec![0.0; rows * cols];
    for c in 0..cols {
        for r in 0..rows {
            xm[r + c * rows] = x[c];
            ym[r + c * rows] = y[r];
        }
    }
    let vx = Value::Double(NumericArray::from_column_major(
        Dims::matrix(rows, cols),
        xm,
    ));
    let vy = Value::Double(NumericArray::from_column_major(
        Dims::matrix(rows, cols),
        ym,
    ));
    if nout >= 2 {
        Ok(vec![vx, vy])
    } else {
        Ok(vec![vx])
    }
}

/// Builtin `ndgrid`.
#[allow(clippy::needless_range_loop)]
pub fn ndgrid(args: &[Value], nout: usize) -> Result<Vec<Value>, AdytumError> {
    let axes: Vec<Vec<f64>> = args
        .iter()
        .map(|v| real_data(v).map(|(_, d)| d))
        .collect::<Result<_, _>>()?;
    let count = axes.len().min(nout.max(1));
    let mut total = 1usize;
    for axis in axes.iter().take(count) {
        total *= axis.len().max(1);
    }
    // Column-major coordinates: dimension k varies with stride.
    let strides: Vec<usize> = {
        let mut s = vec![1usize; count];
        for k in 1..count {
            s[k] = s[k - 1] * axes[k - 1].len().max(1);
        }
        s
    };
    let mut grids = Vec::with_capacity(count);
    for k in 0..count {
        let mut data = vec![0.0; total];
        for i in 0..total {
            let coord = (i / strides[k]) % axes[k].len().max(1);
            data[i] = axes[k][coord];
        }
        grids.push(Value::Double(NumericArray::from_column_major(
            Dims::new(axes.iter().take(count).map(|a| a.len()).collect()),
            data,
        )));
    }
    Ok(grids)
}

// ---------------------------------------------------------------------------
// Strings
// ---------------------------------------------------------------------------

/// Builtin `strcmp_fn`.
pub fn strcmp_fn(args: &[Value], ignore_case: bool) -> R {
    let pieces = |v: &Value| -> Result<(Dims, Vec<String>, bool), AdytumError> {
        match v {
            Value::Cell(c) => {
                let mut out = Vec::with_capacity(c.numel());
                for item in c.data() {
                    out.push(match item {
                        Value::Char(ch) => ch.as_string(),
                        Value::String(sa) => sa.data().first().cloned().unwrap_or_default(),
                        _ => {
                            return Err(rt_error(
                                "Adytum:InvalidArgument",
                                "strcmp: expected a char value",
                            ));
                        }
                    });
                }
                Ok((c.dims().clone(), out, true))
            }
            Value::String(sa) => Ok((sa.dims().clone(), sa.data().to_vec(), true)),
            Value::Char(_) => {
                let t = as_text(v, "strcmp")?;
                Ok((Dims::scalar(), vec![t], false))
            }
            _ => Err(rt_error(
                "Adytum:InvalidArgument",
                "strcmp: expected a char value",
            )),
        }
    };
    let a = first(args)?;
    let b = second(args)?;
    let (da, va, arr_a) = pieces(a)?;
    let (db, vb, arr_b) = pieces(b)?;
    if !arr_a && !arr_b {
        let eq = if ignore_case {
            va[0].eq_ignore_ascii_case(&vb[0])
        } else {
            va[0] == vb[0]
        };
        return Ok(Value::logical_scalar(eq));
    }
    let (dims, n) = if arr_a && arr_b {
        if va.len() == vb.len() {
            (da, va.len())
        } else if va.len() == 1 && !db.is_scalar() {
            (db, vb.len())
        } else if vb.len() == 1 && !da.is_scalar() {
            (da, va.len())
        } else {
            return Err(rt_error(
                "Adytum:DimensionMismatch",
                "strcmp: array sizes do not match",
            ));
        }
    } else if arr_a {
        (da, va.len())
    } else {
        (db, vb.len())
    };
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let x = if arr_a {
            if va.len() == 1 && n != 1 {
                &va[0]
            } else {
                &va[i]
            }
        } else {
            &va[0]
        };
        let y = if arr_b {
            if vb.len() == 1 && n != 1 {
                &vb[0]
            } else {
                &vb[i]
            }
        } else {
            &vb[0]
        };
        out.push(if ignore_case {
            x.eq_ignore_ascii_case(y)
        } else {
            x == y
        });
    }
    Ok(Value::Logical(LogicalArray::from_column_major(dims, out)))
}

/// Builtin `strncmp_fn`.
pub fn strncmp_fn(args: &[Value], ignore_case: bool) -> R {
    let n = int_of(
        args.get(2)
            .ok_or_else(|| rt_error("Adytum:InvalidCall", "strncmp needs n"))?,
        "strncmp",
    )?;
    let a: String = as_text(first(args)?, "strncmp")?.chars().take(n).collect();
    let b: String = as_text(second(args)?, "strncmp")?.chars().take(n).collect();
    let eq = if ignore_case {
        a.eq_ignore_ascii_case(&b)
    } else {
        a == b
    };
    Ok(Value::logical_scalar(eq))
}

/// Builtin `strcat_fn`.
pub fn strcat_fn(args: &[Value]) -> R {
    let any_cell = args.iter().any(|a| matches!(a, Value::Cell(_)));
    let any_string = args.iter().any(|a| matches!(a, Value::String(_)));
    if !any_cell && !any_string {
        let mut out = String::new();
        for arg in args {
            match arg {
                Value::Char(ch) => out.push_str(ch.as_string().trim_end()),
                _ => {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "strcat: expected char or string",
                    ));
                }
            }
        }
        return Ok(Value::Char(CharArray::row(&out)));
    }
    let piece = |arg: &Value| -> Result<Vec<String>, AdytumError> {
        match arg {
            Value::Cell(c) => {
                let mut out = Vec::with_capacity(c.numel());
                for item in c.data() {
                    let t = match item {
                        Value::Char(ch) => ch.as_string(),
                        Value::String(sa) => sa.data().first().cloned().unwrap_or_default(),
                        _ => {
                            return Err(rt_error(
                                "Adytum:InvalidArgument",
                                "strcat: cell elements must be character vectors",
                            ));
                        }
                    };
                    out.push(t.trim_end().to_string());
                }
                Ok(out)
            }
            Value::Char(ch) => Ok(vec![ch.as_string().trim_end().to_string()]),
            Value::String(sa) => Ok(sa.data().iter().map(|t| t.trim_end().to_string()).collect()),
            _ => Err(rt_error(
                "Adytum:InvalidArgument",
                "strcat: expected char or string",
            )),
        }
    };
    let n = args
        .iter()
        .map(|a| match a {
            Value::Cell(c) => c.numel(),
            Value::String(sa) => sa.numel(),
            _ => 1,
        })
        .filter(|&k| k > 1)
        .max()
        .unwrap_or(1);
    let mut per_arg: Vec<Vec<String>> = Vec::with_capacity(args.len());
    for a in args {
        let vals = piece(a)?;
        if vals.len() > 1 && vals.len() != n {
            return Err(rt_error(
                "Adytum:DimensionMismatch",
                "strcat: array sizes do not match",
            ));
        }
        per_arg.push(vals);
    }
    let mut out: Vec<String> = Vec::with_capacity(n);
    for i in 0..n {
        let mut s = String::new();
        for vals in &per_arg {
            let part = if vals.len() == 1 { &vals[0] } else { &vals[i] };
            s.push_str(part);
        }
        out.push(s);
    }
    let mut dims = Dims::matrix(1, n);
    for a in args {
        match a {
            Value::Cell(c) if c.numel() == n => {
                dims = c.dims().clone();
                break;
            }
            Value::String(sa) if sa.numel() == n => {
                dims = sa.dims().clone();
                break;
            }
            _ => {}
        }
    }
    if any_cell {
        let items: Vec<Value> = out
            .into_iter()
            .map(|t| Value::Char(CharArray::row(&t)))
            .collect();
        Ok(Value::Cell(CellArray::from_column_major(dims, items)))
    } else {
        Ok(Value::String(adytum_core::StringArray::from_column_major(
            dims, out,
        )))
    }
}

/// Builtin `strrep` (char, string arrays and cellstr).
pub fn strrep(args: &[Value]) -> R {
    let old = text_arg(second(args)?, "strrep")?;
    let new = text_arg(
        args.get(2)
            .ok_or_else(|| rt_error("Adytum:InvalidCall", "strrep needs 3 arguments"))?,
        "strrep",
    )?;
    let replace_item = |item: &Value| -> Result<Value, AdytumError> {
        match item {
            Value::Char(a) => Ok(Value::Char(CharArray::row(
                &a.as_string().replace(&old, &new),
            ))),
            Value::String(sa) if sa.numel() == 1 => {
                Ok(Value::String(adytum_core::StringArray::scalar(
                    sa.data()
                        .first()
                        .cloned()
                        .unwrap_or_default()
                        .replace(&old, &new),
                )))
            }
            _ => Err(rt_error(
                "Adytum:InvalidArgument",
                "strrep: expected a char or string value",
            )),
        }
    };
    match first(args)? {
        Value::Char(a) => Ok(Value::Char(CharArray::row(
            &a.as_string().replace(&old, &new),
        ))),
        Value::String(sa) => {
            let data: Vec<String> = sa.data().iter().map(|t| t.replace(&old, &new)).collect();
            Ok(Value::String(adytum_core::StringArray::from_column_major(
                sa.dims().clone(),
                data,
            )))
        }
        Value::Cell(c) => {
            let mut out = Vec::with_capacity(c.numel());
            for item in c.data() {
                out.push(replace_item(item)?);
            }
            Ok(Value::Cell(CellArray::from_column_major(
                c.dims().clone(),
                out,
            )))
        }
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            "strrep: expected a char, string or cell array",
        )),
    }
}

fn strfind_positions(text: &str, pattern: &str) -> Vec<f64> {
    let mut positions = Vec::new();
    if !pattern.is_empty() {
        let mut start = 0;
        while let Some(pos) = text[start..].find(pattern) {
            positions.push((start + pos + 1) as f64);
            start += pos + 1;
        }
    }
    positions
}

/// Builtin `strfind` (char, string arrays and cellstr).
pub fn strfind(args: &[Value]) -> R {
    let pattern = as_text(second(args)?, "strfind")?;
    match first(args)? {
        Value::Char(a) => Ok(row(strfind_positions(&a.as_string(), &pattern))),
        Value::String(sa) => {
            if sa.numel() == 1 {
                let text = sa.data().first().cloned().unwrap_or_default();
                Ok(row(strfind_positions(&text, &pattern)))
            } else {
                let mut out = Vec::with_capacity(sa.numel());
                for text in sa.data() {
                    out.push(row(strfind_positions(text, &pattern)));
                }
                Ok(Value::Cell(CellArray::from_column_major(
                    sa.dims().clone(),
                    out,
                )))
            }
        }
        Value::Cell(c) => {
            let mut out = Vec::with_capacity(c.numel());
            for item in c.data() {
                let text = as_text(item, "strfind")?;
                out.push(row(strfind_positions(&text, &pattern)));
            }
            Ok(Value::Cell(CellArray::from_column_major(
                c.dims().clone(),
                out,
            )))
        }
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            "strfind: expected a char, string or cell array",
        )),
    }
}

/// Builtin `strsplit`.
pub fn strsplit(args: &[Value]) -> Result<crate::BuiltinResult, AdytumError> {
    let is_string = matches!(first(args)?, Value::String(_));
    let text = text_arg(first(args)?, "strsplit")?;
    // MATLAB defaults: whitespace delimiters, consecutive delimiters collapse.
    let mut collapse = true;
    let mut regex_mode = false;
    let mut i = 2usize;
    while i + 1 < args.len() {
        let key = text_arg(&args[i], "strsplit").unwrap_or_default();
        if key.eq_ignore_ascii_case("CollapseDelimiters") {
            collapse = match &args[i + 1] {
                Value::Logical(a) => a.data().first().copied().unwrap_or(true),
                Value::Double(a) => a.data().first().copied().unwrap_or(1.0) != 0.0,
                _ => true,
            };
        } else if key.eq_ignore_ascii_case("DelimiterType") {
            let kind = text_arg(&args[i + 1], "strsplit").unwrap_or_default();
            regex_mode = kind.eq_ignore_ascii_case("regularexpression");
        }
        i += 2;
    }
    let given_delim = args.get(1).is_some();
    // Delimiters can be a scalar text or a cell array of texts.
    let mut delims: Vec<String> = Vec::new();
    if let Some(v) = args.get(1) {
        match v {
            Value::Cell(c) => {
                for el in c.data() {
                    delims.push(text_arg(el, "strsplit")?);
                }
            }
            _ => delims.push(text_arg(v, "strsplit")?),
        }
    }
    // A char delimiter array is interpreted per row by MATLAB; use rows.
    if let Some(Value::Char(a)) = args.get(1) {
        if a.dims().rows() > 1 {
            delims.clear();
            let rows = a.dims().rows();
            let cols = a.dims().cols();
            for r in 0..rows {
                let units: Vec<u16> = (0..cols).map(|c| a.data()[r + c * rows]).collect();
                delims.push(String::from_utf16_lossy(&units));
            }
        }
    }
    let mut pattern = if !given_delim {
        String::from("[ \\f\\n\\r\\t\\v]")
    } else if delims.len() == 1 && delims[0].is_empty() {
        String::new()
    } else {
        let parts: Vec<String> = delims
            .iter()
            .filter(|d| !d.is_empty())
            .map(|d| {
                if regex_mode {
                    format!("(?:{d})")
                } else {
                    regex::escape(d)
                }
            })
            .collect();
        if parts.is_empty() {
            String::new()
        } else {
            parts.join("|")
        }
    };
    let char_mode = given_delim && delims.len() == 1 && delims[0].is_empty() && !regex_mode;
    let mut parts: Vec<String> = Vec::new();
    let mut matched: Vec<String> = Vec::new();
    if !given_delim {
        // Default whitespace delimiter: leading/trailing whitespace is ignored.
        parts = text.split_whitespace().map(str::to_string).collect();
        let re = regex::Regex::new("[ \\f\\n\\r\\t\\v]+").ok();
        if let Some(re) = re {
            for m in re.find_iter(&text) {
                matched.push(m.as_str().to_string());
            }
        }
    } else if char_mode {
        parts = text.chars().map(|c| c.to_string()).collect();
    } else if pattern.is_empty() {
        // Empty delimiter: split into characters.
        parts = text.chars().map(|c| c.to_string()).collect();
    } else if false {
        parts.push(text.clone());
    } else if pattern.is_empty() {
        // Empty delimiter: no split points in MATLAB? treat as chars.
        parts = text.chars().map(|c| c.to_string()).collect();
    } else {
        if collapse {
            pattern = format!("(?:{pattern})+");
        }
        let re = regex::Regex::new(&pattern)
            .map_err(|e| rt_error("Adytum:InvalidArgument", format!("strsplit: {e}")))?;
        let mut last = 0usize;
        for m in re.find_iter(&text) {
            parts.push(text[last..m.start()].to_string());
            matched.push(m.as_str().to_string());
            last = m.end();
        }
        parts.push(text[last..].to_string());
    }
    let data: Vec<Value> = parts
        .iter()
        .map(|p| {
            if is_string {
                Value::String(adytum_core::StringArray::scalar(p.clone()))
            } else {
                Value::Char(CharArray::row(p))
            }
        })
        .collect();
    let match_data: Vec<Value> = matched
        .iter()
        .map(|p| Value::Char(CharArray::row(p)))
        .collect();
    let n = data.len();
    let nm = match_data.len();
    Ok(crate::BuiltinResult {
        values: vec![
            Value::Cell(CellArray::from_column_major(Dims::matrix(1, n), data)),
            Value::Cell(CellArray::from_column_major(
                Dims::matrix(1, nm),
                match_data,
            )),
        ],
        text: String::new(),
    })
}

/// Builtin `strjoin`.
pub fn strjoin(args: &[Value]) -> R {
    let delim = match args.get(1) {
        Some(v) => text_arg(v, "strjoin")?,
        None => " ".to_string(),
    };
    match first(args)? {
        Value::Cell(cell) => {
            let parts: Vec<String> = cell
                .data()
                .iter()
                .map(|v| text_arg(v, "strjoin"))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Value::Char(CharArray::row(&parts.join(&delim))))
        }
        Value::String(sa) => {
            let text = sa.data().join(&delim);
            Ok(Value::String(adytum_core::StringArray::scalar(text)))
        }
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            "strjoin: expected a cell array of character vectors or a string array",
        )),
    }
}

/// Builtin `strtrim`.
pub fn strtrim(args: &[Value]) -> R {
    let value = first(args)?;
    match value {
        Value::Cell(c) => {
            let mut out = Vec::with_capacity(c.numel());
            for el in c.data() {
                let text = as_text(el, "strtrim")?;
                out.push(Value::Char(CharArray::row(
                    text.trim_matches(char::is_whitespace),
                )));
            }
            Ok(Value::Cell(CellArray::from_column_major(
                c.dims().clone(),
                out,
            )))
        }
        Value::String(a) => {
            let data: Vec<String> = a
                .data()
                .iter()
                .map(|t| t.trim_matches(char::is_whitespace).to_string())
                .collect();
            Ok(Value::String(adytum_core::StringArray::from_column_major(
                a.dims().clone(),
                data,
            )))
        }
        _ => {
            let text = as_text(value, "strtrim")?;
            let trimmed = text.trim_matches(char::is_whitespace);
            Ok(Value::Char(CharArray::row(trimmed)))
        }
    }
}

/// Builtin `blanks_fn`.
pub fn blanks_fn(args: &[Value]) -> R {
    let n = int_of(first(args)?, "blanks")?;
    Ok(Value::Char(CharArray::row(&" ".repeat(n))))
}

/// Builtin `deblank`.
pub fn deblank(args: &[Value]) -> R {
    let value = first(args)?;
    match value {
        Value::Cell(c) => {
            let mut out = Vec::with_capacity(c.numel());
            for el in c.data() {
                let text = as_text(el, "deblank")?;
                out.push(Value::Char(CharArray::row(
                    text.trim_end_matches(char::is_whitespace),
                )));
            }
            Ok(Value::Cell(CellArray::from_column_major(
                c.dims().clone(),
                out,
            )))
        }
        Value::String(a) => {
            let data: Vec<String> = a
                .data()
                .iter()
                .map(|t| t.trim_end_matches(char::is_whitespace).to_string())
                .collect();
            Ok(Value::String(adytum_core::StringArray::from_column_major(
                a.dims().clone(),
                data,
            )))
        }
        _ => {
            let text = as_text(value, "deblank")?;
            Ok(Value::Char(CharArray::row(
                text.trim_end_matches(char::is_whitespace),
            )))
        }
    }
}

/// Builtin `upper`.
fn map_case(v: &Value, name: &str, upper: bool) -> Result<Value, AdytumError> {
    let conv = |s: &str| -> String {
        if upper {
            s.to_uppercase()
        } else {
            s.to_lowercase()
        }
    };
    match v {
        Value::Cell(c) => {
            let mut out = Vec::with_capacity(c.numel());
            for item in c.data() {
                match item {
                    Value::Char(ch) => {
                        out.push(Value::Char(CharArray::row(&conv(&ch.as_string()))))
                    }
                    Value::String(sa) => {
                        let mut data = Vec::new();
                        for t in sa.data() {
                            data.push(conv(t));
                        }
                        out.push(Value::String(adytum_core::StringArray::from_column_major(
                            sa.dims().clone(),
                            data,
                        )));
                    }
                    _ => {
                        return Err(rt_error(
                            "Adytum:InvalidArgument",
                            format!("{name}: expected a char or string scalar"),
                        ));
                    }
                }
            }
            Ok(Value::Cell(CellArray::from_column_major(
                c.dims().clone(),
                out,
            )))
        }
        Value::String(sa) => {
            let data: Vec<String> = sa.data().iter().map(|t| conv(t)).collect();
            Ok(Value::String(adytum_core::StringArray::from_column_major(
                sa.dims().clone(),
                data,
            )))
        }
        Value::Char(a) => {
            let units: Vec<u16> = a
                .data()
                .iter()
                .map(|&u| {
                    let c = char::from_u32(u as u32).unwrap_or('\0');
                    let mapped = if upper {
                        c.to_uppercase().next().unwrap_or(c)
                    } else {
                        c.to_lowercase().next().unwrap_or(c)
                    };
                    mapped as u32 as u16
                })
                .collect();
            Ok(Value::Char(CharArray::from_column_major(
                a.dims().clone(),
                units,
            )))
        }
        other => {
            let text = text_arg(other, name)?;
            Ok(Value::Char(CharArray::row(&conv(&text))))
        }
    }
}

/// Builtin `upper`.
pub fn upper(args: &[Value]) -> R {
    map_case(first(args)?, "upper", true)
}

/// Builtin `lower`.
pub fn lower(args: &[Value]) -> R {
    map_case(first(args)?, "lower", false)
}

/// Builtin `isletter`.
pub fn isletter(args: &[Value]) -> R {
    char_predicate(first(args)?, |c| c.is_ascii_alphabetic())
}

/// Builtin `isspace_fn`.
pub fn isspace_fn(args: &[Value]) -> R {
    char_predicate(first(args)?, |c| {
        c == ' ' || c == '\t' || c == '\n' || c == '\r'
    })
}

/// Builtin `isdigit`.
pub fn isdigit(args: &[Value]) -> R {
    char_predicate(first(args)?, |c| c.is_ascii_digit())
}

fn char_predicate(value: &Value, f: impl Fn(char) -> bool) -> R {
    let text = as_text(value, "predicate")?;
    let flags: Vec<bool> = text.chars().map(f).collect();
    Ok(Value::Logical(LogicalArray::from_column_major(
        Dims::matrix(1, flags.len()),
        flags,
    )))
}

fn parse_double_text(raw: &str) -> Value {
    let text = raw.trim();
    if text.is_empty() {
        return Value::scalar(f64::NAN);
    }
    let lower = text.to_ascii_lowercase();
    // Complex literals such as "3+4i", "3 - 4i", "4i", "-i".
    let complex = if let Some(body) = lower.strip_suffix('i').or_else(|| lower.strip_suffix('j')) {
        // Find the split between real and imaginary parts (not in exponent).
        let bytes = body.as_bytes();
        let mut split = None;
        let mut e_seen = false;
        for (idx, &b) in bytes.iter().enumerate() {
            if b == b'e' {
                e_seen = true;
                continue;
            }
            if (b == b'+' || b == b'-') && idx > 0 && !e_seen {
                split = Some(idx);
            }
        }
        let parse_part = |t: &str| -> Option<f64> {
            if t.is_empty() || t == "+" {
                Some(1.0)
            } else if t == "-" {
                Some(-1.0)
            } else {
                t.parse::<f64>().ok()
            }
        };
        if let Some(idx) = split {
            let re = body[..idx].parse::<f64>().ok();
            let im = parse_part(&body[idx..]);
            match (re, im) {
                (Some(r), Some(i)) => Some((r, i)),
                _ => None,
            }
        } else {
            parse_part(body).map(|i| (0.0, i))
        }
    } else {
        None
    };
    if let Some((r, i)) = complex {
        return Value::complex_scalar(Complex::new(r, i));
    }
    let parsed = if lower == "inf" || lower == "+inf" {
        Some(f64::INFINITY)
    } else if lower == "-inf" {
        Some(f64::NEG_INFINITY)
    } else if lower == "nan" || lower == "+nan" || lower == "-nan" {
        Some(f64::NAN)
    } else {
        text.parse::<f64>().ok()
    };
    Value::scalar(parsed.unwrap_or(f64::NAN))
}

/// Builtin `str2double`.
pub fn str2double(args: &[Value]) -> R {
    let value = first(args)?;
    match value {
        Value::Cell(c) => {
            let mut re = Vec::with_capacity(c.numel());
            let mut im = Vec::with_capacity(c.numel());
            for el in c.data() {
                match el {
                    Value::Char(a) => {
                        let v = parse_double_text(&a.as_string());
                        push_scalar_parts(&v, &mut re, &mut im);
                    }
                    Value::String(a) => {
                        let v =
                            parse_double_text(a.data().first().map(String::as_str).unwrap_or(""));
                        push_scalar_parts(&v, &mut re, &mut im);
                    }
                    _ => {
                        re.push(f64::NAN);
                        im.push(0.0);
                    }
                }
            }
            if im.iter().any(|&x| x != 0.0) {
                let data: Vec<Complex> = re
                    .iter()
                    .zip(im.iter())
                    .map(|(&r, &i)| Complex::new(r, i))
                    .collect();
                Ok(Value::Complex(ComplexArray::from_column_major(
                    c.dims().clone(),
                    data,
                )))
            } else {
                Ok(Value::Double(NumericArray::from_column_major(
                    c.dims().clone(),
                    re,
                )))
            }
        }
        Value::String(a) => {
            let mut re = Vec::with_capacity(a.numel());
            let mut im = Vec::with_capacity(a.numel());
            for t in a.data() {
                let v = parse_double_text(t);
                push_scalar_parts(&v, &mut re, &mut im);
            }
            if im.iter().any(|&x| x != 0.0) {
                let data: Vec<Complex> = re
                    .iter()
                    .zip(im.iter())
                    .map(|(&r, &i)| Complex::new(r, i))
                    .collect();
                Ok(Value::Complex(ComplexArray::from_column_major(
                    a.dims().clone(),
                    data,
                )))
            } else {
                Ok(Value::Double(NumericArray::from_column_major(
                    a.dims().clone(),
                    re,
                )))
            }
        }
        _ => {
            let text = as_text(value, "str2double")?;
            Ok(parse_double_text(&text))
        }
    }
}

fn push_scalar_parts(v: &Value, re: &mut Vec<f64>, im: &mut Vec<f64>) {
    match v {
        Value::Complex(c) => {
            let z = c
                .data()
                .first()
                .copied()
                .unwrap_or(Complex::new(f64::NAN, 0.0));
            re.push(z.re);
            im.push(z.im);
        }
        _ => {
            re.push(v.as_f64().unwrap_or(f64::NAN));
            im.push(0.0);
        }
    }
}

/// Builtin `str2num`.
pub fn str2num(args: &[Value]) -> R {
    let text = as_text(first(args)?, "str2num")?;
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let mut data = Vec::with_capacity(tokens.len());
    for token in tokens {
        match token.parse::<f64>() {
            Ok(v) => data.push(v),
            Err(_) => return Ok(Value::Double(NumericArray::zeros(Dims::matrix(0, 0)))),
        }
    }
    Ok(row(data))
}

/// Builtin `mat2str` (optional precision and 'class' option).
pub fn mat2str(args: &[Value]) -> R {
    let value = first(args)?;
    let class_name = match value {
        Value::Int(a) => a.kind().class_name().to_string(),
        Value::Single(_) => "single".to_string(),
        Value::Logical(_) => "logical".to_string(),
        Value::Char(_) => "char".to_string(),
        _ => "double".to_string(),
    };
    let mut precision: Option<usize> = None;
    let mut with_class = false;
    for arg in args.iter().skip(1) {
        match arg {
            Value::Double(a) if a.numel() == 1 => {
                precision = Some(a.data()[0].max(0.0) as usize);
            }
            Value::Char(a) => {
                if a.as_string().eq_ignore_ascii_case("class") {
                    with_class = true;
                }
            }
            Value::String(a)
                if a.data()
                    .first()
                    .is_some_and(|t| t.eq_ignore_ascii_case("class")) =>
            {
                with_class = true;
            }
            _ => {}
        }
    }
    let num_text = |x: f64| -> String {
        if x.is_nan() {
            return "NaN".to_string();
        }
        if x.is_infinite() {
            return if x > 0.0 { "Inf" } else { "-Inf" }.to_string();
        }
        if let Some(p) = precision {
            return crate::format_significant(x, p.max(1));
        }
        if x.fract() == 0.0 && x.abs() < 1e15 {
            format!("{}", x as i64)
        } else {
            format!("{x}")
        }
    };
    let quote = |text: &str| format!("'{}'", text.replace('\'', "''"));
    if let Value::Char(a) = value {
        let dims = a.dims();
        let rows = dims.rows();
        let cols = dims.cols();
        let body = if rows <= 1 {
            quote(&a.as_string())
        } else {
            let units = a.data();
            let mut parts = Vec::with_capacity(rows);
            for r in 0..rows {
                let row: Vec<u16> = (0..cols).map(|c| units[r + c * rows]).collect();
                parts.push(quote(&String::from_utf16_lossy(&row)));
            }
            format!("[{}]", parts.join(";"))
        };
        return Ok(Value::Char(CharArray::row(&body)));
    }
    if let Value::Logical(a) = value {
        let dims = a.dims();
        let rows = dims.rows();
        let cols = dims.cols();
        if rows == 0 || cols == 0 {
            return Ok(Value::Char(CharArray::row("[]")));
        }
        let cell = |b: bool| -> String {
            if b {
                "true".to_string()
            } else {
                "false".to_string()
            }
        };
        let body = if rows == 1 && cols == 1 {
            cell(a.data()[0])
        } else if rows == 1 {
            let text = a
                .data()
                .iter()
                .map(|&b| cell(b))
                .collect::<Vec<_>>()
                .join(" ");
            format!("[{text}]")
        } else {
            let mut lines = Vec::new();
            for r in 0..rows {
                let line = (0..cols)
                    .map(|c| cell(a.data()[r + c * rows]))
                    .collect::<Vec<_>>()
                    .join(" ");
                lines.push(line);
            }
            format!("[{}]", lines.join(";"))
        };
        let out = if with_class {
            format!("logical({body})")
        } else {
            body
        };
        return Ok(Value::Char(CharArray::row(&out)));
    }
    if let Value::Complex(a) = value {
        let dims = a.dims();
        let rows = dims.rows();
        let cols = dims.cols();
        if rows == 0 || cols == 0 {
            return Ok(Value::Char(CharArray::row("[]")));
        }
        let fmt = |z: Complex| -> String {
            if z.im == 0.0 {
                return num_text(z.re);
            }
            let im_abs = num_text(z.im.abs());
            if z.re == 0.0 {
                if z.im < 0.0 {
                    format!("-{im_abs}i")
                } else {
                    format!("{im_abs}i")
                }
            } else {
                let sign = if z.im < 0.0 { "-" } else { "+" };
                format!("{}{}{}i", num_text(z.re), sign, im_abs)
            }
        };
        let body = if rows == 1 && cols == 1 {
            fmt(a.data()[0])
        } else if rows == 1 {
            let text = a
                .data()
                .iter()
                .map(|&z| fmt(z))
                .collect::<Vec<_>>()
                .join(" ");
            format!("[{text}]")
        } else {
            let mut lines = Vec::new();
            for r in 0..rows {
                let line = (0..cols)
                    .map(|c| fmt(a.data()[r + c * rows]))
                    .collect::<Vec<_>>()
                    .join(" ");
                lines.push(line);
            }
            format!("[{}]", lines.join(";"))
        };
        let out = if with_class {
            format!("double({body})")
        } else {
            body
        };
        return Ok(Value::Char(CharArray::row(&out)));
    }
    let (dims, data) = real_data(value)?;
    let rows = dims.rows();
    let cols = dims.cols();
    if rows == 0 || cols == 0 {
        return Ok(Value::Char(CharArray::row("[]")));
    }
    let body = if rows == 1 && cols == 1 {
        num_text(data[0])
    } else if rows == 1 {
        let text = data
            .iter()
            .map(|&x| num_text(x))
            .collect::<Vec<_>>()
            .join(" ");
        format!("[{text}]")
    } else {
        let mut lines = Vec::new();
        for r in 0..rows {
            let line = (0..cols)
                .map(|c| num_text(data[r + c * rows]))
                .collect::<Vec<_>>()
                .join(" ");
            lines.push(line);
        }
        format!("[{}]", lines.join(";"))
    };
    let out = if with_class {
        format!("{class_name}({body})")
    } else {
        body
    };
    Ok(Value::Char(CharArray::row(&out)))
}

/// Builtin `dec2bin` with optional width and vector/matrix input.
pub fn dec2bin(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    let width_opt = args
        .get(1)
        .and_then(|v| v.as_f64())
        .map(|w| w.max(0.0) as usize);
    let vals: Vec<u64> = data.iter().map(|&x| x.max(0.0).round() as u64).collect();
    let nat = vals
        .iter()
        .map(|&n| {
            if n == 0 {
                1
            } else {
                64 - n.leading_zeros() as usize
            }
        })
        .max()
        .unwrap_or(1);
    let width = width_opt.unwrap_or(nat).max(nat);
    let nrows = vals.len();
    let mut units = vec![b'0' as u16; nrows * width];
    for (r, &n) in vals.iter().enumerate() {
        let s = format!("{n:0width$b}");
        for (j, ch) in s.chars().enumerate() {
            units[r + j * nrows] = ch as u16;
        }
    }
    if dims.is_scalar() && nrows == 1 {
        let n0 = vals[0];
        Ok(Value::Char(CharArray::row(&format!("{n0:0width$b}"))))
    } else {
        Ok(Value::Char(CharArray::from_column_major(
            Dims::matrix(nrows, width),
            units,
        )))
    }
}

/// Builtin `bin2dec`.
pub fn bin2dec(args: &[Value]) -> R {
    let text = as_text(first(args)?, "bin2dec")?;
    Ok(Value::scalar(
        u64::from_str_radix(&text, 2).unwrap_or(0) as f64
    ))
}

/// Builtin `dec2hex` with optional width and vector/matrix input.
pub fn dec2hex(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    let width_opt = args
        .get(1)
        .and_then(|v| v.as_f64())
        .map(|w| w.max(0.0) as usize);
    let vals: Vec<u64> = data.iter().map(|&x| x.max(0.0).round() as u64).collect();
    let nat = vals
        .iter()
        .map(|&n| {
            if n == 0 {
                1
            } else {
                (64 - n.leading_zeros() as usize).div_ceil(4)
            }
        })
        .max()
        .unwrap_or(1);
    let width = width_opt.unwrap_or(nat).max(nat);
    let nrows = vals.len();
    let mut units = vec![b'0' as u16; nrows * width];
    for (r, &n) in vals.iter().enumerate() {
        let s = format!("{n:0width$X}");
        for (j, ch) in s.chars().enumerate() {
            units[r + j * nrows] = ch as u16;
        }
    }
    if dims.is_scalar() && nrows == 1 {
        let n0 = vals[0];
        Ok(Value::Char(CharArray::row(&format!("{n0:0width$X}"))))
    } else {
        Ok(Value::Char(CharArray::from_column_major(
            Dims::matrix(nrows, width),
            units,
        )))
    }
}

/// Builtin `hex2dec`.
pub fn hex2dec(args: &[Value]) -> R {
    let text = as_text(first(args)?, "hex2dec")?;
    Ok(Value::scalar(
        u64::from_str_radix(&text, 16).unwrap_or(0) as f64
    ))
}

// ---------------------------------------------------------------------------
// Cells and structs
// ---------------------------------------------------------------------------

/// Builtin `cell_fn`.
pub fn cell_fn(args: &[Value]) -> R {
    let dims = dims_from(args)?;
    let data = vec![Value::empty_double(); dims.numel()];
    Ok(Value::Cell(CellArray::from_column_major(dims, data)))
}

fn dims_from(args: &[Value]) -> Result<Dims, AdytumError> {
    if args.len() == 1 {
        if let Some(Value::Double(a)) = args.first() {
            let dims: Vec<usize> = a.data().iter().map(|&x| x.max(0.0) as usize).collect();
            return Ok(Dims::new(dims));
        }
    }
    let mut dims = Vec::with_capacity(args.len());
    for arg in args {
        dims.push(int_of(arg, "size")?);
    }
    Ok(Dims::new(dims))
}

/// Builtin `num2cell`.
pub fn num2cell(args: &[Value]) -> R {
    let arg = first(args)?;
    let cells: Vec<Value> = match arg {
        Value::Char(a) => a
            .data()
            .iter()
            .map(|&u| Value::Char(CharArray::from_column_major(Dims::scalar(), vec![u])))
            .collect(),
        Value::Logical(a) => a.data().iter().map(|&b| Value::logical_scalar(b)).collect(),
        Value::Int(a) => a
            .data()
            .iter()
            .map(|&x| {
                Value::Int(IntArray::from_column_major_saturating(
                    a.kind(),
                    Dims::scalar(),
                    vec![x],
                ))
            })
            .collect(),
        Value::Single(a) => a
            .data()
            .iter()
            .map(|&x| {
                Value::Single(adytum_core::SingleArray::from_column_major(
                    Dims::scalar(),
                    vec![x],
                ))
            })
            .collect(),
        Value::Double(a) => a.data().iter().map(|&x| Value::scalar(x)).collect(),
        other => {
            let (_, data) = real_data(other)?;
            data.into_iter().map(Value::scalar).collect()
        }
    };
    Ok(Value::Cell(CellArray::from_column_major(arg.dims(), cells)))
}

/// Builtin `swapbytes`: swap byte ordering of numeric arrays.
pub fn swapbytes_fn(args: &[Value]) -> R {
    let x = first(args)?;
    match x {
        Value::Double(a) => {
            let data: Vec<f64> = a
                .data()
                .iter()
                .map(|&v| f64::from_bits(v.to_bits().swap_bytes()))
                .collect();
            Ok(Value::Double(adytum_core::NumericArray::from_column_major(
                a.dims().clone(),
                data,
            )))
        }
        Value::Single(a) => {
            let data: Vec<f32> = a
                .data()
                .iter()
                .map(|&v| f32::from_bits(v.to_bits().swap_bytes()))
                .collect();
            Ok(Value::Single(adytum_core::SingleArray::from_column_major(
                a.dims().clone(),
                data,
            )))
        }
        Value::Int(a) => {
            let kind = a.kind();
            let bits = match kind {
                adytum_core::IntKind::I8 | adytum_core::IntKind::U8 => 8,
                adytum_core::IntKind::I16 | adytum_core::IntKind::U16 => 16,
                adytum_core::IntKind::I32 | adytum_core::IntKind::U32 => 32,
                adytum_core::IntKind::I64 | adytum_core::IntKind::U64 => 64,
            };
            let data: Vec<i64> = a
                .data()
                .iter()
                .map(|&v| {
                    let raw = v as u64;
                    let swapped = match bits {
                        8 => raw,
                        16 => ((raw & 0xFF) << 8) | ((raw >> 8) & 0xFF),
                        32 => {
                            let r = raw as u32;
                            r.swap_bytes() as u64
                        }
                        _ => raw.swap_bytes(),
                    };
                    let signed = matches!(
                        kind,
                        adytum_core::IntKind::I8
                            | adytum_core::IntKind::I16
                            | adytum_core::IntKind::I32
                            | adytum_core::IntKind::I64
                    );
                    if signed && bits < 64 && (swapped & (1u64 << (bits - 1))) != 0 {
                        (swapped | (!0u64 << bits)) as i64
                    } else {
                        swapped as i64
                    }
                })
                .collect();
            Ok(Value::Int(
                adytum_core::IntArray::from_column_major_saturating(kind, a.dims().clone(), data),
            ))
        }
        Value::Char(a) => Ok(Value::Char(a.clone())),
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            "swapbytes: expected a numeric array",
        )),
    }
}

/// Builtin `typecast`: reinterpret raw bytes as another numeric class.
pub fn typecast_fn(args: &[Value]) -> R {
    let x = first(args)?;
    let cls = match args.get(1) {
        Some(Value::Char(a)) => a.as_string(),
        Some(Value::String(sa)) => sa.data().first().cloned().unwrap_or_default(),
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "typecast: expected class name",
            ));
        }
    };
    let (src_bits, raw, dims): (usize, Vec<u64>, Dims) = match x {
        Value::Double(a) => (
            64,
            a.data().iter().map(|f| f.to_bits()).collect(),
            a.dims().clone(),
        ),
        Value::Single(a) => (
            32,
            a.data().iter().map(|f| f.to_bits() as u64).collect(),
            a.dims().clone(),
        ),
        Value::Int(a) => {
            let kind = a.kind();
            let bits = match kind {
                adytum_core::IntKind::I8 | adytum_core::IntKind::U8 => 8,
                adytum_core::IntKind::I16 | adytum_core::IntKind::U16 => 16,
                adytum_core::IntKind::I32 | adytum_core::IntKind::U32 => 32,
                adytum_core::IntKind::I64 | adytum_core::IntKind::U64 => 64,
            };
            let mask = if bits == 64 {
                u64::MAX
            } else {
                (1u64 << bits) - 1
            };
            let signed = matches!(
                kind,
                adytum_core::IntKind::I8
                    | adytum_core::IntKind::I16
                    | adytum_core::IntKind::I32
                    | adytum_core::IntKind::I64
            );
            let data = a
                .data()
                .iter()
                .map(|&v| if signed { (v as u64) & mask } else { v as u64 })
                .collect();
            (bits, data, a.dims().clone())
        }
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "typecast: expected a numeric array",
            ));
        }
    };
    let dst_bits = match cls.as_str() {
        "double" | "int64" | "uint64" => 64,
        "single" | "int32" | "uint32" => 32,
        "int16" | "uint16" => 16,
        "int8" | "uint8" => 8,
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "typecast: unsupported target class",
            ));
        }
    };
    let src_bytes = src_bits / 8;
    let dst_bytes = dst_bits / 8;
    let mut bytes: Vec<u8> = Vec::with_capacity(raw.len() * src_bytes);
    for &v in &raw {
        for b in 0..src_bytes {
            bytes.push(((v >> (8 * b)) & 0xFF) as u8);
        }
    }
    if bytes.len() % dst_bytes != 0 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "typecast: input size must be a multiple of the target class size",
        ));
    }
    let n = bytes.len() / dst_bytes;
    let out_dims = if dst_bits == src_bits {
        dims
    } else if n == 1 {
        Dims::scalar()
    } else {
        Dims::matrix(1, n)
    };
    let mut raw_out: Vec<u64> = Vec::with_capacity(n);
    for chunk in bytes.chunks_exact(dst_bytes) {
        let mut v = 0u64;
        for (k, &b) in chunk.iter().enumerate() {
            v |= (b as u64) << (8 * k);
        }
        raw_out.push(v);
    }
    match cls.as_str() {
        "double" => Ok(Value::Double(adytum_core::NumericArray::from_column_major(
            out_dims,
            raw_out.into_iter().map(f64::from_bits).collect(),
        ))),
        "single" => Ok(Value::Single(adytum_core::SingleArray::from_column_major(
            out_dims,
            raw_out
                .into_iter()
                .map(|b| f32::from_bits(b as u32))
                .collect(),
        ))),
        other => {
            let kind = match other {
                "int8" => adytum_core::IntKind::I8,
                "uint8" => adytum_core::IntKind::U8,
                "int16" => adytum_core::IntKind::I16,
                "uint16" => adytum_core::IntKind::U16,
                "int32" => adytum_core::IntKind::I32,
                "uint32" => adytum_core::IntKind::U32,
                "int64" => adytum_core::IntKind::I64,
                _ => adytum_core::IntKind::U64,
            };
            let signed = matches!(
                kind,
                adytum_core::IntKind::I8
                    | adytum_core::IntKind::I16
                    | adytum_core::IntKind::I32
                    | adytum_core::IntKind::I64
            );
            let data: Vec<i64> = raw_out
                .iter()
                .map(|&bits| {
                    if signed && dst_bits < 64 && (bits & (1u64 << (dst_bits - 1))) != 0 {
                        (bits | (!0u64 << dst_bits)) as i64
                    } else {
                        bits as i64
                    }
                })
                .collect();
            Ok(Value::Int(
                adytum_core::IntArray::from_column_major_saturating(kind, out_dims, data),
            ))
        }
    }
}

/// Builtin `cell2mat`.
pub fn cell2mat(args: &[Value]) -> R {
    let cell = match first(args)? {
        Value::Cell(c) => c.clone(),
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "cell2mat: expected a cell array",
            ));
        }
    };
    if cell.numel() == 0 {
        return Ok(Value::empty_double());
    }
    let rows = cell.dims().rows();
    let cols = cell.dims().cols();
    if cell.data().iter().all(|v| matches!(v, Value::Char(_))) {
        let mut blocks: Vec<(Dims, Vec<u16>)> = Vec::with_capacity(cell.numel());
        for v in cell.data() {
            if let Value::Char(a) = v {
                blocks.push((a.dims().clone(), a.data().to_vec()));
            }
        }
        let mut row_heights = vec![0usize; rows];
        let mut col_widths = vec![0usize; cols];
        for r in 0..rows {
            let h0 = blocks[r].0.rows();
            row_heights[r] = h0;
            for c in 0..cols {
                let h = blocks[r + c * rows].0.rows();
                if h != h0 {
                    return Err(rt_error(
                        "Adytum:DimensionsMismatch",
                        format!(
                            "cell2mat: row {} blocks have {h} rows (expected {h0})",
                            r + 1
                        ),
                    ));
                }
            }
        }
        for c in 0..cols {
            let w0 = blocks[c * rows].0.cols();
            col_widths[c] = w0;
            for r in 0..rows {
                let w = blocks[r + c * rows].0.cols();
                if w != w0 {
                    return Err(rt_error(
                        "Adytum:DimensionsMismatch",
                        format!(
                            "cell2mat: column {} blocks have {w} columns (expected {w0})",
                            c + 1
                        ),
                    ));
                }
            }
        }
        let total_rows: usize = row_heights.iter().sum();
        let total_cols: usize = col_widths.iter().sum();
        let mut out = vec![0u16; total_rows * total_cols];
        let mut row_off = 0usize;
        for r in 0..rows {
            let mut col_off = 0usize;
            for c in 0..cols {
                let (dims, data) = &blocks[r + c * rows];
                let h = dims.rows();
                let w = dims.cols();
                for cc in 0..w {
                    for rr in 0..h {
                        out[(row_off + rr) + (col_off + cc) * total_rows] = data[rr + cc * h];
                    }
                }
                col_off += w;
            }
            row_off += row_heights[r];
        }
        return Ok(Value::Char(CharArray::from_column_major(
            Dims::matrix(total_rows, total_cols),
            out,
        )));
    }
    // Each element must be a numeric matrix; blocks in a row band share height
    // and blocks in a column band share width.
    let mut blocks: Vec<(Dims, Vec<f64>)> = Vec::with_capacity(cell.numel());
    for v in cell.data() {
        blocks.push(real_data(v)?);
    }
    let mut row_heights = vec![0usize; rows];
    let mut col_widths = vec![0usize; cols];
    for r in 0..rows {
        let h0 = blocks[r].0.rows();
        row_heights[r] = h0;
        for c in 0..cols {
            let h = blocks[r + c * rows].0.rows();
            if h != h0 {
                return Err(rt_error(
                    "Adytum:DimensionsMismatch",
                    format!(
                        "cell2mat: row {} blocks have {h} rows (expected {h0})",
                        r + 1
                    ),
                ));
            }
        }
    }
    for c in 0..cols {
        let w0 = blocks[c * rows].0.cols();
        col_widths[c] = w0;
        for r in 0..rows {
            let w = blocks[r + c * rows].0.cols();
            if w != w0 {
                return Err(rt_error(
                    "Adytum:DimensionsMismatch",
                    format!(
                        "cell2mat: column {} blocks have {w} columns (expected {w0})",
                        c + 1
                    ),
                ));
            }
        }
    }
    let total_rows: usize = row_heights.iter().sum();
    let total_cols: usize = col_widths.iter().sum();
    let mut out = vec![0.0; total_rows * total_cols];
    let mut row_off = 0usize;
    for r in 0..rows {
        let mut col_off = 0usize;
        for c in 0..cols {
            let (dims, data) = &blocks[r + c * rows];
            let h = dims.rows();
            let w = dims.cols();
            for cc in 0..w {
                for rr in 0..h {
                    out[(row_off + rr) + (col_off + cc) * total_rows] = data[rr + cc * h];
                }
            }
            col_off += w;
        }
        row_off += row_heights[r];
    }
    let out_dims = Dims::matrix(total_rows, total_cols);
    if cell.data().iter().all(|v| matches!(v, Value::Logical(_))) {
        let flags: Vec<bool> = out.iter().map(|&x| x != 0.0).collect();
        return Ok(Value::Logical(LogicalArray::from_column_major(
            out_dims, flags,
        )));
    }
    if let Some(Value::Int(first_int)) = cell.data().first() {
        let kind = first_int.kind();
        if cell
            .data()
            .iter()
            .all(|v| matches!(v, Value::Int(a) if a.kind() == kind))
        {
            let vals: Vec<i64> = out.iter().map(|&x| x as i64).collect();
            return Ok(Value::Int(IntArray::from_column_major_saturating(
                kind, out_dims, vals,
            )));
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(
        out_dims, out,
    )))
}
/// Builtin `mat2cell`: split a matrix into a cell array of blocks.
pub fn mat2cell_fn(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    let (rows, cols) = (dims.rows(), dims.cols());
    let spec = |v: &Value| -> Vec<usize> {
        real_data(v)
            .map(|(_, d)| d.iter().map(|&x| x.max(0.0) as usize).collect())
            .unwrap_or_default()
    };
    let mut rspec = spec(second(args)?);
    let mut cspec = match args.get(2) {
        Some(v) => spec(v),
        None => vec![cols],
    };
    // Row-vector convention: `mat2cell(v, [2 2])` splits a 1×n vector.
    if args.len() == 2 && rows == 1 && rspec.iter().sum::<usize>() == cols && cols != 1 {
        cspec = rspec;
        rspec = vec![1];
    }
    if rspec.iter().sum::<usize>() != rows || cspec.iter().sum::<usize>() != cols {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "mat2cell: sizes must sum to the input dimensions",
        ));
    }
    let mut cells = Vec::with_capacity(rspec.len() * cspec.len());
    let mut r0 = 0usize;
    for &nr in &rspec {
        let mut c0 = 0usize;
        for &nc in &cspec {
            let mut block = Vec::with_capacity(nr * nc);
            for c in c0..c0 + nc {
                for r in r0..r0 + nr {
                    block.push(data[r + c * rows]);
                }
            }
            cells.push(Value::Double(NumericArray::from_column_major(
                Dims::matrix(nr, nc),
                block,
            )));
            c0 += nc;
        }
        r0 += nr;
    }
    Ok(Value::Cell(CellArray::from_column_major(
        Dims::matrix(rspec.len().max(1), cspec.len().max(1)),
        cells,
    )))
}

/// Builtin `struct_fn`.
pub fn struct_fn(args: &[Value]) -> R {
    if args.is_empty() {
        let s = StructArray::from_column_major(Dims::scalar(), Vec::new(), Vec::new());
        return Ok(Value::Struct(s));
    }
    if args.len() == 1 {
        if let Value::Double(a) = &args[0] {
            if a.numel() == 0 {
                return Ok(Value::Struct(StructArray::from_column_major(
                    Dims::empty(),
                    Vec::new(),
                    Vec::new(),
                )));
            }
        }
    }
    if args.len() % 2 != 0 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "struct: expected name/value pairs",
        ));
    }
    let mut fields = Vec::new();
    let mut values = Vec::new();
    let mut shape: Option<Dims> = None;
    let mut empty_cell = false;
    let mut pair_index = 0;
    while pair_index < args.len() {
        let name = as_text(&args[pair_index], "struct")?;
        let value = args[pair_index + 1].clone();
        if let Value::Cell(c) = &value {
            if c.numel() == 0 {
                empty_cell = true;
            } else if c.numel() > 1 {
                match &shape {
                    None => shape = Some(c.dims().clone()),
                    Some(d) if d == c.dims() => {}
                    Some(_) => {
                        return Err(rt_error(
                            "Adytum:DimensionsMismatch",
                            "struct: cell array values must have the same size",
                        ));
                    }
                }
            }
        }
        fields.push(name);
        values.push(value);
        pair_index += 2;
    }
    if empty_cell {
        // struct('a', {}) is a 0x0 struct array with field a.
        return Ok(Value::Struct(StructArray::from_column_major(
            Dims::empty(),
            fields,
            Vec::new(),
        )));
    }
    let dims = shape.unwrap_or_else(Dims::scalar);
    let n = dims.numel();
    if n == 1 {
        let data: Vec<Value> = values
            .into_iter()
            .map(|v| match v {
                Value::Cell(c) if c.numel() == 1 => c.data()[0].clone(),
                other => other,
            })
            .collect();
        Ok(Value::Struct(StructArray::from_column_major(
            dims, fields, data,
        )))
    } else {
        let nf = fields.len();
        let mut data = Vec::with_capacity(n * nf);
        for e in 0..n {
            for value in &values {
                let element = match value {
                    Value::Cell(c) if c.numel() == 1 => c.data()[0].clone(),
                    Value::Cell(c) => c.data().get(e).cloned().unwrap_or_else(Value::empty_double),
                    other => other.clone(),
                };
                data.push(element);
            }
        }
        Ok(Value::Struct(StructArray::from_column_major(
            dims, fields, data,
        )))
    }
}

/// Builtin `fieldnames`.
pub fn fieldnames(args: &[Value]) -> R {
    match first(args)? {
        Value::Struct(s) => {
            let data: Vec<Value> = s
                .fields()
                .iter()
                .map(|f| Value::Char(CharArray::row(f)))
                .collect();
            Ok(Value::Cell(CellArray::from_column_major(
                Dims::matrix(s.nfields(), 1),
                data,
            )))
        }
        Value::Table(t) => {
            let data: Vec<Value> = t
                .names
                .iter()
                .map(|n| Value::Char(CharArray::row(n)))
                .collect();
            Ok(Value::Cell(CellArray::from_column_major(
                Dims::matrix(t.names.len(), 1),
                data,
            )))
        }
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            "fieldnames: expected a struct or table",
        )),
    }
}

/// Builtin `isfield`.
pub fn isfield(args: &[Value]) -> R {
    let target = first(args)?;
    let has = |name: &str| -> bool {
        match target {
            Value::Struct(s) => s.slot_of(name).is_some(),
            Value::Table(t) => t.names.iter().any(|n| n == name),
            _ => false,
        }
    };
    match second(args)? {
        Value::Cell(c) => {
            let flags: Vec<bool> = c
                .data()
                .iter()
                .map(|v| match v {
                    Value::Char(a) => has(&a.as_string()),
                    Value::String(a) => has(a.data().first().map(String::as_str).unwrap_or("")),
                    _ => false,
                })
                .collect();
            Ok(Value::Logical(LogicalArray::from_column_major(
                c.dims().clone(),
                flags,
            )))
        }
        Value::String(a) if a.numel() != 1 => {
            let flags: Vec<bool> = a.data().iter().map(|s| has(s)).collect();
            Ok(Value::Logical(LogicalArray::from_column_major(
                a.dims().clone(),
                flags,
            )))
        }
        other => {
            let name = as_text(other, "isfield")?;
            Ok(Value::logical_scalar(has(&name)))
        }
    }
}

fn struct_any(args: &[Value], name: &str) -> Result<StructArray, AdytumError> {
    match first(args)? {
        Value::Struct(s) => Ok(s.clone()),
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            format!("{name}: expected a struct"),
        )),
    }
}

fn struct_of(args: &[Value], name: &str) -> Result<StructArray, AdytumError> {
    match first(args)? {
        Value::Struct(s) if s.numel() == 1 => Ok(s.clone()),
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            format!("{name}: expected a scalar struct"),
        )),
    }
}

/// Builtin `getfield`.
pub fn getfield(args: &[Value]) -> R {
    let s = struct_of(args, "getfield")?;
    let name = as_text(second(args)?, "getfield")?;
    let slot = s
        .slot_of(&name)
        .ok_or_else(|| rt_error("Adytum:NonExistentField", format!("no such field '{name}'")))?;
    Ok(s.data()[slot].clone())
}

/// Builtin `setfield`.
pub fn setfield(args: &[Value]) -> R {
    let mut s = struct_any(args, "setfield")?;
    let mut pos = 1;
    let mut elem = 0usize;
    while pos < args.len() {
        if let Value::Cell(subs) = &args[pos] {
            elem = struct_subscript(&s, subs)?;
            pos += 1;
        }
        let name = args
            .get(pos)
            .ok_or_else(|| rt_error("Adytum:InvalidCall", "setfield needs a field name"))?;
        let name = as_text(name, "setfield")?;
        pos += 1;
        let value = args
            .get(pos)
            .cloned()
            .ok_or_else(|| rt_error("Adytum:InvalidCall", "setfield needs a value"))?;
        pos += 1;
        let slot = s.field_slot(&name, s.numel());
        let nf = s.nfields();
        s.data_mut()[elem * nf + slot] = value;
    }
    if pos == 1 {
        return Err(rt_error(
            "Adytum:InvalidCall",
            "setfield needs a field name",
        ));
    }
    Ok(Value::Struct(s))
}

/// Resolves a `setfield` index cell (`{subs...}`) into a 0-based struct element.
fn struct_subscript(s: &StructArray, subs: &adytum_core::CellArray) -> Result<usize, AdytumError> {
    let mut idx = 0usize;
    if subs.numel() == 1 {
        idx = int_of(&subs.data()[0], "setfield")?;
    } else {
        let dims = s.dims().as_slice();
        let mut stride = 1usize;
        for (k, sub) in subs.data().iter().enumerate() {
            let size = dims.get(k).copied().unwrap_or(1);
            let n = int_of(sub, "setfield")?;
            if n < 1 || n > size {
                return Err(rt_error(
                    "Adytum:IndexOutOfBounds",
                    format!("setfield: subscript ({n}) out of bounds for dimension {size}"),
                ));
            }
            idx += (n - 1) * stride;
            stride *= size;
        }
    }
    if idx < 1 || idx > s.numel() {
        return Err(rt_error(
            "Adytum:IndexOutOfBounds",
            format!(
                "setfield: index ({idx}) out of bounds; struct has {} elements",
                s.numel()
            ),
        ));
    }
    Ok(idx - 1)
}

/// Builtin `rmfield`.
pub fn rmfield(args: &[Value]) -> R {
    let s = struct_any(args, "rmfield")?;
    let names: Vec<String> = match second(args)? {
        Value::Cell(c) => c
            .data()
            .iter()
            .map(|v| as_text(v, "rmfield"))
            .collect::<Result<Vec<_>, _>>()?,
        Value::String(a) => a.data().to_vec(),
        other => vec![as_text(other, "rmfield")?],
    };
    let mut remove_slots: Vec<usize> = Vec::new();
    for name in &names {
        let slot = s.slot_of(name).ok_or_else(|| {
            rt_error("Adytum:NonExistentField", format!("no such field '{name}'"))
        })?;
        if !remove_slots.contains(&slot) {
            remove_slots.push(slot);
        }
    }
    let fields: Vec<String> = s
        .fields()
        .iter()
        .enumerate()
        .filter(|(i, _)| !remove_slots.contains(i))
        .map(|(_, f)| f.clone())
        .collect();
    let nf = s.nfields();
    let mut data = Vec::new();
    for e in 0..s.numel() {
        for (i, _) in s.fields().iter().enumerate() {
            if !remove_slots.contains(&i) {
                data.push(s.data()[e * nf + i].clone());
            }
        }
    }
    Ok(Value::Struct(StructArray::from_column_major(
        s.dims().clone(),
        fields,
        data,
    )))
}

/// Builtin `orderfields`.
pub fn orderfields(args: &[Value]) -> R {
    let s = struct_of(args, "orderfields")?;
    let order: Vec<usize> = if let Some(spec) = args.get(1) {
        let wanted: Vec<String> = match spec {
            Value::Cell(c) => c
                .data()
                .iter()
                .map(|v| as_text(v, "orderfields"))
                .collect::<Result<Vec<_>, _>>()?,
            Value::String(a) => a.data().to_vec(),
            Value::Struct(s2) => s2.fields().to_vec(),
            other => vec![as_text(other, "orderfields")?],
        };
        if wanted.len() != s.nfields() {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "orderfields: field order must list every field exactly once",
            ));
        }
        let mut idx = Vec::with_capacity(wanted.len());
        for name in &wanted {
            let slot = s.slot_of(name).ok_or_else(|| {
                rt_error(
                    "Adytum:NonExistentField",
                    format!("orderfields: no such field '{name}'"),
                )
            })?;
            if idx.contains(&slot) {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    "orderfields: duplicate field in order",
                ));
            }
            idx.push(slot);
        }
        idx
    } else {
        let mut ord: Vec<usize> = (0..s.nfields()).collect();
        ord.sort_by(|&a, &b| s.fields()[a].cmp(&s.fields()[b]));
        ord
    };
    let fields: Vec<String> = order.iter().map(|&i| s.fields()[i].clone()).collect();
    let nf = s.nfields();
    let mut data = Vec::new();
    for e in 0..s.numel() {
        for &i in &order {
            data.push(s.data()[e * nf + i].clone());
        }
    }
    Ok(Value::Struct(StructArray::from_column_major(
        s.dims().clone(),
        fields,
        data,
    )))
}

/// Builtin `cell2struct`.
pub fn cell2struct(args: &[Value]) -> R {
    let cell = match first(args)? {
        Value::Cell(c) => c.clone(),
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "cell2struct: expected a cell array",
            ));
        }
    };
    let names_cell = match args.get(1) {
        Some(Value::Cell(c)) => c.clone(),
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "cell2struct: expected a field-name cell",
            ));
        }
    };
    let fields: Vec<String> = names_cell
        .data()
        .iter()
        .map(|v| as_text(v, "cell2struct"))
        .collect::<Result<_, _>>()?;
    let dim = args.get(2).and_then(Value::as_f64).unwrap_or(1.0).round() as usize;
    let dims = cell.dims().clone();
    let rows = dims.rows();
    let cols = dims.cols();
    if dims.ndims() > 2 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "cell2struct: only 2-D cell arrays are supported",
        ));
    }
    let nfields = fields.len();
    let mut data = Vec::with_capacity(cell.numel());
    let out_dims;
    if dim == 1 {
        if rows != nfields {
            return Err(rt_error(
                "Adytum:DimensionsMismatch",
                "cell2struct: size(C,1) must equal number of fields",
            ));
        }
        out_dims = Dims::matrix(1, cols);
        for j in 0..cols {
            for f in 0..nfields {
                data.push(cell.data()[f + j * rows].clone());
            }
        }
    } else if dim == 2 {
        if cols != nfields {
            return Err(rt_error(
                "Adytum:DimensionsMismatch",
                "cell2struct: size(C,2) must equal number of fields",
            ));
        }
        out_dims = Dims::matrix(rows, 1);
        for i in 0..rows {
            for f in 0..nfields {
                data.push(cell.data()[i + f * rows].clone());
            }
        }
    } else {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "cell2struct: dim must be 1 or 2",
        ));
    }
    Ok(Value::Struct(StructArray::from_column_major(
        out_dims, fields, data,
    )))
}

/// Builtin `struct2cell`.
pub fn struct2cell(args: &[Value]) -> R {
    let s = match first(args)? {
        Value::Struct(s) => s.clone(),
        _ => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "struct2cell: expected a struct",
            ));
        }
    };
    let data: Vec<Value> = s.data().to_vec();
    let dims = if s.numel() == 1 {
        Dims::matrix(s.nfields(), 1)
    } else {
        Dims::new(vec![s.nfields(), s.dims().rows(), s.dims().cols()])
    };
    Ok(Value::Cell(CellArray::from_column_major(dims, data)))
}

// ---------------------------------------------------------------------------
// Environment
// ---------------------------------------------------------------------------

/// Builtin `exist_fn`.
pub fn exist_fn(args: &[Value]) -> R {
    let name = as_text(first(args)?, "exist")?;
    if crate::is_builtin(&name) {
        return Ok(Value::scalar(5.0));
    }
    let path = std::path::Path::new(&name);
    if path.is_dir() {
        return Ok(Value::scalar(7.0));
    }
    if path.is_file() {
        return Ok(Value::scalar(2.0));
    }
    Ok(Value::scalar(0.0))
}

/// Builtin `pwd_fn`.
pub fn pwd_fn(_args: &[Value]) -> R {
    let cwd = std::env::current_dir().unwrap_or_default();
    Ok(Value::Char(CharArray::row(&cwd.to_string_lossy())))
}

/// Builtin `cd_fn`.
pub fn cd_fn(args: &[Value]) -> R {
    let target = as_text(first(args)?, "cd")?;
    std::env::set_current_dir(&target)
        .map_err(|e| rt_error("Adytum:Io", format!("cd: cannot change to '{target}': {e}")))?;
    Ok(Value::Char(CharArray::row(&target)))
}

/// Builtin `filesep`.
pub fn filesep(_args: &[Value]) -> R {
    Ok(Value::Char(CharArray::row("/")))
}

/// Builtin `fullfile`.
pub fn fullfile(args: &[Value]) -> R {
    let parts: Vec<String> = args
        .iter()
        .map(|v| as_text(v, "fullfile"))
        .collect::<Result<_, _>>()?;
    let joined = parts.join("/");
    Ok(Value::Char(CharArray::row(&joined)))
}

/// Builtin `which_fn`.
pub fn which_fn(args: &[Value]) -> R {
    let name = as_text(first(args)?, "which")?;
    if crate::is_builtin(&name) {
        Ok(Value::Char(CharArray::row(&format!(
            "{name} is a built-in function"
        ))))
    } else {
        Ok(Value::Char(CharArray::row(&format!("'{name}' not found"))))
    }
}

/// Builtin `path_fn`.
pub fn path_fn(_args: &[Value]) -> R {
    Ok(Value::Char(CharArray::row("")))
}

/// Builtin `addpath`.
pub fn addpath(_args: &[Value]) -> R {
    Ok(Value::Char(CharArray::row("")))
}

/// Builtin `rmpath`.
pub fn rmpath(_args: &[Value]) -> R {
    Ok(Value::Char(CharArray::row("")))
}

#[allow(unused_imports)]
use adytum_core::Promoted as _PromotedUnused;

/// Builtin `magic`: magic square of order `n`.
///
/// Odd orders use the Siamese method; doubly even orders complement the
/// 4x4-block pattern; singly even (n = 4k + 2) uses Kraitchik's block method
/// (odd base square of order h = n/2, four shifted quadrants, then the
/// column interchanges that restore equal row/column sums).
pub fn magic(args: &[Value]) -> R {
    let n = int_of(first(args)?, "magic")?;
    if n == 0 {
        return Ok(Value::Double(NumericArray::zeros(Dims::empty())));
    }
    let mut m = vec![0.0; n * n];
    if n == 1 {
        m[0] = 1.0;
    } else if n == 2 {
        m = vec![4.0, 3.0, 2.0, 1.0];
    } else if n % 2 == 1 {
        m = magic_odd(n);
    } else if n % 4 == 0 {
        let nn = (n * n) as f64;
        for r in 0..n {
            for c in 0..n {
                let x = (r * n + c + 1) as f64;
                let pattern = (r % 4 == c % 4) || ((r % 4) + (c % 4) == 3);
                m[r + c * n] = if pattern { nn + 1.0 - x } else { x };
            }
        }
    } else {
        // Singly even: Kraitchik's method.
        let h = n / 2;
        let k = (n - 2) / 4;
        let j = magic_odd(h);
        let hh = (h * h) as f64;
        let mut mm = vec![0.0; n * n];
        for r in 0..h {
            for c in 0..h {
                let v = j[r + c * h];
                mm[r + c * n] = v;
                mm[r + (c + h) * n] = v + 2.0 * hh;
                mm[r + h + c * n] = v + 3.0 * hh;
                mm[r + h + (c + h) * n] = v + hh;
            }
        }
        let mid = h / 2;
        for r in 0..h {
            // Left half: swap columns 0..k-1, except in the middle row where
            // the swapped block shifts to columns 1..=k.
            let cols: Vec<usize> = if r == mid {
                (1..=k).collect()
            } else {
                (0..k).collect()
            };
            for c in cols {
                mm.swap(r + c * n, r + h + c * n);
            }
            // Right half: swap the last k-1 columns between B and D.
            for c in (h - (k - 1))..h {
                mm.swap(r + (c + h) * n, r + h + (c + h) * n);
            }
        }
        m = mm;
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::matrix(n, n),
        m,
    )))
}

fn magic_odd(n: usize) -> Vec<f64> {
    let mut m = vec![0.0; n * n];
    let mut r = 0usize;
    let mut c = n / 2;
    for k in 1..=n * n {
        m[r + c * n] = k as f64;
        let nr = (r + n - 1) % n;
        let nc = (c + 1) % n;
        if m[nr + nc * n] != 0.0 {
            r = (r + 1) % n;
        } else {
            r = nr;
            c = nc;
        }
    }
    m
}

/// Builtin `cumprod`: running product along the first non-singleton dimension.
pub fn cumprod(args: &[Value]) -> R {
    if let Some(v) = args.get(1) {
        if matches!(v, Value::Char(_) | Value::String(_)) {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "cumprod does not support nan flags such as 'omitnan'",
            ));
        }
    }
    if let Value::Int(a) = first(args)? {
        let dims = a.dims().clone();
        let dim = args
            .get(1)
            .and_then(Value::as_f64)
            .map(|d| d.max(1.0) as usize)
            .unwrap_or_else(|| cdefault_dim(&dims));
        let mut shape: Vec<usize> = dims.as_slice().to_vec();
        let nd = shape.len().max(dim).max(2);
        shape.resize(nd, 1);
        let d = dim - 1;
        let len = shape[d];
        let stride: usize = shape[..d].iter().product::<usize>();
        let outer: usize = shape[d + 1..].iter().product::<usize>();
        let mut out = vec![0i64; a.data().len()];
        for o in 0..outer {
            for s2 in 0..stride {
                let mut acc = 1i64;
                for k in 0..len {
                    let idx = o * stride * len + k * stride + s2;
                    acc = acc.saturating_mul(a.data()[idx]);
                    out[idx] = acc;
                }
            }
        }
        return Ok(Value::Int(IntArray::from_column_major_saturating(
            a.kind(),
            Dims::new(shape),
            out,
        )));
    }
    if let Value::Complex(a) = first(args)? {
        let dims = a.dims().clone();
        let data = a.data().to_vec();
        if let Some(dim) = args.get(1).and_then(|v| v.as_f64()) {
            let dim = dim.max(1.0) as usize;
            let mut shape: Vec<usize> = dims.as_slice().to_vec();
            let nd = shape.len().max(dim).max(2);
            shape.resize(nd, 1);
            let d = dim - 1;
            let len = shape[d];
            let stride: usize = shape[..d].iter().product::<usize>();
            let outer: usize = shape[d + 1..].iter().product::<usize>();
            let mut out = vec![Complex::default(); data.len()];
            for o in 0..outer {
                for s2 in 0..stride {
                    let mut acc = Complex::new(1.0, 0.0);
                    for k in 0..len {
                        let idx = o * stride * len + k * stride + s2;
                        acc = complex_cmul(acc, data[idx]);
                        out[idx] = acc;
                    }
                }
            }
            return Ok(cvalue(Dims::new(shape), out));
        }
        let dim = cdefault_dim(&dims);
        let mut shape: Vec<usize> = dims.as_slice().to_vec();
        let nd = shape.len().max(dim).max(2);
        shape.resize(nd, 1);
        let d = dim - 1;
        let len = shape[d];
        let stride: usize = shape[..d].iter().product::<usize>();
        let outer: usize = shape[d + 1..].iter().product::<usize>();
        let mut out = vec![Complex::default(); data.len()];
        for o in 0..outer {
            for s2 in 0..stride {
                let mut acc = Complex::new(1.0, 0.0);
                for k in 0..len {
                    let idx = o * stride * len + k * stride + s2;
                    acc = complex_cmul(acc, data[idx]);
                    out[idx] = acc;
                }
            }
        }
        return Ok(cvalue(Dims::new(shape), out));
    }
    let (dims, data) = real_data(first(args)?)?;
    if let Some(dim) = args.get(1).and_then(|v| v.as_f64()) {
        let dim = dim.max(1.0) as usize;
        let mut shape: Vec<usize> = dims.as_slice().to_vec();
        let nd = shape.len().max(dim).max(2);
        shape.resize(nd, 1);
        let d = dim - 1;
        let len = shape[d];
        let stride: usize = shape[..d].iter().product::<usize>();
        let outer: usize = shape[d + 1..].iter().product::<usize>();
        let mut out = vec![0.0; data.len()];
        for o in 0..outer {
            for s2 in 0..stride {
                let mut acc = 1.0;
                for k in 0..len {
                    let idx = o * stride * len + k * stride + s2;
                    acc *= data[idx];
                    out[idx] = acc;
                }
            }
        }
        return Ok(Value::Double(NumericArray::from_column_major(
            Dims::new(shape),
            out,
        )));
    }
    let rows = dims.rows();
    let cols = dims.cols();
    let mut out = vec![0.0; data.len()];
    if rows == 1 {
        let mut acc = 1.0;
        for c in 0..cols {
            acc *= data[c];
            out[c] = acc;
        }
    } else {
        for c in 0..cols {
            let mut acc = 1.0;
            for r in 0..rows {
                acc *= data[r + c * rows];
                out[r + c * rows] = acc;
            }
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(dims, out)))
}

/// Builtin `diff(X[, n[, dim]])`: nth differences (preserving integer classes).
pub fn diff(args: &[Value]) -> R {
    let value = first(args)?;
    let int_kind = match value {
        Value::Int(a) => Some(a.kind()),
        _ => None,
    };
    let dims = value.dims();
    let order = args
        .get(1)
        .and_then(Value::as_f64)
        .map(|x| x.max(0.0).round() as usize)
        .unwrap_or(1);
    let dim = args
        .get(2)
        .and_then(Value::as_f64)
        .map(|x| x.max(1.0).round() as usize)
        .unwrap_or_else(|| {
            dims.as_slice()
                .iter()
                .position(|&d| d != 1)
                .map(|i| i + 1)
                .unwrap_or(1)
        });
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let stride: usize = shape[..d].iter().product::<usize>();
    let mut len = shape[d];
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    if let Some(kind) = int_kind {
        let Value::Int(a) = value else { unreachable!() };
        let mut data: Vec<i64> = a.data().to_vec();
        for _ in 0..order {
            if len <= 1 {
                shape[d] = 0;
                data.clear();
                break;
            }
            let new_len = len - 1;
            let mut out = vec![0i64; stride * new_len * outer];
            for o in 0..outer {
                for s2 in 0..stride {
                    for k in 0..new_len {
                        let src = o * stride * len + k * stride + s2;
                        let dst = o * stride * new_len + k * stride + s2;
                        out[dst] = data[src + stride].saturating_sub(data[src]);
                    }
                }
            }
            data = out;
            len = new_len;
            shape[d] = new_len;
        }
        return Ok(Value::Int(IntArray::from_column_major_saturating(
            kind,
            Dims::new(shape),
            data,
        )));
    }
    let (_, mut data) = real_data(value)?;
    for _ in 0..order {
        if len <= 1 {
            shape[d] = 0;
            data.clear();
            break;
        }
        let new_len = len - 1;
        let mut out = vec![0.0f64; stride * new_len * outer];
        for o in 0..outer {
            for s2 in 0..stride {
                for k in 0..new_len {
                    let src = o * stride * len + k * stride + s2;
                    let dst = o * stride * new_len + k * stride + s2;
                    out[dst] = data[src + stride] - data[src];
                }
            }
        }
        data = out;
        len = new_len;
        shape[d] = new_len;
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::new(shape),
        data,
    )))
}

/// Builtin `xor`: logical exclusive or, elementwise with broadcasting.
pub fn xor(args: &[Value]) -> R {
    let a = first(args)?;
    let b = second(args)?;
    let flags = |v: &Value| -> Result<(Dims, Vec<bool>), AdytumError> {
        let (d, data) = real_data(v)?;
        Ok((d, data.into_iter().map(|x| x != 0.0).collect()))
    };
    let (da, va) = flags(a)?;
    let (db, vb) = flags(b)?;
    let res = broadcast_shape(&da, &db)?;
    let n = res.numel();
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let x = va[bcast_index(i, &res, &da)];
        let y = vb[bcast_index(i, &res, &db)];
        out.push(x != y);
    }
    Ok(Value::Logical(LogicalArray::from_column_major(res, out)))
}

fn broadcast_shape(a: &Dims, b: &Dims) -> Result<Dims, AdytumError> {
    let nd = a.ndims().max(b.ndims());
    let mut dims = Vec::with_capacity(nd);
    for k in 0..nd {
        let x = a.as_slice().get(k).copied().unwrap_or(1);
        let y = b.as_slice().get(k).copied().unwrap_or(1);
        if x == y {
            dims.push(x);
        } else if x == 1 {
            dims.push(y);
        } else if y == 1 {
            dims.push(x);
        } else {
            return Err(rt_error(
                "Adytum:DimensionsMismatch",
                "operands could not be broadcast",
            ));
        }
    }
    Ok(Dims::new(dims))
}

fn bcast_index(idx: usize, res: &Dims, src: &Dims) -> usize {
    let mut remaining = idx;
    let mut out = 0usize;
    let mut stride = 1usize;
    for k in 0..res.ndims() {
        let rdim = res.as_slice()[k];
        let coord = if rdim == 0 { 0 } else { remaining % rdim };
        remaining /= rdim.max(1);
        let sdim = src.as_slice().get(k).copied().unwrap_or(1);
        if sdim > 1 {
            out += coord.min(sdim - 1) * stride;
        }
        stride *= sdim;
    }
    out
}

/// Builtin `median` for real vectors/matrices.
pub fn median(args: &[Value]) -> R {
    let opts = crate::parse_reduce_opts(args, 1)?;
    if first(args)?.numel() == 0 && opts.dim.is_none() && !opts.all {
        return Ok(Value::scalar(f64::NAN));
    }
    if let Value::Complex(a) = first(args)? {
        let dims = a.dims().clone();
        let data = a.data().to_vec();
        let med = |v: Vec<Complex>| -> Complex {
            let vals: Vec<Complex> = if opts.omitnan {
                v.into_iter()
                    .filter(|z| !(z.re.is_nan() || z.im.is_nan()))
                    .collect()
            } else {
                v
            };
            if vals.is_empty() {
                return Complex::new(f64::NAN, 0.0);
            }
            cmedian(vals)
        };
        if opts.all {
            return Ok(Value::complex_scalar(med(data)));
        }
        let dim = opts.dim.unwrap_or_else(|| cdefault_dim(&dims));
        let (out_dims, slices) = along_dim_complex(&dims, &data, dim);
        let out: Vec<Complex> = slices.into_iter().map(med).collect();
        return Ok(cvalue(out_dims, out));
    }
    let (dims, data) = real_data(first(args)?)?;
    let rows = dims.rows();
    let cols = dims.cols();
    let med = |v: Vec<f64>| -> f64 {
        let mut v: Vec<f64> = if opts.omitnan {
            v.into_iter().filter(|x| !x.is_nan()).collect()
        } else {
            v
        };
        if v.is_empty() {
            return f64::NAN;
        }
        v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let n = v.len();
        if n % 2 == 1 {
            v[n / 2]
        } else {
            (v[n / 2 - 1] + v[n / 2]) / 2.0
        }
    };
    if opts.all {
        return Ok(Value::scalar(med(data)));
    }
    if let Some(dim) = opts.dim {
        let (out_dims, slices) = along_dim(&dims, &data, dim);
        let out: Vec<f64> = slices.into_iter().map(med).collect();
        return Ok(Value::Double(NumericArray::from_column_major(
            out_dims, out,
        )));
    }
    if rows == 1 || cols == 1 {
        return Ok(Value::scalar(med(data)));
    }
    let mut out = Vec::with_capacity(cols);
    for c in 0..cols {
        out.push(med(data[c * rows..(c + 1) * rows].to_vec()));
    }
    Ok(row(out))
}

fn parse_var_args(args: &[Value]) -> Result<(crate::ReduceOpts, f64), AdytumError> {
    // std/var(X, weight, dim) with weight in {0, 1}; flags ('all', 'omitnan',
    // 'includenan') may appear anywhere after X.
    let mut opts = crate::ReduceOpts::default();
    let mut weight = 0.0f64;
    let mut seen_weight = false;
    for v in &args[1..] {
        match v {
            Value::Char(_) | Value::String(_) => {
                let one = crate::parse_reduce_opts(std::slice::from_ref(v), 0)?;
                if one.all {
                    opts.all = true;
                }
                if one.nan_flag.is_some() {
                    opts.nan_flag = one.nan_flag;
                    opts.omitnan = one.omitnan;
                }
            }
            Value::Double(a) if a.numel() == 0 => {}
            _ => {
                if let Some(x) = v.as_f64() {
                    if !seen_weight && (x == 0.0 || x == 1.0) {
                        weight = x;
                        seen_weight = true;
                    } else {
                        if !x.is_finite() || x < 1.0 || (x - x.round()).abs() > 1e-12 {
                            return Err(rt_error(
                                "Adytum:InvalidArgument",
                                "dim must be a positive integer",
                            ));
                        }
                        opts.dim = Some(x.round() as usize);
                    }
                } else {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "std/var options must be weight/dim scalars or flags",
                    ));
                }
            }
        }
    }
    if opts.dim.is_some() && opts.all {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "cannot combine 'all' with a reduction dimension",
        ));
    }
    Ok((opts, weight))
}

/// Builtin `std` / `var` (normalized by N-1).
pub fn var_std(name: &str, args: &[Value]) -> R {
    let (opts, weight) = parse_var_args(args)?;
    if first(args)?.numel() == 0 && opts.dim.is_none() && !opts.all {
        return Ok(Value::scalar(f64::NAN));
    }
    if let Value::Complex(a) = first(args)? {
        let dims = a.dims().clone();
        let data = a.data().to_vec();
        let compute = |v: &[Complex]| -> f64 {
            let vals: Vec<Complex> = if opts.omitnan {
                v.iter()
                    .cloned()
                    .filter(|z| !(z.re.is_nan() || z.im.is_nan()))
                    .collect()
            } else {
                v.to_vec()
            };
            let n = vals.len();
            if n == 0 {
                return f64::NAN;
            }
            if n == 1 {
                return 0.0;
            }
            let mean = vals
                .iter()
                .fold(Complex::default(), |acc, &z| acc + z)
                .scale(1.0 / n as f64);
            let ss: f64 = vals
                .iter()
                .map(|&z| {
                    let d = z - mean;
                    d.abs().powi(2)
                })
                .sum();
            let denom = if weight != 0.0 {
                n as f64
            } else {
                n as f64 - 1.0
            };
            let var = ss / denom;
            if name == "std" { var.sqrt() } else { var }
        };
        if opts.all {
            return Ok(Value::scalar(compute(&data)));
        }
        let dim = opts.dim.unwrap_or_else(|| cdefault_dim(&dims));
        let (out_dims, slices) = along_dim_complex(&dims, &data, dim);
        let out: Vec<f64> = slices.iter().map(|v| compute(v)).collect();
        return Ok(Value::Double(NumericArray::from_column_major(
            out_dims, out,
        )));
    }
    let (dims, data) = real_data(first(args)?)?;
    let compute = |v: &[f64]| -> f64 {
        let vals: Vec<f64> = if opts.omitnan {
            v.iter().cloned().filter(|x| !x.is_nan()).collect()
        } else {
            v.to_vec()
        };
        let n = vals.len();
        if n == 0 {
            return f64::NAN;
        }
        if n == 1 {
            return 0.0;
        }
        let mean = vals.iter().sum::<f64>() / n as f64;
        let ss: f64 = vals.iter().map(|x| (x - mean) * (x - mean)).sum();
        let denom = if weight != 0.0 {
            n as f64
        } else {
            n as f64 - 1.0
        };
        let var = ss / denom;
        if name == "std" { var.sqrt() } else { var }
    };
    if opts.all {
        return Ok(Value::scalar(compute(&data)));
    }
    let dim = opts.dim.unwrap_or_else(|| {
        dims.as_slice()
            .iter()
            .position(|&d| d != 1)
            .map(|i| i + 1)
            .unwrap_or(1)
    });
    let (out_dims, slices) = along_dim(&dims, &data, dim);
    let out: Vec<f64> = slices.iter().map(|v| compute(v)).collect();
    Ok(Value::Double(NumericArray::from_column_major(
        out_dims, out,
    )))
}

/// Builtin `ismatrix`: true for 2-D values (including 1×1, 1×n, n×1).
pub fn ismatrix(args: &[Value]) -> R {
    let d = first(args)?.dims();
    Ok(Value::logical_scalar(d.ndims() == 2))
}

/// Builtin `isequaln`: like `isequal` but NaN compares equal to NaN.
pub fn isequaln(args: &[Value]) -> R {
    if args.len() < 2 {
        return Err(rt_error(
            "Adytum:InvalidCall",
            "isequaln needs at least two arguments",
        ));
    }
    let equal = |a: &Value, b: &Value| -> bool {
        if a == b {
            return true;
        }
        // NaN-equal elementwise comparison for numeric arrays of same shape.
        let same_shape = a.dims().as_slice() == b.dims().as_slice()
            || (a.dims().numel() == 1 && b.dims().numel() == 1);
        if !same_shape {
            return false;
        }
        match (real_data(a), real_data(b)) {
            (Ok((_, va)), Ok((_, vb))) if va.len() == vb.len() => va
                .iter()
                .zip(vb.iter())
                .all(|(x, y)| (x.is_nan() && y.is_nan()) || x == y),
            _ => false,
        }
    };
    Ok(Value::logical_scalar(
        args.windows(2).all(|w| equal(&w[0], &w[1])),
    ))
}

/// Builtin `str2func`: builds a function handle from a name or `@name`
/// (anonymous expressions like `@(x) x+1` are handled by the VM, which can
/// compile them).
pub fn str2func(args: &[Value]) -> R {
    let text = as_text(first(args)?, "str2func")?;
    let name = text.trim().trim_start_matches('@').to_string();
    Ok(Value::Handle(adytum_core::FunctionHandle::Named(name)))
}

/// Builtin `func2str`: renders a handle as source text.
pub fn func2str(args: &[Value]) -> R {
    match first(args)? {
        Value::Handle(adytum_core::FunctionHandle::Named(name)) => {
            Ok(Value::Char(CharArray::row(&format!("@{name}"))))
        }
        Value::Handle(adytum_core::FunctionHandle::Anon { text, .. }) => {
            let rendered = if text.is_empty() {
                "@anonymous"
            } else {
                text.as_str()
            };
            Ok(Value::Char(CharArray::row(rendered)))
        }
        other => Err(rt_error(
            "Adytum:InvalidArgument",
            format!(
                "func2str: expected a function handle, got {}",
                other.class_name()
            ),
        )),
    }
}

/// Builtin `not` / `and` / `or` function forms.
pub fn logic_fn(name: &str, args: &[Value]) -> R {
    let truthy = |v: &Value| -> Result<(Dims, Vec<bool>), AdytumError> {
        let (d, data) = real_data(v)?;
        Ok((d, data.into_iter().map(|x| x != 0.0).collect()))
    };
    match name {
        "not" => {
            let (d, v) = truthy(first(args)?)?;
            Ok(Value::Logical(LogicalArray::from_column_major(
                d,
                v.into_iter().map(|b| !b).collect(),
            )))
        }
        _ => {
            let (da, va) = truthy(first(args)?)?;
            let (db, vb) = truthy(second(args)?)?;
            let res = broadcast_shape(&da, &db)?;
            let n = res.numel();
            let mut out = Vec::with_capacity(n);
            for i in 0..n {
                let x = va[bcast_index(i, &res, &da)];
                let y = vb[bcast_index(i, &res, &db)];
                out.push(match name {
                    "and" => x && y,
                    "xor" => x != y,
                    _ => x || y,
                });
            }
            Ok(Value::Logical(LogicalArray::from_column_major(res, out)))
        }
    }
}

/// Builtin `mode`: most frequent value (smallest on ties).
pub fn mode_fn(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    let vals: Vec<f64> = if dims.rows() == 1 || dims.cols() == 1 {
        let mut best = f64::NAN;
        let mut best_count = 0usize;
        for &x in &data {
            let count = data.iter().filter(|&&y| y == x).count();
            if count > best_count || (count == best_count && x < best) {
                best = x;
                best_count = count;
            }
        }
        return Ok(Value::scalar(best));
    } else {
        let rows = dims.rows();
        let cols = dims.cols();
        let mut out = Vec::with_capacity(cols);
        for c in 0..cols {
            let column = &data[c * rows..(c + 1) * rows];
            let mut best = f64::NAN;
            let mut best_count = 0;
            for &x in column {
                let count = column.iter().filter(|&&y| y == x).count();
                if count > best_count || (count == best_count && x < best) {
                    best = x;
                    best_count = count;
                }
            }
            out.push(best);
        }
        out
    };
    let _ = vals;
    Ok(row(vals))
}

/// Builtin `toeplitz`: constant-diagonal matrix from a column (and row).
pub fn toeplitz(args: &[Value]) -> R {
    let (cdims, c) = real_data(first(args)?)?;
    let r: Vec<f64> = match args.get(1) {
        Some(v) => real_data(v)?.1,
        None => c.clone(),
    };
    let m = cdims.numel();
    let n = r.len();
    let mut out = vec![0.0; m * n];
    for j in 0..n {
        for i in 0..m {
            out[i + j * m] = if j >= i { r[j - i] } else { c[i - j] };
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::matrix(m, n),
        out,
    )))
}

/// Builtin `nextpow2`: smallest p with 2^p >= |x|, a vector for vectors.
pub fn nextpow2(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    let vals: Vec<f64> = data
        .iter()
        .map(|&x| {
            if x == 0.0 {
                0.0
            } else {
                (x.abs().log2()).ceil()
            }
        })
        .collect();
    let _ = dims;
    Ok(row(vals))
}

fn bit_ints(value: &Value) -> Result<Vec<i64>, AdytumError> {
    let (_, data) = real_data(value)?;
    Ok(data.iter().map(|&x| x as i64).collect())
}

/// Bitwise builtins (`bitand bitor bitxor bitshift bitcmp`).
pub fn bit_op(name: &str, args: &[Value]) -> R {
    let first_val = first(args)?;
    let int_kind = match first_val {
        Value::Int(a) => Some(a.kind()),
        _ => None,
    };
    let dims = first_val.dims();
    let a = bit_ints(first_val)?;
    let n = a.len();
    let mut out = Vec::with_capacity(n);
    match name {
        "bitcmp" => {
            let width = match args.get(1) {
                Some(v) => v.as_f64().unwrap_or(64.0) as u32,
                None => 64,
            };
            for &x in &a {
                let mask = if width >= 64 {
                    i64::MAX
                } else {
                    (1i64 << width) - 1
                };
                out.push(!x & mask);
            }
        }
        _ => {
            let b = bit_ints(second(args)?)?;
            let shift = args.get(1).and_then(Value::as_f64).unwrap_or(0.0) as i64;
            for (i, &x) in a.iter().enumerate() {
                let y = if b.len() == 1 {
                    b[0]
                } else {
                    *b.get(i).unwrap_or(&0)
                };
                out.push(match name {
                    "bitand" => x & y,
                    "bitor" => x | y,
                    "bitxor" => x ^ y,
                    _ => {
                        if shift >= 0 {
                            x << shift
                        } else {
                            x >> (-shift)
                        }
                    }
                });
            }
        }
    }
    if let Some(kind) = int_kind {
        let min = kind.min();
        let max = kind.max();
        let is_signed = min < 0;
        let wrapped: Vec<i64> = out
            .iter()
            .map(|&x| {
                if x >= min && x <= max {
                    x
                } else if is_signed {
                    // Signed overflow saturates to the class limit.
                    x.clamp(min, max)
                } else {
                    // Unsigned bit shifts discard bits beyond the word width.
                    let bits = if max <= u8::MAX as i64 {
                        8
                    } else if max <= u16::MAX as i64 {
                        16
                    } else if max <= u32::MAX as i64 {
                        32
                    } else {
                        64
                    };
                    let mask: i64 = if bits == 64 {
                        i64::MAX
                    } else {
                        (1i64 << bits) - 1
                    };
                    x & mask
                }
            })
            .collect();
        return Ok(Value::Int(
            adytum_core::IntArray::from_column_major_saturating(kind, dims, wrapped),
        ));
    }
    Ok(Value::Double(NumericArray::from_column_major(
        dims,
        out.into_iter().map(|x| x as f64).collect(),
    )))
}

/// Builtin `strvcat`: vertical concatenation of char rows padded to width.
pub fn strvcat(args: &[Value]) -> R {
    let mut rows: Vec<String> = Vec::new();
    for arg in args {
        match arg {
            Value::Char(a) => {
                let text = a.as_string();
                if a.dims().rows() <= 1 {
                    rows.push(text);
                } else {
                    rows.extend(text.split('\n').map(str::to_string));
                }
            }
            Value::String(a) => rows.extend(a.data().iter().cloned()),
            _ => {}
        }
    }
    let width = rows
        .iter()
        .map(|r| r.encode_utf16().count())
        .max()
        .unwrap_or(0);
    let nrows = rows.len();
    let mut units = vec![b' ' as u16; nrows * width];
    for (r, text) in rows.iter().enumerate() {
        for (j, u) in text.encode_utf16().enumerate() {
            units[r + j * nrows] = u;
        }
    }
    Ok(Value::Char(CharArray::from_column_major(
        Dims::matrix(nrows, width),
        units,
    )))
}

/// Builtin `strings`: array of empty string elements.
pub fn strings_fn(args: &[Value]) -> R {
    let dims = if args.is_empty() {
        Dims::scalar()
    } else if args.len() == 1 {
        let n = args[0].as_f64().unwrap_or(1.0) as usize;
        Dims::matrix(n, n)
    } else {
        let d: Vec<usize> = args
            .iter()
            .map(|v| v.as_f64().unwrap_or(1.0) as usize)
            .collect();
        Dims::new(d)
    };
    let n = dims.numel();
    Ok(Value::String(adytum_core::StringArray::from_column_major(
        dims,
        vec![String::new(); n],
    )))
}

/// Builtin `mustBe*` validators: raise `Adytum:InvalidArgument` on failure.
pub fn must_be(name: &str, args: &[Value]) -> R {
    let value = first(args)?;
    let fail = |what: &str| -> AdytumError {
        rt_error("Adytum:InvalidArgument", format!("Value must be {what}."))
    };
    let (dims, data) = real_data(value)?;
    match name {
        "mustBePositive" => {
            if data.iter().any(|&x| x.is_nan() || x <= 0.0) {
                return Err(fail("positive"));
            }
        }
        "mustBeNonnegative" => {
            if data.iter().any(|&x| x < 0.0) {
                return Err(fail("nonnegative"));
            }
        }
        "mustBeInteger" => {
            if data.iter().any(|&x| !x.is_finite() || x.fract() != 0.0) {
                return Err(fail("integer"));
            }
        }
        "mustBeNumeric" => {
            if !value.is_numeric() {
                return Err(fail("numeric"));
            }
        }
        "mustBeFinite" => {
            if data.iter().any(|&x| !x.is_finite()) {
                return Err(fail("finite"));
            }
        }
        "mustBeReal" => {
            if matches!(value, Value::Complex(_)) {
                return Err(fail("real"));
            }
        }
        "mustBeScalarOrEmpty" => {
            if dims.numel() > 1 {
                return Err(fail("scalar or empty"));
            }
        }
        "mustBeMember" => {
            let allowed = args
                .get(1)
                .map(|v| real_data(v).map(|(_, d)| d))
                .transpose()?
                .unwrap_or_default();
            if data.iter().any(|x| !allowed.contains(x)) {
                return Err(fail("a member of the allowed set"));
            }
        }
        _ => {}
    }
    Ok(Value::empty_double())
}

/// Builtin `validateattributes`: minimal check of class and numeric attributes.
pub fn validate_attributes(args: &[Value]) -> R {
    let value = first(args)?;
    // classes cell (arg 2) and attributes cell (arg 3) are accepted loosely.
    let classes: Vec<String> = match args.get(1) {
        Some(Value::Cell(c)) => c
            .data()
            .iter()
            .filter_map(|v| match v {
                Value::Char(a) => Some(a.as_string()),
                _ => None,
            })
            .collect(),
        Some(Value::Char(a)) => vec![a.as_string()],
        _ => Vec::new(),
    };
    let cls = value.class_name();
    if !classes.is_empty()
        && !classes
            .iter()
            .any(|want| want == cls || want == "numeric" && value.is_numeric())
    {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            format!(
                "Expected input to be one of these types: {classes:?}. Instead its type was {cls}."
            ),
        ));
    }
    if let Some(Value::Cell(attrs)) = args.get(2) {
        for attr in attrs.data() {
            if let Value::Char(name) = attr {
                let name = name.as_string();
                let check = match name.as_str() {
                    "positive" => value.as_f64().map(|x| x > 0.0).unwrap_or(true),
                    "nonnegative" => value.as_f64().map(|x| x >= 0.0).unwrap_or(true),
                    "finite" => real_data(value)
                        .map(|(_, d)| d.iter().all(|x| x.is_finite()))
                        .unwrap_or(true),
                    "scalar" => value.dims().is_scalar(),
                    "nonempty" => value.numel() > 0,
                    _ => true,
                };
                if !check {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        format!("Expected input to be {name}."),
                    ));
                }
            }
        }
    }
    Ok(Value::empty_double())
}

/// Builtin `sparse`: converts dense arrays or builds `sparse(i,j,v,m,n)`.
pub fn sparse_fn(args: &[Value]) -> R {
    use adytum_core::SparseArray;
    match args.len() {
        0 => Ok(Value::Sparse(SparseArray::zeros(Dims::matrix(0, 0)))),
        1 => {
            let v = first(args)?;
            match v {
                Value::Sparse(_) => Ok(v.clone()),
                Value::Logical(a) => {
                    let re: Vec<f64> = a
                        .data()
                        .iter()
                        .map(|&b| if b { 1.0 } else { 0.0 })
                        .collect();
                    let zeros = vec![0.0; re.len()];
                    Ok(Value::Sparse(SparseArray::from_dense(
                        a.dims().rows(),
                        a.dims().cols(),
                        &re,
                        &zeros,
                    )))
                }
                _ => {
                    let (dims, data) = real_data(v)?;
                    let n = data.len();
                    Ok(Value::Sparse(SparseArray::from_dense(
                        dims.rows(),
                        dims.cols(),
                        &data,
                        &vec![0.0; n],
                    )))
                }
            }
        }
        2 => {
            let m = int_of(first(args)?, "sparse")?;
            let n = int_of(second(args)?, "sparse")?;
            Ok(Value::Sparse(SparseArray::zeros(Dims::matrix(m, n))))
        }
        _ => {
            let (_, i_data) = real_data(first(args)?)?;
            let (_, j_data) = real_data(second(args)?)?;
            let (_, v_data) = real_data(
                args.get(2)
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "sparse needs values"))?,
            )?;
            let m = args.get(3).and_then(Value::as_f64).map(|x| x as usize);
            let n = args.get(4).and_then(Value::as_f64).map(|x| x as usize);
            let rows = m.unwrap_or_else(|| i_data.iter().cloned().fold(0.0, f64::max) as usize);
            let cols = n.unwrap_or_else(|| j_data.iter().cloned().fold(0.0, f64::max) as usize);
            let triplets: Vec<(usize, usize, f64, f64)> = (0..i_data.len())
                .map(|k| {
                    (
                        (i_data[k] as usize).saturating_sub(1),
                        (j_data[k] as usize).saturating_sub(1),
                        v_data.get(k).copied().unwrap_or(0.0),
                        0.0,
                    )
                })
                .collect();
            Ok(Value::Sparse(SparseArray::from_triplets(
                rows, cols, &triplets,
            )?))
        }
    }
}

/// Builtin `speye`: sparse identity.
pub fn speye(args: &[Value]) -> R {
    let m = int_of(first(args)?, "speye")?;
    let n = match args.get(1) {
        Some(v) => int_of(v, "speye")?,
        None => m,
    };
    Ok(Value::Sparse(adytum_core::SparseArray::eye(m, n)))
}

/// Builtin `full`: sparse -> dense matrix.
pub fn full(args: &[Value]) -> R {
    match first(args)? {
        Value::Sparse(sp) => {
            let (rows, cols, re, im) = sp.to_dense();
            if im.iter().any(|&x| x != 0.0) {
                let data: Vec<adytum_core::Complex> = re
                    .into_iter()
                    .zip(im)
                    .map(|(a, b)| adytum_core::Complex::new(a, b))
                    .collect();
                Ok(Value::Complex(
                    adytum_core::ComplexArray::from_column_major(Dims::matrix(rows, cols), data),
                ))
            } else {
                Ok(Value::Double(NumericArray::from_column_major(
                    Dims::matrix(rows, cols),
                    re,
                )))
            }
        }
        other => Ok(other.clone()),
    }
}

/// Builtin `issparse`.
pub fn issparse(args: &[Value]) -> R {
    Ok(Value::logical_scalar(matches!(
        first(args)?,
        Value::Sparse(_)
    )))
}

/// Builtin `nonzeros`: stored entries of a sparse matrix as a column vector.
pub fn nonzeros(args: &[Value]) -> R {
    match first(args)? {
        Value::Sparse(sp) => {
            let vals: Vec<f64> = sp.nonzeros().iter().map(|&(re, _)| re).collect();
            Ok(Value::Double(NumericArray::from_column_major(
                Dims::matrix(vals.len(), 1),
                vals,
            )))
        }
        other => {
            let (_, data) = real_data(other)?;
            let vals: Vec<f64> = data.into_iter().filter(|&x| x != 0.0).collect();
            Ok(Value::Double(NumericArray::from_column_major(
                Dims::matrix(vals.len(), 1),
                vals,
            )))
        }
    }
}

/// Builtin `spdiags`: sparse matrix from diagonals.
pub fn spdiags(args: &[Value]) -> R {
    use adytum_core::SparseArray;
    let (bdims, b) = real_data(first(args)?)?;
    let (_, d) = real_data(second(args)?)?;
    let m = args
        .get(2)
        .and_then(Value::as_f64)
        .map(|x| x as usize)
        .unwrap_or(bdims.rows());
    let n = args
        .get(3)
        .and_then(Value::as_f64)
        .map(|x| x as usize)
        .unwrap_or(bdims.rows());
    let mut triplets = Vec::new();
    for (k, &offset) in d.iter().enumerate() {
        let off = offset as i64;
        for i in 0..bdims.rows() {
            let v = b[i + k * bdims.rows()];
            if v == 0.0 {
                continue;
            }
            let r = i as i64;
            let c = r + off;
            if r >= 0 && c >= 0 && (r as usize) < m && (c as usize) < n {
                triplets.push((r as usize, c as usize, v, 0.0));
            }
        }
    }
    Ok(Value::Sparse(SparseArray::from_triplets(m, n, &triplets)?))
}

fn ln_gamma_scalar(x: f64) -> f64 {
    const COEFS: [f64; 9] = [
        0.9999999999998099,
        676.5203681218851,
        -1259.1392167224028,
        771.3234287776531,
        -176.6150291621406,
        12.507343278686905,
        -0.13857109526572012,
        9.984369578019572e-6,
        1.5056327351493116e-7,
    ];
    if x <= 0.0 {
        return f64::NAN;
    }
    if x < 0.5 {
        let pi = std::f64::consts::PI;
        return (pi / (pi * x).sin()).ln() - ln_gamma_scalar(1.0 - x);
    }
    let z = x - 1.0;
    let mut a = COEFS[0];
    for (i, c) in COEFS.iter().enumerate().skip(1) {
        a += c / (z + i as f64);
    }
    let t = z + 7.5;
    0.5 * (2.0 * std::f64::consts::PI).ln() + (z + 0.5) * t.ln() - t + a.ln()
}

fn gammainc_p_scalar(x: f64, a: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x < a + 1.0 {
        let mut ap = a;
        let mut s = 1.0 / a;
        let mut del = s;
        for _ in 0..200 {
            ap += 1.0;
            del *= x / ap;
            s += del;
            if del.abs() < s.abs() * 1e-15 {
                break;
            }
        }
        s * (-x + a * x.ln() - ln_gamma_scalar(a)).exp()
    } else {
        1.0 - gammainc_q_scalar(x, a)
    }
}

fn gammainc_q_scalar(x: f64, a: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    if x < a + 1.0 {
        return 1.0 - gammainc_p_scalar(x, a);
    }
    let mut b = x + 1.0 - a;
    let mut c = 1.0 / 1e-300_f64;
    let mut d = 1.0 / b;
    let mut h = d;
    for i in 1..=200 {
        let an = -i as f64 * (i as f64 - a);
        b += 2.0;
        d = an * d + b;
        if d.abs() < 1e-300 {
            d = 1e-300;
        }
        c = b + an / c;
        if c.abs() < 1e-300 {
            c = 1e-300;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < 1e-15 {
            break;
        }
    }
    (-x + a * x.ln() - ln_gamma_scalar(a)).exp() * h
}

/// Builtin `erf`: accurate error function (series/continued fraction on P(1/2,x^2)).
pub fn erf_fn(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    let out: Vec<f64> = data
        .iter()
        .map(|&x| {
            if x.is_nan() {
                f64::NAN
            } else if x == f64::INFINITY {
                1.0
            } else if x == f64::NEG_INFINITY {
                -1.0
            } else if x == 0.0 {
                0.0
            } else {
                let p = gammainc_p_scalar(x * x, 0.5);
                if x < 0.0 { -p } else { p }
            }
        })
        .collect();
    Ok(Value::Double(NumericArray::from_column_major(dims, out)))
}

/// Builtin `erfc`: complementary error function (stable for large x).
pub fn erfc_fn(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    let out: Vec<f64> = data
        .iter()
        .map(|&x| {
            if x.is_nan() {
                f64::NAN
            } else if x == f64::INFINITY {
                0.0
            } else if x == f64::NEG_INFINITY {
                2.0
            } else if x >= 0.0 {
                gammainc_q_scalar(x * x, 0.5)
            } else {
                1.0 + gammainc_p_scalar(x * x, 0.5)
            }
        })
        .collect();
    Ok(Value::Double(NumericArray::from_column_major(dims, out)))
}

/// Builtin `gammaln` (log-gamma) using the Lanczos g=7, n=9 series.
pub fn gammaln_fn(args: &[Value]) -> R {
    const COEFS: [f64; 9] = [
        0.9999999999998099,
        676.5203681218851,
        -1259.1392167224028,
        771.3234287776531,
        -176.6150291621406,
        12.507343278686905,
        -0.13857109526572012,
        9.984369578019572e-6,
        1.5056327351493116e-7,
    ];
    fn log_gamma(x: f64, coefs: &[f64; 9]) -> f64 {
        if x.is_nan() {
            return f64::NAN;
        }
        if x == f64::INFINITY {
            return f64::INFINITY;
        }
        if x == 0.0 || (x < 0.0 && x.fract() == 0.0) {
            return f64::INFINITY;
        }
        if x < 0.0 {
            return f64::NAN;
        }
        if x < 0.5 {
            let pi = std::f64::consts::PI;
            return (pi / (pi * x).sin()).ln() - log_gamma(1.0 - x, coefs);
        }
        let z = x - 1.0;
        let mut a = coefs[0];
        for (i, c) in coefs.iter().enumerate().skip(1) {
            a += c / (z + i as f64);
        }
        let t = z + 7.5;
        0.5 * (2.0 * std::f64::consts::PI).ln() + (z + 0.5) * t.ln() - t + a.ln()
    }
    let (dims, data) = real_data(first(args)?)?;
    let out: Vec<f64> = data.iter().map(|&x| log_gamma(x, &COEFS)).collect();
    Ok(Value::Double(NumericArray::from_column_major(dims, out)))
}

/// Builtin `nthroot(x, n)`: real nth root (positive x, odd n; NaN otherwise).
pub fn nthroot_fn(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    let n = second(args)?.as_f64().unwrap_or(2.0);
    let out: Vec<f64> = data
        .iter()
        .map(|&x| {
            if n == 0.0 {
                return f64::NAN;
            }
            if x < 0.0 {
                if n.fract() == 0.0 && (n as i64) % 2 != 0 {
                    -(-x).powf(1.0 / n)
                } else {
                    f64::NAN
                }
            } else {
                x.powf(1.0 / n)
            }
        })
        .collect();
    Ok(Value::Double(NumericArray::from_column_major(dims, out)))
}

/// Builtin `idivide(a, b, rounding)`: integer-valued division.
pub fn idivide_fn(args: &[Value]) -> R {
    let (dims, da) = real_data(first(args)?)?;
    let (_, db) = real_data(second(args)?)?;
    let mode = args
        .get(2)
        .map(|v| match v {
            Value::Char(a) => a.as_string(),
            Value::String(a) => a.data().first().cloned().unwrap_or_default(),
            _ => "fix".to_string(),
        })
        .unwrap_or_else(|| "fix".to_string());
    let n = da.len().max(db.len());
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let a = da[i % da.len().max(1)];
        let b = db[i % db.len().max(1)];
        let q = a / b;
        out.push(match mode.as_str() {
            "floor" => q.floor(),
            "ceil" => q.ceil(),
            "round" => q.round(),
            _ => q.trunc(),
        });
    }
    let out_dims = if da.len() >= db.len() {
        dims
    } else {
        first(args)?.dims()
    };
    Ok(Value::Double(NumericArray::from_column_major(
        out_dims, out,
    )))
}

/// Builtin `factor(n)`: prime factors of integer n.
pub fn factor_fn(args: &[Value]) -> R {
    let x = first(args)?.as_f64().unwrap_or(0.0);
    let n = x.abs().round() as u64;
    let mut factors = Vec::new();
    let mut m = n;
    let mut d = 2u64;
    while d * d <= m {
        while m % d == 0 {
            factors.push(d as f64);
            m /= d;
        }
        d += if d == 2 { 1 } else { 2 };
    }
    if m > 1 {
        factors.push(m as f64);
    }
    let len = factors.len().max(1);
    if factors.is_empty() {
        factors.push(1.0);
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::matrix(1, len),
        factors,
    )))
}

// ---------------------------------------------------------------------------
// Additional string/array builtins (2026-12-27)
// ---------------------------------------------------------------------------

/// Builtin `strtok`: `[token, remain] = strtok(str [, delim])`.
pub fn strtok_fn(args: &[Value]) -> Result<(Value, Value), AdytumError> {
    let text = as_text(first(args)?, "strtok")?;
    let delim = match args.get(1) {
        Some(v) => as_text(v, "strtok")?,
        None => " \t\0".to_string(),
    };
    let delims: Vec<char> = delim.chars().collect();
    let mut token_start = text.len();
    for (i, ch) in text.char_indices() {
        if !delims.contains(&ch) {
            token_start = i;
            break;
        }
    }
    if token_start == text.len() {
        return Ok((
            Value::Char(CharArray::row("")),
            Value::Char(CharArray::row("")),
        ));
    }
    let mut token_end = text.len();
    for (i, ch) in text[token_start..].char_indices() {
        if delims.contains(&ch) {
            token_end = token_start + i;
            break;
        }
    }
    let token = &text[token_start..token_end];
    let remain = &text[token_end..];
    Ok((
        Value::Char(CharArray::row(token)),
        Value::Char(CharArray::row(remain)),
    ))
}

/// Builtin `strjust`: `strjust(str [, 'left'|'right'|'center'])`.
pub fn strjust(args: &[Value]) -> R {
    // strjust(str, mode) or strjust(str, width, mode): the mode is a text
    // argument in position 2 (with a width) or position 1.
    let mode = match args.get(2) {
        Some(v) => as_text(v, "strjust")?.to_lowercase(),
        None => match args.get(1) {
            Some(Value::Char(_)) | Some(Value::String(_)) => {
                as_text(&args[1], "strjust")?.to_lowercase()
            }
            _ => "right".to_string(),
        },
    };
    if let Value::Char(a) = first(args)? {
        let dims = a.dims().clone();
        let rows = dims.rows();
        let in_cols = dims.cols().max(1);
        let mut cols = in_cols;
        if args.len() >= 2 {
            if let Some(w) = args.get(1).and_then(Value::as_f64) {
                cols = cols.max(w.max(1.0) as usize);
            }
        }
        let mut out = vec![32u16; rows * cols];
        for r in 0..rows {
            let row_units: Vec<u16> = (0..in_cols).map(|c| a.data()[r + c * rows]).collect();
            let row_text = String::from_utf16_lossy(&row_units);
            let trimmed = row_text.trim_matches(|c: char| c == ' ' || c == '\t');
            let t_units: Vec<u16> = trimmed.encode_utf16().take(cols).collect();
            let pad = cols - t_units.len();
            let left = match mode.as_str() {
                "left" => 0,
                "center" => pad / 2,
                _ => pad,
            };
            for c in 0..cols {
                let u = if c >= left && c < left + t_units.len() {
                    t_units[c - left]
                } else {
                    32
                };
                // CharArray is column-major: (r, c) lives at c * rows + r.
                out[c * rows + r] = u;
            }
        }
        return Ok(Value::Char(CharArray::from_column_major(
            Dims::matrix(rows, cols),
            out,
        )));
    }
    let text = as_text(first(args)?, "strjust")?;
    let trimmed = text.trim_matches(|c: char| c == ' ' || c == '\t');
    let width = if args.len() >= 2 {
        args.get(1)
            .and_then(Value::as_f64)
            .map(|w| w.max(1.0) as usize)
            .unwrap_or_else(|| text.chars().count().max(1))
    } else {
        text.chars().count().max(1)
    };
    let trimmed_chars: Vec<char> = trimmed.chars().collect();
    let trimmed_len = trimmed_chars.len().min(width);
    let trimmed_str: String = trimmed_chars[..trimmed_len].iter().collect();
    let pad = width - trimmed_len;
    let out = match mode.as_str() {
        "left" => format!("{trimmed_str}{}", " ".repeat(pad)),
        "center" => {
            let left = pad / 2;
            format!(
                "{}{}{}",
                " ".repeat(left),
                trimmed_str,
                " ".repeat(pad - left)
            )
        }
        _ => format!("{}{}", " ".repeat(pad), trimmed_str),
    };
    Ok(Value::Char(CharArray::row(&out)))
}

/// Builtin `isvarname`.
pub fn isvarname(args: &[Value]) -> R {
    let text = as_text(first(args)?, "isvarname")?;
    let mut chars = text.chars();
    let valid = match chars.next() {
        Some(c) if c.is_ascii_alphabetic() => chars.all(|c| c.is_ascii_alphanumeric() || c == '_'),
        _ => false,
    };
    let keyword = matches!(
        text.as_str(),
        "break"
            | "case"
            | "catch"
            | "classdef"
            | "continue"
            | "else"
            | "elseif"
            | "end"
            | "for"
            | "function"
            | "global"
            | "if"
            | "otherwise"
            | "parfor"
            | "persistent"
            | "return"
            | "spmd"
            | "switch"
            | "try"
            | "while"
    );
    Ok(Value::logical_scalar(valid && !text.is_empty() && !keyword))
}

/// Builtin `issorted`: `issorted(v [, 'ascend'|'descend'])`.
pub fn issorted(args: &[Value]) -> R {
    let (_dims, data) = real_data(first(args)?)?;
    let desc = match args.get(1) {
        Some(v) => as_text(v, "issorted")?.to_lowercase() == "descend",
        None => false,
    };
    let ok = if desc {
        data.windows(2).all(|w| w[0] >= w[1])
    } else {
        data.windows(2).all(|w| w[0] <= w[1])
    };
    Ok(Value::logical_scalar(ok))
}

/// Builtin `blkdiag`: block diagonal matrix from numeric matrices.
pub fn blkdiag(args: &[Value]) -> R {
    if args.is_empty() {
        return Ok(Value::Double(NumericArray::from_column_major(
            Dims::empty(),
            Vec::new(),
        )));
    }
    let mut blocks: Vec<(Dims, Vec<f64>)> = Vec::new();
    let mut total_r = 0usize;
    let mut total_c = 0usize;
    for a in args {
        let (d, data) = real_data(a)?;
        total_r += d.rows();
        total_c += d.cols();
        blocks.push((d, data));
    }
    let mut out = vec![0.0; total_r * total_c];
    let mut r0 = 0usize;
    let mut c0 = 0usize;
    for (d, data) in &blocks {
        let (br, bc) = (d.rows(), d.cols());
        for c in 0..bc {
            for r in 0..br {
                out[(c0 + c) * total_r + (r0 + r)] = data[c * br + r];
            }
        }
        r0 += br;
        c0 += bc;
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::matrix(total_r, total_c),
        out,
    )))
}

/// Builtin `perms`: all permutations of the input vector (rows).
pub fn perms(args: &[Value]) -> R {
    let (_dims, data) = real_data(first(args)?)?;
    let mut v: Vec<f64> = data;
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    fn rec(v: &[f64], cur: &mut Vec<f64>, used: &mut Vec<bool>, rows: &mut Vec<Vec<f64>>) {
        if cur.len() == v.len() {
            rows.push(cur.clone());
            return;
        }
        for i in 0..v.len() {
            if used[i] {
                continue;
            }
            used[i] = true;
            cur.push(v[i]);
            rec(v, cur, used, rows);
            cur.pop();
            used[i] = false;
        }
    }
    let mut rows: Vec<Vec<f64>> = Vec::new();
    let mut cur = Vec::with_capacity(n);
    let mut used = vec![false; n];
    rec(&v, &mut cur, &mut used, &mut rows);
    let nrows = rows.len().max(1);
    let ncols = n.max(1);
    let mut out = vec![0.0; nrows * ncols];
    for (r, row) in rows.iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            out[c * nrows + r] = *v;
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::matrix(nrows, ncols),
        out,
    )))
}

// ---------------------------------------------------------------------------
// GPU fallback surface (A-73): no GPU backend; documented CPU fallback.
// ---------------------------------------------------------------------------

/// Builtin `gpuArray`: returns the input unchanged (CPU fallback; no GPU
/// device backend is present).
pub fn gpu_array(args: &[Value]) -> R {
    Ok(first(args)?.clone())
}

/// Builtin `gather`: returns the input unchanged (CPU fallback).
pub fn gather(args: &[Value]) -> R {
    Ok(first(args)?.clone())
}

/// Builtin `isgpuarray`: always false (CPU fallback values are plain arrays).
pub fn isgpuarray(args: &[Value]) -> R {
    let _ = first(args)?;
    Ok(Value::logical_scalar(false))
}

/// Builtin `gpuDeviceCount`: zero (no GPU device backend).
pub fn gpu_device_count(args: &[Value]) -> R {
    let _ = args;
    Ok(Value::scalar(0.0))
}

/// Builtin `gpuDevice`: simulated GPU device description (CPU fallback; no
/// real GPU backend). Fields: Name, AvailableMemory, TotalMemory, Simulated.
pub fn gpu_device(_args: &[Value]) -> R {
    let fields = vec![
        "Name".to_string(),
        "AvailableMemory".to_string(),
        "TotalMemory".to_string(),
        "Simulated".to_string(),
    ];
    let data = vec![
        Value::Char(CharArray::row("Adytum CPU fallback")),
        Value::scalar(0.0),
        Value::scalar(0.0),
        Value::logical_scalar(true),
    ];
    Ok(Value::Struct(StructArray::from_column_major(
        Dims::scalar(),
        fields,
        data,
    )))
}

// ---------------------------------------------------------------------------
// Table aggregation (A-62 depth, 2026-12-27)
// ---------------------------------------------------------------------------

/// Text of row `row` of a char array (single-row char arrays return as-is).
fn char_row_text(a: &adytum_core::CharArray, row: usize) -> String {
    let dims = a.dims();
    let rows = dims.rows().max(1);
    let cols = dims.cols();
    if rows <= 1 || dims.numel() <= cols {
        return a.as_string();
    }
    let data = a.data();
    let mut out = String::new();
    for c in 0..cols {
        if let Some(&u) = data.get(c * rows + row) {
            if let Some(ch) = char::from_u32(u as u32) {
                out.push(ch);
            }
        }
    }
    out.trim_end().to_string()
}

/// Extracts the numeric scalar for `row` of a column with `nrows` rows.
fn numeric_axis(v: &Value, row: usize, nrows: usize) -> Option<f64> {
    match v {
        Value::Double(a) => {
            if a.numel() == 1 {
                Some(a.data()[0])
            } else {
                a.data().get(row).copied()
            }
        }
        Value::Single(a) => a.data().get(row).map(|&x| x as f64).or_else(|| {
            if a.numel() == 1 {
                Some(a.data()[0] as f64)
            } else {
                None
            }
        }),
        Value::Int(a) => a.data().get(row).map(|&x| x as f64).or_else(|| {
            if a.numel() == 1 {
                Some(a.data()[0] as f64)
            } else {
                None
            }
        }),
        Value::Logical(a) => a
            .data()
            .get(row)
            .map(|&b| if b { 1.0 } else { 0.0 })
            .or_else(|| {
                if a.numel() == 1 {
                    Some(if a.data()[0] { 1.0 } else { 0.0 })
                } else {
                    None
                }
            }),
        _ => {
            let _ = nrows;
            None
        }
    }
}

/// Extracts a reproducible grouping key for `row` of a column.
fn group_key(v: &Value, row: usize) -> String {
    if let Some(x) = numeric_axis(v, row, 0) {
        return format!("n:{x:?}");
    }
    let text = match v {
        Value::Cell(c) => c
            .data()
            .get(row)
            .map(|item| as_text(item, "groupsummary").unwrap_or_default())
            .unwrap_or_default(),
        Value::Char(a) => char_row_text(a, row),
        Value::String(a) => a.data().get(row).cloned().unwrap_or_default(),
        other => as_text(other, "groupsummary").unwrap_or_default(),
    };
    format!("s:{text}")
}

/// Builds the output column for a grouping variable from its first-row index.
fn group_output(v: &Value, reps: &[usize]) -> Value {
    let is_num = numeric_axis(v, 0, 0).is_some();
    if is_num {
        let data: Vec<f64> = reps
            .iter()
            .map(|&r| numeric_axis(v, r, 0).unwrap_or(f64::NAN))
            .collect();
        return Value::Double(NumericArray::from_column_major(
            Dims::matrix(data.len(), 1),
            data,
        ));
    }
    let items: Vec<Value> = reps
        .iter()
        .map(|&r| {
            let text = match v {
                Value::Cell(c) => c
                    .data()
                    .get(r)
                    .map(|item| as_text(item, "groupsummary").unwrap_or_default())
                    .unwrap_or_default(),
                Value::Char(a) => char_row_text(a, r),
                Value::String(a) => a.data().get(r).cloned().unwrap_or_default(),
                other => as_text(other, "groupsummary").unwrap_or_default(),
            };
            Value::Char(CharArray::row(&text))
        })
        .collect();
    Value::Cell(CellArray::from_column_major(
        Dims::matrix(items.len(), 1),
        items,
    ))
}

fn aggregate_values(vals: &[f64], method: &str) -> f64 {
    let n = vals.len() as f64;
    match method {
        "count" => n,
        "mean" => {
            if vals.is_empty() {
                f64::NAN
            } else {
                vals.iter().sum::<f64>() / n
            }
        }
        "max" => vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        "min" => vals.iter().cloned().fold(f64::INFINITY, f64::min),
        "median" => {
            if vals.is_empty() {
                f64::NAN
            } else {
                let mut sorted = vals.to_vec();
                sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let mid = sorted.len() / 2;
                if sorted.len() % 2 == 0 {
                    (sorted[mid - 1] + sorted[mid]) / 2.0
                } else {
                    sorted[mid]
                }
            }
        }
        "std" => {
            if vals.len() < 2 {
                f64::NAN
            } else {
                let mean = vals.iter().sum::<f64>() / n;
                let ss: f64 = vals.iter().map(|x| (x - mean) * (x - mean)).sum();
                (ss / (n - 1.0)).sqrt()
            }
        }
        _ => vals.iter().sum::<f64>(),
    }
}

/// Builtin `groupsummary(T, groupvars, method)`: groups rows of a table by
/// one or more variables and aggregates the remaining numeric columns.
pub fn groupsummary(args: &[Value]) -> R {
    let Some(Value::Table(t)) = args.first() else {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "groupsummary: first argument must be a table",
        ));
    };
    let mut group_names: Vec<String> = Vec::new();
    match args.get(1) {
        Some(Value::Char(a)) => group_names.push(a.as_string()),
        Some(Value::String(a)) => group_names.push(a.data().first().cloned().unwrap_or_default()),
        Some(Value::Cell(c)) => {
            for item in c.data() {
                group_names.push(as_text(item, "groupsummary").unwrap_or_default());
            }
        }
        _ => {
            return Err(rt_error(
                "Adytum:InvalidCall",
                "groupsummary: expected group variable name(s)",
            ));
        }
    }
    let method = match args.get(2) {
        Some(Value::Handle(adytum_core::FunctionHandle::Named(n))) => n.to_lowercase(),
        Some(Value::Handle(adytum_core::FunctionHandle::Anon { name, .. })) => name.to_lowercase(),
        Some(v) => as_text(v, "groupsummary")
            .unwrap_or_else(|_| "sum".to_string())
            .trim_start_matches('@')
            .to_lowercase(),
        None => "sum".to_string(),
    };
    let mut group_cols: Vec<Value> = Vec::new();
    for name in &group_names {
        let Some(col) = t.column(name) else {
            return Err(rt_error(
                "Adytum:UnknownTableVariable",
                format!("groupsummary: unknown variable '{name}'"),
            ));
        };
        group_cols.push(col.clone());
    }
    let mut keys: Vec<String> = Vec::with_capacity(t.nrows);
    for r in 0..t.nrows {
        let mut key = String::new();
        for col in &group_cols {
            key.push_str(&group_key(col, r));
            key.push('|');
        }
        keys.push(key);
    }
    // First-occurrence group order with representative row per group.
    let mut index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut reps: Vec<usize> = Vec::new();
    let mut row_group: Vec<usize> = Vec::with_capacity(t.nrows);
    for r in 0..t.nrows {
        let key = &keys[r];
        let g = match index.get(key) {
            Some(&g) => g,
            None => {
                let g = reps.len();
                index.insert(key.clone(), g);
                reps.push(r);
                g
            }
        };
        row_group.push(g);
    }
    let ngroups = reps.len();
    let mut names: Vec<String> = group_names.clone();
    let mut columns: Vec<Value> = group_cols.iter().map(|c| group_output(c, &reps)).collect();
    let mut counts = vec![0.0f64; ngroups];
    for &g in &row_group {
        counts[g] += 1.0;
    }
    names.push("GroupCount".to_string());
    columns.push(Value::Double(NumericArray::from_column_major(
        Dims::matrix(counts.len(), 1),
        counts,
    )));
    for (ci, cname) in t.names.iter().enumerate() {
        if group_names.contains(cname) {
            continue;
        }
        let col = &t.columns[ci];
        let is_numeric = matches!(
            col,
            Value::Double(_) | Value::Single(_) | Value::Int(_) | Value::Logical(_)
        );
        if !is_numeric {
            continue;
        }
        let mut buckets: Vec<Vec<f64>> = vec![Vec::new(); ngroups];
        for r in 0..t.nrows {
            if let Some(x) = numeric_axis(col, r, t.nrows) {
                buckets[row_group[r]].push(x);
            }
        }
        let agg: Vec<f64> = buckets
            .iter()
            .map(|b| aggregate_values(b, &method))
            .collect();
        names.push(format!("{method}_{cname}"));
        columns.push(Value::Double(NumericArray::from_column_major(
            Dims::matrix(agg.len(), 1),
            agg,
        )));
    }
    Ok(Value::Table(adytum_core::TableValue::from_columns(
        names, columns,
    )?))
}

// ---------------------------------------------------------------------------
// Table joins (A-62 depth, 2026-12-27)
// ---------------------------------------------------------------------------

fn is_numeric_col(col: &Value) -> bool {
    matches!(
        col,
        Value::Double(_) | Value::Single(_) | Value::Int(_) | Value::Logical(_)
    )
}

fn text_of_cell(col: &Value, row: usize) -> String {
    match col {
        Value::Cell(c) => c
            .data()
            .get(row)
            .map(|item| as_text(item, "join").unwrap_or_default())
            .unwrap_or_default(),
        Value::Char(a) => char_row_text(a, row),
        Value::String(a) => a.data().get(row).cloned().unwrap_or_default(),
        other => as_text(other, "join").unwrap_or_default(),
    }
}

/// Gathers a column for output rows given the source row per output row.
fn gather_column(col: &Value, idx: &[Option<usize>]) -> Value {
    if is_numeric_col(col) {
        let data: Vec<f64> = idx
            .iter()
            .map(|o| o.and_then(|r| numeric_axis(col, r, 0)).unwrap_or(f64::NAN))
            .collect();
        return Value::Double(NumericArray::from_column_major(
            Dims::matrix(data.len(), 1),
            data,
        ));
    }
    let items: Vec<Value> = idx
        .iter()
        .map(|o| {
            let text = match o {
                Some(r) => text_of_cell(col, *r),
                None => String::new(),
            };
            Value::Char(CharArray::row(&text))
        })
        .collect();
    Value::Cell(CellArray::from_column_major(
        Dims::matrix(items.len(), 1),
        items,
    ))
}

fn join_tables(args: &[Value], outer: bool) -> R {
    let (Some(Value::Table(a)), Some(Value::Table(b))) = (args.first(), args.get(1)) else {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "join: expected two tables",
        ));
    };
    // Join keys = shared variable names (at least one required).
    let keys: Vec<String> = a
        .names
        .iter()
        .filter(|n| b.names.iter().any(|m| m == *n))
        .cloned()
        .collect();
    if keys.is_empty() {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "join: tables share no key variable",
        ));
    }
    let keys_of = |t: &adytum_core::TableValue| -> Vec<String> {
        (0..t.nrows)
            .map(|r| {
                let mut key = String::new();
                for k in &keys {
                    if let Some(ci) = t.column_index(k) {
                        key.push_str(&group_key(&t.columns[ci], r));
                    }
                    key.push('|');
                }
                key
            })
            .collect()
    };
    let akeys = keys_of(a);
    let bkeys = keys_of(b);
    let mut amap: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for (r, k) in akeys.iter().enumerate() {
        amap.entry(k.as_str()).or_insert(r);
    }
    let mut bmap: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for (r, k) in bkeys.iter().enumerate() {
        bmap.entry(k.as_str()).or_insert(r);
    }
    let mut out_keys: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for k in &akeys {
        if seen.insert(k.clone()) {
            out_keys.push(k.clone());
        }
    }
    if outer {
        for k in &bkeys {
            if seen.insert(k.clone()) {
                out_keys.push(k.clone());
            }
        }
    }
    if !outer {
        out_keys.retain(|k| amap.contains_key(k.as_str()) && bmap.contains_key(k.as_str()));
    }
    let a_idx: Vec<Option<usize>> = out_keys
        .iter()
        .map(|k| amap.get(k.as_str()).copied())
        .collect();
    let b_idx: Vec<Option<usize>> = out_keys
        .iter()
        .map(|k| bmap.get(k.as_str()).copied())
        .collect();
    let n = out_keys.len();
    let mut names: Vec<String> = Vec::new();
    let mut columns: Vec<Value> = Vec::new();
    for (ci, name) in a.names.iter().enumerate() {
        let col = &a.columns[ci];
        names.push(name.clone());
        if keys.contains(name) && outer {
            // Key column: fall back to B's row when the key only exists there.
            if is_numeric_col(col) {
                let bcol = b.column(name);
                let data: Vec<f64> = (0..n)
                    .map(|i| {
                        if let Some(r) = a_idx[i] {
                            numeric_axis(col, r, 0).unwrap_or(f64::NAN)
                        } else if let (Some(r), Some(bc)) = (b_idx[i], bcol) {
                            numeric_axis(bc, r, 0).unwrap_or(f64::NAN)
                        } else {
                            f64::NAN
                        }
                    })
                    .collect();
                columns.push(Value::Double(NumericArray::from_column_major(
                    Dims::matrix(n, 1),
                    data,
                )));
            } else {
                let bcol = b.column(name);
                let items: Vec<Value> = (0..n)
                    .map(|i| {
                        let text = if let Some(r) = a_idx[i] {
                            text_of_cell(col, r)
                        } else if let (Some(r), Some(bc)) = (b_idx[i], bcol) {
                            text_of_cell(bc, r)
                        } else {
                            String::new()
                        };
                        Value::Char(CharArray::row(&text))
                    })
                    .collect();
                columns.push(Value::Cell(CellArray::from_column_major(
                    Dims::matrix(n, 1),
                    items,
                )));
            }
        } else {
            columns.push(gather_column(col, &a_idx));
        }
    }
    for (ci, name) in b.names.iter().enumerate() {
        if keys.contains(name) {
            continue;
        }
        let out_name = if a.names.contains(name) {
            format!("{name}_B")
        } else {
            name.clone()
        };
        names.push(out_name);
        columns.push(gather_column(&b.columns[ci], &b_idx));
    }
    Ok(Value::Table(adytum_core::TableValue::from_columns(
        names, columns,
    )?))
}

/// Builtin `innerjoin(A, B)`: rows whose key exists in both tables.
pub fn innerjoin(args: &[Value]) -> R {
    join_tables(args, false)
}

/// Builtin `outerjoin(A, B)`: all keys from both tables, missing cells NaN/empty.
pub fn outerjoin(args: &[Value]) -> R {
    join_tables(args, true)
}

/// Builtin `maxNumCompThreads`: Adytum 1.x runs single-threaded (no parallel
/// backend; `parfor` executes sequentially), so this always returns 1.
pub fn max_num_comp_threads(args: &[Value]) -> R {
    let _ = args;
    Ok(Value::scalar(1.0))
}

// ---------------------------------------------------------------------------
// Extra numeric builtins (MB-01 coverage, 2026-12-28)
// ---------------------------------------------------------------------------

fn real_vec_preserve(v: &Value) -> Result<(Dims, Vec<f64>), AdytumError> {
    let (dims, data) = real_data(v)?;
    Ok((dims, data))
}

/// Builtin `cummax`: cumulative maximum along the column-major linear order.
pub fn cummax(args: &[Value]) -> R {
    let (dims, data) = real_vec_preserve(first(args)?)?;
    let mut out = Vec::with_capacity(data.len());
    let mut acc = f64::NEG_INFINITY;
    for x in data {
        if x > acc {
            acc = x;
        }
        out.push(acc);
    }
    Ok(Value::Double(NumericArray::from_column_major(dims, out)))
}

/// Builtin `cummin`: cumulative minimum along the column-major linear order.
pub fn cummin(args: &[Value]) -> R {
    let (dims, data) = real_vec_preserve(first(args)?)?;
    let mut out = Vec::with_capacity(data.len());
    let mut acc = f64::INFINITY;
    for x in data {
        if x < acc {
            acc = x;
        }
        out.push(acc);
    }
    Ok(Value::Double(NumericArray::from_column_major(dims, out)))
}

fn moving(data: &[f64], k: usize, sum_only: bool) -> Vec<f64> {
    let n = data.len();
    let half = k / 2;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        // MATLAB: an even window k covers the current and previous k-1
        // elements; an odd window is centered on the current element.
        let (lo, hi) = if k % 2 == 0 {
            ((i + 1).saturating_sub(k), i)
        } else {
            (i.saturating_sub(half), (i + half).min(n - 1))
        };
        let window = &data[lo..=hi];
        let s: f64 = window.iter().sum();
        if sum_only {
            out.push(s);
        } else {
            out.push(s / window.len() as f64);
        }
    }
    out
}

/// Builtin `movmean(v, k)`: centered moving mean with window `k`.
pub fn movmean(args: &[Value]) -> R {
    let (dims, data) = real_vec_preserve(first(args)?)?;
    let k = args.get(1).and_then(|v| v.as_f64()).unwrap_or(3.0).max(1.0) as usize;
    let out = moving(&data, k, false);
    Ok(Value::Double(NumericArray::from_column_major(dims, out)))
}

/// Builtin `movsum(v, k)`: centered moving sum with window `k`.
pub fn movsum(args: &[Value]) -> R {
    let (dims, data) = real_vec_preserve(first(args)?)?;
    let k = args.get(1).and_then(|v| v.as_f64()).unwrap_or(3.0).max(1.0) as usize;
    let out = moving(&data, k, true);
    Ok(Value::Double(NumericArray::from_column_major(dims, out)))
}

/// Builtin `histc(x, edges)`: bin counts; last bin includes the final edge.
pub fn histc(args: &[Value]) -> R {
    let (_, x) = real_data(first(args)?)?;
    let (_, edges) = real_data(
        args.get(1)
            .ok_or_else(|| rt_error("Adytum:InvalidCall", "histc: expected (x, edges)"))?,
    )?;
    let m = edges.len();
    if m == 0 {
        return Ok(Value::Double(NumericArray::from_column_major(
            Dims::matrix(1, 0),
            Vec::new(),
        )));
    }
    let mut counts = vec![0.0f64; m];
    for &v in &x {
        if v < edges[0] || v > edges[m - 1] {
            continue;
        }
        for k in 0..m - 1 {
            if v >= edges[k] && v < edges[k + 1] {
                counts[k] += 1.0;
                break;
            }
        }
        if v == edges[m - 1] {
            counts[m - 1] += 1.0;
        }
    }
    let out_dims = if first(args)?.dims().rows() == 1 && first(args)?.dims().cols() > 1 {
        Dims::matrix(1, m)
    } else {
        Dims::matrix(m, 1)
    };
    Ok(Value::Double(NumericArray::from_column_major(
        out_dims, counts,
    )))
}

// ---------------------------------------------------------------------------
// Minimal image I/O (MB-01 coverage): PGM P2 grayscale
// ---------------------------------------------------------------------------

/// Builtin `imwrite(A, filename)`: writes a P2 (ASCII) PGM grayscale image.
pub fn imwrite(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    let path = as_text(
        args.get(1)
            .ok_or_else(|| rt_error("Adytum:InvalidCall", "imwrite: expected (A, filename)"))?,
        "imwrite",
    )?;
    let mut quality: Option<i64> = None;
    let mut oi = 2usize;
    while oi + 1 < args.len() {
        let key = match &args[oi] {
            Value::Char(a) => a.as_string(),
            Value::String(a) => a.data().first().cloned().unwrap_or_default(),
            _ => String::new(),
        };
        if key.eq_ignore_ascii_case("Quality") {
            let q = args[oi + 1].as_f64().ok_or_else(|| {
                rt_error("Adytum:InvalidArgument", "imwrite: Quality must be numeric")
            })?;
            if !q.is_finite() || q < 0.0 || q > 100.0 || q != q.round() {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    "imwrite: Quality must be an integer between 0 and 100",
                ));
            }
            quality = Some(q as i64);
        }
        oi += 2;
    }
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".png") {
        imwrite_png(&path, &dims, &data)?;
        return Ok(Value::empty_double());
    }
    if lower.ends_with(".bmp") {
        imwrite_bmp(&path, &dims, &data)?;
        return Ok(Value::empty_double());
    }
    if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        let rows = dims.rows();
        let cols = dims.cols();
        let channels = if dims.ndims() >= 3 {
            dims.as_slice()[2]
        } else {
            1
        };
        let bytes = crate::jpeg::encode(cols, rows, channels, &data, quality.unwrap_or(75))?;
        std::fs::write(&path, bytes).map_err(|e| {
            rt_error(
                "Adytum:FileWrite",
                format!("imwrite: cannot write {path}: {e}"),
            )
        })?;
        return Ok(Value::empty_double());
    }
    let (rows, cols) = (dims.rows(), dims.cols());
    let color = dims.ndims() >= 3 && dims.as_slice()[2] == 3;
    let mut out = if color {
        format!("P3\n{cols} {rows}\n255\n")
    } else {
        format!("P2\n{cols} {rows}\n255\n")
    };
    for r in 0..rows {
        for c in 0..cols {
            if color {
                for k in 0..3 {
                    let idx = r + c * rows + k * rows * cols;
                    let v = data[idx].round().clamp(0.0, 255.0) as i64;
                    out.push_str(&format!("{v} "));
                }
            } else {
                let v = data[c * rows + r].round().clamp(0.0, 255.0) as i64;
                out.push_str(&format!("{v} "));
            }
        }
        out.push('\n');
    }
    std::fs::write(&path, out).map_err(|e| {
        rt_error(
            "Adytum:FileWrite",
            format!("imwrite: cannot write {path}: {e}"),
        )
    })?;
    Ok(Value::empty_double())
}

/// Reads a PGM/PPM image (P2/P3 ASCII, P5/P6 binary) into a double array.
pub fn imread(args: &[Value]) -> R {
    let path = as_text(first(args)?, "imread")?;
    let bytes = std::fs::read(&path).map_err(|e| {
        rt_error(
            "Adytum:FileRead",
            format!("imread: cannot read {path}: {e}"),
        )
    })?;
    if bytes.len() >= 8 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        return imread_png(&bytes);
    }
    if bytes.len() >= 2 && &bytes[0..2] == b"BM" {
        return imread_bmp(&bytes);
    }
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        let img = crate::jpeg::decode(&bytes)?;
        let mut data = vec![0.0f64; img.width * img.height * img.channels];
        if img.channels == 1 {
            for r in 0..img.height {
                for c in 0..img.width {
                    data[c * img.height + r] = img.pixels[r * img.width + c] as f64;
                }
            }
        } else {
            for r in 0..img.height {
                for c in 0..img.width {
                    let base = (r * img.width + c) * img.channels;
                    for k in 0..img.channels {
                        data[r + c * img.height + k * img.height * img.width] =
                            img.pixels[base + k] as f64;
                    }
                }
            }
        }
        let dims = if img.channels == 1 {
            Dims::matrix(img.height, img.width)
        } else {
            Dims::new(vec![img.height, img.width, img.channels])
        };
        return Ok(image_uint_value(dims, data, adytum_core::IntKind::U8));
    }
    let mut pos = 0usize;
    let magic = img_next_token(&bytes, &mut pos)
        .ok_or_else(|| rt_error("Adytum:ImageFormat", "imread: empty file"))?;
    let binary = matches!(magic.as_str(), "P5" | "P6");
    let color = matches!(magic.as_str(), "P3" | "P6");
    if !matches!(magic.as_str(), "P2" | "P3" | "P5" | "P6") {
        return Err(rt_error(
            "Adytum:ImageFormat",
            "imread: only P2/P3/P5/P6 PGM/PPM images are supported",
        ));
    }
    let w: usize = img_next_token(&bytes, &mut pos)
        .and_then(|t| t.parse().ok())
        .ok_or_else(|| rt_error("Adytum:ImageFormat", "imread: bad width"))?;
    let h: usize = img_next_token(&bytes, &mut pos)
        .and_then(|t| t.parse().ok())
        .ok_or_else(|| rt_error("Adytum:ImageFormat", "imread: bad height"))?;
    let _max: f64 = img_next_token(&bytes, &mut pos)
        .and_then(|t| t.parse().ok())
        .ok_or_else(|| rt_error("Adytum:ImageFormat", "imread: bad maxval"))?;
    if binary && pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
        pos += 1;
    }
    let channels = if color { 3 } else { 1 };
    let total = w * h * channels;
    let values: Vec<f64> = if binary {
        if pos + total > bytes.len() {
            return Err(rt_error(
                "Adytum:ImageFormat",
                "imread: truncated pixel data",
            ));
        }
        bytes[pos..pos + total].iter().map(|&b| b as f64).collect()
    } else {
        let mut out = Vec::with_capacity(total);
        while out.len() < total {
            let Some(tok) = img_next_token(&bytes, &mut pos) else {
                break;
            };
            if let Ok(v) = tok.parse::<f64>() {
                out.push(v);
            }
        }
        if out.len() < total {
            return Err(rt_error(
                "Adytum:ImageFormat",
                "imread: truncated pixel data",
            ));
        }
        out
    };
    if channels == 1 {
        let mut data = vec![0.0f64; w * h];
        for r in 0..h {
            for c in 0..w {
                data[c * h + r] = values[r * w + c];
            }
        }
        Ok(Value::Double(NumericArray::from_column_major(
            Dims::matrix(h, w),
            data,
        )))
    } else {
        let mut data = vec![0.0f64; w * h * 3];
        for r in 0..h {
            for c in 0..w {
                for k in 0..3 {
                    let src = (r * w + c) * 3 + k;
                    data[r + c * h + k * h * w] = values[src];
                }
            }
        }
        Ok(Value::Double(NumericArray::from_column_major(
            Dims::new(vec![h, w, 3]),
            data,
        )))
    }
}

fn img_next_token(bytes: &[u8], pos: &mut usize) -> Option<String> {
    while *pos < bytes.len() {
        let b = bytes[*pos];
        if b == b'#' {
            while *pos < bytes.len() && bytes[*pos] != b'\n' {
                *pos += 1;
            }
        } else if b.is_ascii_whitespace() {
            *pos += 1;
        } else {
            break;
        }
    }
    if *pos >= bytes.len() {
        return None;
    }
    let start = *pos;
    while *pos < bytes.len() && !bytes[*pos].is_ascii_whitespace() && bytes[*pos] != b'#' {
        *pos += 1;
    }
    Some(String::from_utf8_lossy(&bytes[start..*pos]).into_owned())
}

fn png_u32(bytes: &[u8], off: usize) -> Option<u32> {
    if off + 4 > bytes.len() {
        return None;
    }
    Some(u32::from_be_bytes([
        bytes[off],
        bytes[off + 1],
        bytes[off + 2],
        bytes[off + 3],
    ]))
}

fn png_chunk_crc(typ: &[u8], data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in typ.iter().chain(data.iter()) {
        crc ^= b as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

fn png_push_chunk(out: &mut Vec<u8>, typ: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(typ);
    out.extend_from_slice(data);
    out.extend_from_slice(&png_chunk_crc(typ, data).to_be_bytes());
}

fn png_paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = a as i32 + b as i32 - c as i32;
    let pa = (p - a as i32).abs();
    let pb = (p - b as i32).abs();
    let pc = (p - c as i32).abs();
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

fn bmp_u16(bytes: &[u8], off: usize) -> Option<u16> {
    if off + 2 > bytes.len() {
        return None;
    }
    Some(u16::from_le_bytes([bytes[off], bytes[off + 1]]))
}
fn bmp_u32(bytes: &[u8], off: usize) -> Option<u32> {
    if off + 4 > bytes.len() {
        return None;
    }
    Some(u32::from_le_bytes([
        bytes[off],
        bytes[off + 1],
        bytes[off + 2],
        bytes[off + 3],
    ]))
}

fn image_uint_value(dims: Dims, data: Vec<f64>, kind: adytum_core::IntKind) -> Value {
    let ints: Vec<i64> = data.iter().map(|&v| v.round() as i64).collect();
    Value::Int(adytum_core::IntArray::from_column_major_saturating(
        kind, dims, ints,
    ))
}

fn imread_bmp(bytes: &[u8]) -> R {
    if bytes.len() < 54 || &bytes[0..2] != b"BM" {
        return Err(rt_error("Adytum:ImageFormat", "bmp: invalid header"));
    }
    let pixel_off = bmp_u32(bytes, 10)
        .ok_or_else(|| rt_error("Adytum:ImageFormat", "bmp: bad offset"))?
        as usize;
    let width_i = bmp_u32(bytes, 18).unwrap_or(0) as i32;
    let height_i = bmp_u32(bytes, 22).unwrap_or(0) as i32;
    let bpp = bmp_u16(bytes, 28).unwrap_or(0);
    let comp = bmp_u32(bytes, 30).unwrap_or(0);
    if bpp != 8 && bpp != 24 && bpp != 32 {
        return Err(rt_error(
            "Adytum:ImageFormat",
            "bmp: only 8/24/32-bit BMP is supported",
        ));
    }
    if comp != 0 {
        return Err(rt_error(
            "Adytum:ImageFormat",
            "bmp: compressed BMP not supported",
        ));
    }
    let width = width_i.unsigned_abs() as usize;
    let height = height_i.unsigned_abs() as usize;
    if width == 0 || height == 0 {
        return Err(rt_error("Adytum:ImageFormat", "bmp: empty image"));
    }
    let top_down = height_i < 0;
    let bytes_pp = (bpp / 8) as usize;
    let stride = (width * bytes_pp).div_ceil(4) * 4;
    if pixel_off + stride * height > bytes.len() {
        return Err(rt_error("Adytum:ImageFormat", "bmp: truncated pixel data"));
    }
    if bpp == 8 {
        // 8-bit paletted BMP. A grayscale identity palette is returned as a
        // 2-D grayscale image, matching MATLAB's imread of grayscale BMPs.
        let palette_len = pixel_off.saturating_sub(54) / 4;
        let mut gray = true;
        let mut palette = vec![[0u8; 3]; 256];
        for i in 0..256 {
            let entry = if i < palette_len {
                let off = 54 + i * 4;
                [bytes[off + 2], bytes[off + 1], bytes[off]]
            } else {
                [i as u8; 3]
            };
            palette[i] = entry;
            if entry != [i as u8; 3] {
                gray = false;
            }
        }
        let mut data = vec![0.0f64; width * height];
        for r in 0..height {
            let src_row = if top_down { r } else { height - 1 - r };
            let base = pixel_off + src_row * stride;
            for c in 0..width {
                let idx = bytes[base + c] as usize;
                let rgb = palette[idx];
                data[r + c * height] = if gray {
                    rgb[0] as f64
                } else {
                    (0.299 * rgb[0] as f64 + 0.587 * rgb[1] as f64 + 0.114 * rgb[2] as f64).round()
                };
            }
        }
        return Ok(image_uint_value(
            Dims::matrix(height, width),
            data,
            adytum_core::IntKind::U8,
        ));
    }
    let mut data = vec![0.0f64; width * height * 3];
    for r in 0..height {
        let src_row = if top_down { r } else { height - 1 - r };
        let base = pixel_off + src_row * stride;
        for c in 0..width {
            let p = base + c * bytes_pp;
            let b = bytes[p] as f64;
            let g = bytes[p + 1] as f64;
            let red = bytes[p + 2] as f64;
            let idx = r + c * height;
            data[idx] = red;
            data[idx + height * width] = g;
            data[idx + 2 * height * width] = b;
        }
    }
    Ok(image_uint_value(
        Dims::new(vec![height, width, 3]),
        data,
        adytum_core::IntKind::U8,
    ))
}

fn imwrite_bmp(path: &str, dims: &Dims, data: &[f64]) -> Result<(), AdytumError> {
    let rows = dims.rows();
    let cols = dims.cols();
    let channels = if dims.ndims() >= 3 {
        dims.as_slice()[2]
    } else {
        1
    };
    if channels != 1 && channels != 3 {
        return Err(rt_error(
            "Adytum:ImageFormat",
            "imwrite: BMP requires 1-channel grayscale or 3-channel RGB",
        ));
    }
    let bytes_pp = channels;
    let stride = (cols * bytes_pp).div_ceil(4) * 4;
    let pixel_size = stride * rows;
    let palette_size = if channels == 1 { 256 * 4 } else { 0 };
    let pixel_off = 54 + palette_size;
    let file_size = pixel_off + pixel_size;
    let mut out = vec![0u8; file_size];
    out[0] = b'B';
    out[1] = b'M';
    out[2..6].copy_from_slice(&(file_size as u32).to_le_bytes());
    out[10..14].copy_from_slice(&(pixel_off as u32).to_le_bytes());
    out[14..18].copy_from_slice(&40u32.to_le_bytes());
    out[18..22].copy_from_slice(&(cols as i32).to_le_bytes());
    out[22..26].copy_from_slice(&(rows as i32).to_le_bytes());
    out[26..28].copy_from_slice(&1u16.to_le_bytes());
    out[28..30].copy_from_slice(&((bytes_pp * 8) as u16).to_le_bytes());
    out[30..34].copy_from_slice(&0u32.to_le_bytes());
    out[34..38].copy_from_slice(&(pixel_size as u32).to_le_bytes());
    if channels == 1 {
        out[46..50].copy_from_slice(&256u32.to_le_bytes());
        for i in 0..=255u8 {
            let off = 54 + i as usize * 4;
            out[off] = i;
            out[off + 1] = i;
            out[off + 2] = i;
        }
    }
    for r in 0..rows {
        let dst_row = rows - 1 - r;
        let base = pixel_off + dst_row * stride;
        for c in 0..cols {
            let idx = r + c * rows;
            let p = base + c * bytes_pp;
            if channels == 1 {
                out[p] = data[idx].round().clamp(0.0, 255.0) as u8;
            } else {
                let red = data[idx].round().clamp(0.0, 255.0) as u8;
                let green = data[idx + rows * cols].round().clamp(0.0, 255.0) as u8;
                let blue = data[idx + 2 * rows * cols].round().clamp(0.0, 255.0) as u8;
                out[p] = blue;
                out[p + 1] = green;
                out[p + 2] = red;
            }
        }
    }
    std::fs::write(path, out).map_err(|e| {
        rt_error(
            "Adytum:FileWrite",
            format!("imwrite: cannot write {path}: {e}"),
        )
    })
}

fn imread_png(bytes: &[u8]) -> R {
    use std::io::Read;
    let mut pos = 8usize;
    let mut width = 0usize;
    let mut height = 0usize;
    let mut bit_depth = 0u8;
    let mut color_type = 0u8;
    let mut interlace = 0u8;
    let mut idat: Vec<u8> = Vec::new();
    loop {
        let len = png_u32(bytes, pos)
            .ok_or_else(|| rt_error("Adytum:ImageFormat", "png: truncated chunk"))?
            as usize;
        if pos + 8 + len + 4 > bytes.len() {
            return Err(rt_error("Adytum:ImageFormat", "png: truncated chunk data"));
        }
        let typ = &bytes[pos + 4..pos + 8];
        let data = &bytes[pos + 8..pos + 8 + len];
        pos += 12 + len;
        if typ == b"IHDR" {
            if len < 13 {
                return Err(rt_error("Adytum:ImageFormat", "png: bad IHDR"));
            }
            width = png_u32(data, 0).unwrap_or(0) as usize;
            height = png_u32(data, 4).unwrap_or(0) as usize;
            bit_depth = data[8];
            color_type = data[9];
            interlace = data[12];
        } else if typ == b"IDAT" {
            idat.extend_from_slice(data);
        } else if typ == b"IEND" {
            break;
        }
    }
    if width == 0 || height == 0 {
        return Err(rt_error("Adytum:ImageFormat", "png: missing IHDR"));
    }
    if (bit_depth != 8 && bit_depth != 16) || interlace != 0 {
        return Err(rt_error(
            "Adytum:ImageFormat",
            "png: only 8/16-bit non-interlaced PNG is supported",
        ));
    }
    let bytes_ps = if bit_depth == 16 { 2 } else { 1 };
    let channels = match color_type {
        0 => 1,
        2 => 3,
        4 => 2,
        6 => 4,
        _ => {
            return Err(rt_error(
                "Adytum:ImageFormat",
                "png: unsupported color type",
            ));
        }
    };
    let mut z = flate2::read::ZlibDecoder::new(&idat[..]);
    let mut raw = Vec::new();
    z.read_to_end(&mut raw)
        .map_err(|_| rt_error("Adytum:ImageFormat", "png: bad compressed data"))?;
    let bpp = channels * bytes_ps;
    let row_len = width * bpp;
    if raw.len() < height * (row_len + 1) {
        return Err(rt_error("Adytum:ImageFormat", "png: truncated scanlines"));
    }
    let mut pixels = vec![0u8; height * row_len];
    let mut p = 0usize;
    for y in 0..height {
        let filter = raw[p];
        p += 1;
        let row = &raw[p..p + row_len];
        p += row_len;
        for x in 0..row_len {
            let a = if x >= bpp {
                pixels[y * row_len + x - bpp]
            } else {
                0
            };
            let b = if y > 0 {
                pixels[(y - 1) * row_len + x]
            } else {
                0
            };
            let c = if x >= bpp && y > 0 {
                pixels[(y - 1) * row_len + x - bpp]
            } else {
                0
            };
            let v = row[x];
            let rec = match filter {
                0 => v,
                1 => v.wrapping_add(a),
                2 => v.wrapping_add(b),
                3 => v.wrapping_add(((a as u16 + b as u16) / 2) as u8),
                4 => v.wrapping_add(png_paeth(a, b, c)),
                _ => return Err(rt_error("Adytum:ImageFormat", "png: bad filter")),
            };
            pixels[y * row_len + x] = rec;
        }
    }
    let sample = |row: usize, col: usize, ch: usize| -> f64 {
        let off = row * row_len + (col * channels + ch) * bytes_ps;
        if bit_depth == 8 {
            pixels[off] as f64
        } else {
            (((pixels[off] as u16) << 8) | pixels[off + 1] as u16) as f64
        }
    };
    if channels == 1 {
        let mut data = vec![0.0f64; width * height];
        for r in 0..height {
            for c in 0..width {
                data[c * height + r] = sample(r, c, 0);
            }
        }
        let kind = if bit_depth == 8 {
            adytum_core::IntKind::U8
        } else {
            adytum_core::IntKind::U16
        };
        return Ok(image_uint_value(Dims::matrix(height, width), data, kind));
    }
    let mut data = vec![0.0f64; width * height * channels];
    for r in 0..height {
        for c in 0..width {
            for k in 0..channels {
                data[r + c * height + k * height * width] = sample(r, c, k);
            }
        }
    }
    let kind = if bit_depth == 8 {
        adytum_core::IntKind::U8
    } else {
        adytum_core::IntKind::U16
    };
    Ok(image_uint_value(
        Dims::new(vec![height, width, channels]),
        data,
        kind,
    ))
}

fn imwrite_png(path: &str, dims: &Dims, data: &[f64]) -> Result<(), AdytumError> {
    use std::io::Write;
    let rows = dims.rows();
    let cols = dims.cols();
    let channels = if dims.ndims() >= 3 {
        dims.as_slice()[2]
    } else {
        1
    };
    if channels != 1 && channels != 3 && channels != 4 {
        return Err(rt_error(
            "Adytum:ImageFormat",
            "imwrite: PNG supports 1, 3 or 4 channels",
        ));
    }
    let depth16 = data.iter().any(|v| v.round() > 255.0);
    let maxv = if depth16 { 65535.0 } else { 255.0 };
    let bytes_ps = if depth16 { 2 } else { 1 };
    let mut raw = Vec::with_capacity(rows * (cols * channels * bytes_ps + 1));
    for r in 0..rows {
        raw.push(0u8);
        for c in 0..cols {
            for k in 0..channels {
                let idx = if channels == 1 {
                    c * rows + r
                } else {
                    r + c * rows + k * rows * cols
                };
                let v = data[idx].round().clamp(0.0, maxv) as u16;
                if depth16 {
                    raw.push((v >> 8) as u8);
                    raw.push((v & 0xff) as u8);
                } else {
                    raw.push(v as u8);
                }
            }
        }
    }
    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(&raw)
        .map_err(|e| rt_error("Adytum:ImageFormat", format!("png: {e}")))?;
    let comp = enc
        .finish()
        .map_err(|e| rt_error("Adytum:ImageFormat", format!("png: {e}")))?;
    let color_type: u8 = match channels {
        1 => 0,
        3 => 2,
        _ => 6,
    };
    let mut out = Vec::new();
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(cols as u32).to_be_bytes());
    ihdr.extend_from_slice(&(rows as u32).to_be_bytes());
    ihdr.push(if depth16 { 16 } else { 8 });
    ihdr.push(color_type);
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    png_push_chunk(&mut out, b"IHDR", &ihdr);
    png_push_chunk(&mut out, b"IDAT", &comp);
    png_push_chunk(&mut out, b"IEND", &[]);
    std::fs::write(path, out).map_err(|e| {
        rt_error(
            "Adytum:FileWrite",
            format!("imwrite: cannot write {path}: {e}"),
        )
    })
}

/// Builtin `imshow(A)`: displays a matrix through the wireframe image plot.
pub fn imshow(args: &[Value]) -> R {
    crate::graphics::imagesc(args)
}

// ---------------------------------------------------------------------------
// FFI: loadlibrary / calllib / libisloaded / unloadlibrary (MB-08)
// ---------------------------------------------------------------------------

/// Builtin `loadlibrary(name)`: loads a shared library (by name or path).
#[cfg(not(target_arch = "wasm32"))]
pub fn loadlibrary(args: &[Value]) -> R {
    let name = as_text(first(args)?, "loadlibrary")?;
    adytum_ffi::load(&name).map_err(|e| rt_error("Adytum:FfiError", e))?;
    Ok(Value::logical_scalar(true))
}

/// Builtin `loadlibrary(name)`: not available on wasm targets.
#[cfg(target_arch = "wasm32")]
pub fn loadlibrary(_args: &[Value]) -> R {
    Err(rt_error(
        "Adytum:Unsupported",
        "loadlibrary is not available on wasm",
    ))
}

/// Builtin `calllib(name, func, args...)`: calls a C symbol returning f64
/// (up to 4 numeric arguments).
#[cfg(not(target_arch = "wasm32"))]
pub fn calllib(args: &[Value]) -> R {
    let name = as_text(first(args)?, "calllib")?;
    let func = as_text(
        args.get(1).ok_or_else(|| {
            rt_error(
                "Adytum:InvalidCall",
                "calllib: expected (library, function, ...)",
            )
        })?,
        "calllib",
    )?;
    let mut fargs = Vec::new();
    for a in args.iter().skip(2) {
        fargs.push(a.as_f64().unwrap_or(0.0));
    }
    let r = adytum_ffi::call(&name, &func, &fargs).map_err(|e| rt_error("Adytum:FfiError", e))?;
    Ok(Value::scalar(r))
}

/// Builtin `calllib`: not available on wasm targets.
#[cfg(target_arch = "wasm32")]
pub fn calllib(_args: &[Value]) -> R {
    Err(rt_error(
        "Adytum:Unsupported",
        "calllib is not available on wasm",
    ))
}

/// Builtin `libisloaded(name)`.
#[cfg(not(target_arch = "wasm32"))]
pub fn libisloaded(args: &[Value]) -> R {
    let name = as_text(first(args)?, "libisloaded")?;
    Ok(Value::logical_scalar(adytum_ffi::is_loaded(&name)))
}

/// Builtin `libisloaded`: not available on wasm targets.
#[cfg(target_arch = "wasm32")]
pub fn libisloaded(_args: &[Value]) -> R {
    Ok(Value::logical_scalar(false))
}

/// Builtin `unloadlibrary(name)`.
#[cfg(not(target_arch = "wasm32"))]
pub fn unloadlibrary(args: &[Value]) -> R {
    let name = as_text(first(args)?, "unloadlibrary")?;
    adytum_ffi::unload(&name).map_err(|e| rt_error("Adytum:FfiError", e))?;
    Ok(Value::empty_double())
}

/// Builtin `unloadlibrary`: not available on wasm targets.
#[cfg(target_arch = "wasm32")]
pub fn unloadlibrary(_args: &[Value]) -> R {
    Err(rt_error(
        "Adytum:Unsupported",
        "unloadlibrary is not available on wasm",
    ))
}

// ---------------------------------------------------------------------------
// Table <-> array conversions (table2array / array2table)
// ---------------------------------------------------------------------------

/// Builtin `table2array(T)`: concatenate the table columns horizontally.
pub fn table2array(args: &[Value]) -> R {
    let t = first(args)?;
    let Value::Table(table) = t else {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "table2array: expected a table",
        ));
    };
    if table.columns.is_empty() {
        return Ok(Value::empty_double());
    }
    let all_numeric = table.columns.iter().all(|c| {
        matches!(
            c,
            Value::Double(_) | Value::Single(_) | Value::Int(_) | Value::Logical(_)
        )
    });
    if !all_numeric {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "table2array: all table variables must be numeric",
        ));
    }
    cat_along(2, &table.columns)
}

/// Builtin `array2table(A)`: columns become `Var1..Varn` table variables.
pub fn array2table(args: &[Value]) -> R {
    let (dims, data) = real_data(first(args)?)?;
    let (rows, cols) = (dims.rows(), dims.cols());
    let mut names: Vec<String> = (1..=cols).map(|c| format!("Var{c}")).collect();
    let mut row_names: Option<Vec<String>> = None;
    let mut i = 1usize;
    while i + 1 < args.len() {
        let key = as_text(&args[i], "array2table")?.to_ascii_lowercase();
        let val = &args[i + 1];
        match key.as_str() {
            "variablenames" => {
                names = list_of_text(val, "array2table").ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidArgument",
                        "array2table: VariableNames must be a cell array of names",
                    )
                })?;
            }
            "rownames" => {
                row_names = Some(list_of_text(val, "array2table").ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidArgument",
                        "array2table: RowNames must be a cell array of names",
                    )
                })?);
            }
            other => {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    format!("array2table: unsupported option '{other}'"),
                ));
            }
        }
        i += 2;
    }
    let mut columns = Vec::with_capacity(cols);
    for c in 0..cols {
        let mut col = Vec::with_capacity(rows);
        for r in 0..rows {
            col.push(data[c * rows + r]);
        }
        columns.push(Value::Double(NumericArray::from_column_major(
            Dims::matrix(rows, 1),
            col,
        )));
    }
    let mut table = adytum_core::TableValue::from_columns(names, columns)?;
    if let Some(rn) = row_names {
        table.set_row_names(rn)?;
    }
    Ok(Value::Table(table))
}

/// Text list from a cellstr, string array or char row.
fn list_of_text(v: &Value, who: &str) -> Option<Vec<String>> {
    match v {
        Value::Cell(c) => {
            let mut out = Vec::with_capacity(c.numel());
            for item in c.data() {
                match item {
                    Value::Char(ch) => out.push(ch.as_string()),
                    Value::String(sa) => out.push(sa.data().first().cloned().unwrap_or_default()),
                    _ => return None,
                }
            }
            Some(out)
        }
        Value::String(sa) => Some(sa.data().to_vec()),
        Value::Char(a) => Some(vec![a.as_string()]),
        _ => {
            let _ = who;
            None
        }
    }
}

// ---------------------------------------------------------------------------
// Filesystem helpers: dir / mkdir / rmdir / delete / copyfile / movefile
// ---------------------------------------------------------------------------

fn glob_match(name: &str, pattern: &str) -> bool {
    fn m(n: &[char], p: &[char]) -> bool {
        if p.is_empty() {
            return n.is_empty();
        }
        match p[0] {
            '*' => m(n, &p[1..]) || (!n.is_empty() && m(&n[1..], p)),
            c => !n.is_empty() && (c == '?' || c == n[0]) && m(&n[1..], &p[1..]),
        }
    }
    let n: Vec<char> = name.chars().collect();
    let p: Vec<char> = pattern.chars().collect();
    m(&n, &p)
}

/// Builtin `dir(pattern)`: struct array with `name`, `folder`, `bytes`,
/// `isdir` fields (`*`/`?` wildcards on the file name).
pub fn dir_fn(args: &[Value]) -> R {
    let pattern = if args.is_empty() {
        "*".to_string()
    } else {
        as_text(first(args)?, "dir")?
    };
    let path = std::path::Path::new(&pattern);
    let (dir, file_pat) = if path.is_dir() {
        (path.to_path_buf(), "*".to_string())
    } else {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "*".to_string());
        (parent, name)
    };
    let folder = dir.to_string_lossy().to_string();
    let mut entries: Vec<(String, f64, bool)> = Vec::new();
    let listing_dir = file_pat == "*";
    if listing_dir && dir.is_dir() {
        for special in [".", ".."] {
            let p = dir.join(special);
            let meta = std::fs::metadata(&p).ok();
            let bytes = meta.as_ref().map(|m| m.len() as f64).unwrap_or(0.0);
            entries.push((special.to_string(), bytes, true));
        }
    }
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if !glob_match(&n, &file_pat) {
                continue;
            }
            let meta = e.metadata().ok();
            let isdir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            let bytes = if isdir {
                0.0
            } else {
                meta.as_ref().map(|m| m.len() as f64).unwrap_or(0.0)
            };
            entries.push((n, bytes, isdir));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let n = entries.len();
    let fields = vec![
        "name".to_string(),
        "folder".to_string(),
        "bytes".to_string(),
        "isdir".to_string(),
    ];
    let mut data = Vec::with_capacity(n * 4);
    for (name, bytes, isdir) in entries {
        data.push(Value::Char(CharArray::row(&name)));
        data.push(Value::Char(CharArray::row(&folder)));
        data.push(Value::scalar(bytes));
        data.push(Value::logical_scalar(isdir));
    }
    Ok(Value::Struct(StructArray::from_column_major(
        Dims::matrix(n, 1),
        fields,
        data,
    )))
}

/// Builtin `mkdir(path)`: create directory (including parents).
pub fn mkdir_fn(args: &[Value]) -> R {
    let path = as_text(first(args)?, "mkdir")?;
    std::fs::create_dir_all(&path)
        .map_err(|e| rt_error("Adytum:FileWrite", format!("mkdir: {path}: {e}")))?;
    Ok(Value::logical_scalar(true))
}

/// Builtin `rmdir(path)`: remove a directory tree.
pub fn rmdir_fn(args: &[Value]) -> R {
    let path = as_text(first(args)?, "rmdir")?;
    std::fs::remove_dir_all(&path)
        .map_err(|e| rt_error("Adytum:FileWrite", format!("rmdir: {path}: {e}")))?;
    Ok(Value::logical_scalar(true))
}

/// Builtin `delete(path_or_handle)`: remove a file, close a figure, or delete
/// a graphics/listener handle.
pub fn delete_fn(args: &[Value]) -> R {
    let v = first(args)?;
    match v {
        Value::Char(_) | Value::String(_) => {
            let path = as_text(v, "delete")?;
            std::fs::remove_file(&path)
                .map_err(|e| rt_error("Adytum:FileWrite", format!("delete: {path}: {e}")))?;
            Ok(Value::empty_double())
        }
        Value::ClassObject(obj) => {
            // Deleting a listener/object handle unregisters its listeners.
            let mut updated = obj.clone();
            updated.set(
                "__listeners__",
                Value::Cell(CellArray::from_column_major(Dims::matrix(0, 0), Vec::new())),
            );
            Ok(Value::empty_double())
        }
        Value::Struct(st)
            if st
                .slot_of("Type")
                .and_then(|i| st.data().get(i))
                .map(|v| match v {
                    Value::Char(c) => c.as_string() == "listener",
                    _ => false,
                })
                .unwrap_or(false) =>
        {
            // `delete(listener)` removes only that listener from its source.
            let id = st
                .slot_of("Id")
                .and_then(|i| st.data().get(i))
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            let Some(Value::ClassObject(src)) =
                st.slot_of("Source").and_then(|i| st.data().get(i)).cloned()
            else {
                return Ok(Value::empty_double());
            };
            let mut updated = src.clone();
            let remaining: Vec<Value> = match src.get("__listeners__") {
                Some(Value::Cell(c)) => c
                    .data()
                    .iter()
                    .filter(|l| match l {
                        Value::Struct(ls) => ls
                            .slot_of("Id")
                            .and_then(|i| ls.data().get(i))
                            .and_then(Value::as_f64)
                            .map(|x| x != id)
                            .unwrap_or(true),
                        _ => true,
                    })
                    .cloned()
                    .collect(),
                Some(other) => vec![other],
                None => Vec::new(),
            };
            let n = remaining.len();
            updated.set(
                "__listeners__",
                Value::Cell(CellArray::from_column_major(Dims::matrix(1, n), remaining)),
            );
            Ok(Value::empty_double())
        }
        Value::Handle(_) => Ok(Value::empty_double()),
        _ => {
            crate::graphics::delete_handle(v)?;
            Ok(Value::empty_double())
        }
    }
}

/// Builtin `copyfile(src, dst)`: copy a file.
pub fn copyfile_fn(args: &[Value]) -> R {
    let src = as_text(first(args)?, "copyfile")?;
    let dst = as_text(second(args)?, "copyfile")?;
    std::fs::copy(&src, &dst)
        .map_err(|e| rt_error("Adytum:FileWrite", format!("copyfile: {src} -> {dst}: {e}")))?;
    Ok(Value::logical_scalar(true))
}

/// Builtin `movefile(src, dst)`: rename/move a file.
pub fn movefile_fn(args: &[Value]) -> R {
    let src = as_text(first(args)?, "movefile")?;
    let dst = as_text(second(args)?, "movefile")?;
    if std::fs::rename(&src, &dst).is_err() {
        std::fs::copy(&src, &dst)
            .map_err(|e| rt_error("Adytum:FileWrite", format!("movefile: {src} -> {dst}: {e}")))?;
        let _ = std::fs::remove_file(&src);
    }
    Ok(Value::logical_scalar(true))
}

/// Builtin `isfile(path)`.
pub fn isfile_fn(args: &[Value]) -> R {
    let path = as_text(first(args)?, "isfile")?;
    Ok(Value::logical_scalar(
        std::fs::metadata(&path)
            .map(|m| m.is_file())
            .unwrap_or(false),
    ))
}

/// Builtin `isfolder(path)`.
pub fn isfolder_fn(args: &[Value]) -> R {
    let path = as_text(first(args)?, "isfolder")?;
    Ok(Value::logical_scalar(
        std::fs::metadata(&path)
            .map(|m| m.is_dir())
            .unwrap_or(false),
    ))
}

/// Builtin `isabsolute(path)`.
pub fn isabsolute_fn(args: &[Value]) -> R {
    let path = as_text(first(args)?, "isabsolute")?;
    Ok(Value::logical_scalar(
        std::path::Path::new(&path).is_absolute(),
    ))
}

/// Builtin `clc()`: no-op (headless console).
pub fn clc_fn(_args: &[Value]) -> R {
    Ok(Value::empty_double())
}

/// Builtin `pause(seconds)`: sleep for the given number of seconds (default 0,
/// capped at 60). No-op on wasm (no thread sleep).
pub fn pause_fn(args: &[Value]) -> R {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let secs = args
            .first()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0)
            .clamp(0.0, 60.0);
        if secs > 0.0 {
            std::thread::sleep(std::time::Duration::from_secs_f64(secs));
        }
    }
    let _ = args;
    Ok(Value::empty_double())
}

/// Builtin `beep()`: no-op (no audio device in a headless runtime).
pub fn beep_fn(_args: &[Value]) -> R {
    Ok(Value::empty_double())
}

/// Builtin `more(...)`: no-op (paging is not needed in a headless runtime).
pub fn more_fn(_args: &[Value]) -> R {
    Ok(Value::empty_double())
}

/// Builtin `echo(...)`: no-op (command echoing not implemented).
pub fn echo_fn(_args: &[Value]) -> R {
    Ok(Value::empty_double())
}

/// Builtin `diary(...)`: no-op (session logging not implemented).
pub fn diary_fn(_args: &[Value]) -> R {
    Ok(Value::empty_double())
}

/// Builtin `system` / `unix`: run a shell command via `sh -c` and return
/// `[status, stdout]` (`status` is the numeric exit code, stdout is char;
/// stderr is ignored). Shared by `system` and `unix`.
pub fn system_fn(args: &[Value], nout: usize) -> Result<Vec<Value>, AdytumError> {
    let cmd = text_arg(first(args)?, "system")?;
    if cmd.trim().is_empty() {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "system: command must not be empty",
        ));
    }
    let output = std::process::Command::new("sh")
        .arg("-c")
        .arg(&cmd)
        .output()
        .map_err(|e| rt_error("Adytum:SystemError", format!("system: {e}")))?;
    let status = output.status.code().unwrap_or(-1) as f64;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut vals = vec![Value::scalar(status)];
    if nout >= 2 {
        vals.push(Value::Char(CharArray::row(&stdout)));
    }
    Ok(vals)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(data: Vec<f64>) -> Value {
        row(data)
    }

    #[test]
    fn sets_and_sort() {
        let out = sort(&[v(vec![3.0, 1.0, 2.0])]).unwrap();
        assert_eq!(real_data(&out).unwrap().1, vec![1.0, 2.0, 3.0]);
        let out = unique(&[v(vec![2.0, 1.0, 2.0, 1.0])]).unwrap();
        assert_eq!(real_data(&out).unwrap().1, vec![1.0, 2.0]);
        let m = ismember(&[v(vec![1.0, 5.0]), v(vec![5.0, 1.0])]).unwrap();
        match m {
            Value::Logical(a) => assert_eq!(a.data(), &[true, true]),
            other => panic!("unexpected {:?}", other),
        }
        let out = setdiff(&[v(vec![1.0, 2.0, 3.0]), v(vec![2.0])]).unwrap();
        assert_eq!(real_data(&out).unwrap().1, vec![1.0, 3.0]);
        let out = intersect(&[v(vec![1.0, 2.0, 3.0]), v(vec![2.0, 4.0])]).unwrap();
        assert_eq!(real_data(&out).unwrap().1, vec![2.0]);
        let out = union(&[v(vec![1.0, 2.0]), v(vec![2.0, 3.0])]).unwrap();
        assert_eq!(real_data(&out).unwrap().1, vec![1.0, 2.0, 3.0]);
    }

    #[test]
    fn number_theory() {
        assert_eq!(
            factorial(&[Value::scalar(5.0)]).unwrap().as_f64(),
            Some(120.0)
        );
        assert_eq!(
            nchoosek(&[Value::scalar(5.0), Value::scalar(2.0)])
                .unwrap()
                .as_f64(),
            Some(10.0)
        );
        let p = primes(&[Value::scalar(10.0)]).unwrap();
        assert_eq!(real_data(&p).unwrap().1, vec![2.0, 3.0, 5.0, 7.0]);
        let ip = isprime(&[v(vec![2.0, 4.0, 7.0])]).unwrap();
        match ip {
            Value::Logical(a) => assert_eq!(a.data(), &[true, false, true]),
            other => panic!("unexpected {:?}", other),
        }
    }

    #[test]
    fn strings() {
        assert_eq!(
            as_text(
                &strcat_fn(&[
                    Value::Char(CharArray::row("ab")),
                    Value::Char(CharArray::row("cd"))
                ])
                .unwrap(),
                "test"
            )
            .unwrap(),
            "abcd"
        );
        let out = strrep(&[
            Value::Char(CharArray::row("aXbX")),
            Value::Char(CharArray::row("X")),
            Value::Char(CharArray::row("-")),
        ])
        .unwrap();
        assert_eq!(as_text(&out, "test").unwrap(), "a-b-");
        let out = upper(&[Value::Char(CharArray::row("abc"))]).unwrap();
        assert_eq!(as_text(&out, "test").unwrap(), "ABC");
        let out = str2double(&[Value::Char(CharArray::row("3.5"))]).unwrap();
        assert_eq!(out.as_f64(), Some(3.5));
        let out = dec2bin(&[Value::scalar(5.0)]).unwrap();
        assert_eq!(as_text(&out, "test").unwrap(), "101");
    }

    #[test]
    fn structs() {
        let s = struct_fn(&[
            Value::Char(CharArray::row("a")),
            Value::scalar(1.0),
            Value::Char(CharArray::row("b")),
            Value::Char(CharArray::row("x")),
        ])
        .unwrap();
        assert_eq!(
            getfield(&[s.clone(), Value::Char(CharArray::row("a"))])
                .unwrap()
                .as_f64(),
            Some(1.0)
        );
        let names = fieldnames(std::slice::from_ref(&s)).unwrap();
        match names {
            Value::Cell(c) => assert_eq!(c.numel(), 2),
            other => panic!("unexpected {:?}", other),
        }
        let removed = rmfield(&[s, Value::Char(CharArray::row("b"))]).unwrap();
        match removed {
            Value::Struct(st) => assert_eq!(st.nfields(), 1),
            other => panic!("unexpected {:?}", other),
        }
    }

    #[test]
    fn shape() {
        let a = Value::Double(NumericArray::from_column_major(
            Dims::matrix(2, 2),
            vec![1.0, 2.0, 3.0, 4.0],
        ));
        let out = flipud(std::slice::from_ref(&a)).unwrap();
        assert_eq!(real_data(&out).unwrap().1, vec![2.0, 1.0, 4.0, 3.0]);
        let out = transpose_double(&a).unwrap();
        assert_eq!(real_data(&out).unwrap().1, vec![1.0, 3.0, 2.0, 4.0]);
        let t = tril(std::slice::from_ref(&a)).unwrap();
        assert_eq!(real_data(&t).unwrap().1, vec![1.0, 2.0, 0.0, 4.0]);
        let u = triu(&[a]).unwrap();
        assert_eq!(real_data(&u).unwrap().1, vec![1.0, 0.0, 3.0, 4.0]);
    }
}
