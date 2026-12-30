//! Builtin `fft` / `ifft` (RT-02b): Rust FFT kernels with shape-preserving
//! `dim` handling — radix-2 (power of two), mixed radix (factors 3/5) and
//! Bluestein for arbitrary lengths.

use adytum_core::{AdytumError, Complex, ComplexArray, Dims, Value, rt_error};

const PI: f64 = std::f64::consts::PI;

fn cpow(base: Complex, mut e: i64) -> Complex {
    let mut result = Complex::new(1.0, 0.0);
    let mut b = base;
    while e > 0 {
        if e & 1 == 1 {
            result = result * b;
        }
        b = b * b;
        e >>= 1;
    }
    result
}

fn fft_radix2(a: &mut [Complex], inverse: bool) {
    let n = a.len();
    if n <= 1 {
        return;
    }
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            a.swap(i, j);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut len = 2usize;
    while len <= n {
        let ang = sign * 2.0 * PI / len as f64;
        let wlen = Complex::new(0.0, ang).exp();
        let mut i = 0usize;
        while i < n {
            let mut w = Complex::new(1.0, 0.0);
            for k in 0..len / 2 {
                let u = a[i + k];
                let v = a[i + k + len / 2] * w;
                a[i + k] = u + v;
                a[i + k + len / 2] = u - v;
                w = w * wlen;
            }
            i += len;
        }
        len <<= 1;
    }
}

fn bluestein(a: &[Complex], inverse: bool) -> Vec<Complex> {
    let n = a.len();
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut chirp = vec![Complex::default(); n];
    for (k, c) in chirp.iter_mut().enumerate() {
        let ang = sign * PI * ((k * k) as f64) / n as f64;
        *c = Complex::new(0.0, ang).exp();
    }
    let mut m = 1usize;
    while m < 2 * n.saturating_sub(1) {
        m <<= 1;
    }
    let mut fa = vec![Complex::default(); m];
    let mut fb = vec![Complex::default(); m];
    for j in 0..n {
        fa[j] = a[j] * chirp[j];
    }
    fb[0] = chirp[0].conj();
    for k in 1..n {
        let b = chirp[k].conj();
        fb[k] = b;
        fb[m - k] = b;
    }
    fft_radix2(&mut fa, false);
    fft_radix2(&mut fb, false);
    for i in 0..m {
        fa[i] = fa[i] * fb[i];
    }
    fft_radix2(&mut fa, true);
    let inv_m = 1.0 / m as f64;
    let mut out = vec![Complex::default(); n];
    for k in 0..n {
        out[k] = fa[k].scale(inv_m) * chirp[k];
    }
    out
}

fn fft_rec(a: &[Complex], inverse: bool) -> Vec<Complex> {
    let n = a.len();
    if n <= 1 {
        return a.to_vec();
    }
    if n.is_power_of_two() {
        let mut v = a.to_vec();
        fft_radix2(&mut v, inverse);
        return v;
    }
    let p = if n % 2 == 0 {
        2
    } else if n % 3 == 0 {
        3
    } else {
        5
    };
    let m = n / p;
    let mut parts: Vec<Vec<Complex>> = Vec::with_capacity(p);
    for r in 0..p {
        let sub: Vec<Complex> = (0..m).map(|j| a[j * p + r]).collect();
        parts.push(fft_rec(&sub, inverse));
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let wn = Complex::new(0.0, sign * 2.0 * PI / n as f64).exp();
    let wp = Complex::new(0.0, sign * 2.0 * PI / p as f64).exp();
    let mut wp_tab = vec![vec![Complex::new(1.0, 0.0); p]; p];
    for (r, row) in wp_tab.iter_mut().enumerate() {
        for (t, cell) in row.iter_mut().enumerate() {
            *cell = cpow(wp, (r * t) as i64);
        }
    }
    let mut out = vec![Complex::default(); n];
    let mut wk = Complex::new(1.0, 0.0);
    for k in 0..m {
        let mut w_rk = vec![Complex::new(1.0, 0.0); p];
        for r in 1..p {
            w_rk[r] = w_rk[r - 1] * wk;
        }
        for t in 0..p {
            let mut acc = Complex::default();
            for r in 0..p {
                acc = acc + parts[r][k] * w_rk[r] * wp_tab[r][t];
            }
            out[k + t * m] = acc;
        }
        wk = wk * wn;
    }
    out
}

fn fft1d(a: &mut [Complex], inverse: bool) {
    let n = a.len();
    if n <= 1 {
        return;
    }
    if n.is_power_of_two() {
        fft_radix2(a, inverse);
        return;
    }
    let mut rem = n;
    while rem % 2 == 0 {
        rem /= 2;
    }
    while rem % 3 == 0 {
        rem /= 3;
    }
    while rem % 5 == 0 {
        rem /= 5;
    }
    if rem == 1 {
        let out = fft_rec(a, inverse);
        a.copy_from_slice(&out);
    } else {
        let out = bluestein(a, inverse);
        a.copy_from_slice(&out);
    }
}

fn to_complex(value: &Value) -> Result<(Dims, Vec<Complex>), AdytumError> {
    match value {
        Value::Complex(a) => Ok((a.dims().clone(), a.data().to_vec())),
        Value::Double(a) => Ok((
            a.dims().clone(),
            a.data().iter().map(|&x| Complex::new(x, 0.0)).collect(),
        )),
        Value::Single(a) => Ok((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&x| Complex::new(x as f64, 0.0))
                .collect(),
        )),
        Value::Int(a) => Ok((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&x| Complex::new(x as f64, 0.0))
                .collect(),
        )),
        Value::Logical(a) => Ok((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&b| Complex::new(if b { 1.0 } else { 0.0 }, 0.0))
                .collect(),
        )),
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            "fft: expected a numeric array",
        )),
    }
}

fn fft_along_dim(
    data: &[Complex],
    shape: &[usize],
    dim: usize,
    n_opt: Option<usize>,
    inverse: bool,
) -> (Vec<usize>, Vec<Complex>) {
    let d = dim - 1;
    let cur = shape[d];
    let n = n_opt.unwrap_or(cur);
    let stride: usize = shape[..d].iter().product::<usize>();
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out_shape = shape.to_vec();
    out_shape[d] = n;
    let mut out = vec![Complex::default(); stride * outer * n];
    for o in 0..outer {
        for s in 0..stride {
            let mut line = vec![Complex::default(); n];
            for (k, slot) in line.iter_mut().enumerate().take(n.min(cur)) {
                *slot = data[o * stride * cur + k * stride + s];
            }
            fft1d(&mut line, inverse);
            if inverse && n > 0 {
                let sc = 1.0 / n as f64;
                for z in line.iter_mut() {
                    *z = z.scale(sc);
                }
            }
            for (k, z) in line.iter().enumerate() {
                out[o * stride * n + k * stride + s] = *z;
            }
        }
    }
    (out_shape, out)
}

fn parse_nonneg_int(v: &Value, what: &str) -> Result<Option<usize>, AdytumError> {
    match v {
        Value::Double(a) if a.numel() == 0 => Ok(None),
        _ => {
            let Some(fv) = v.as_f64() else {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    format!("{what} must be a numeric scalar"),
                ));
            };
            if !fv.is_finite() || fv < 0.0 || (fv - fv.round()).abs() > 1e-12 {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    format!("{what} must be a non-negative integer"),
                ));
            }
            Ok(Some(fv.round() as usize))
        }
    }
}

fn fft_impl(args: &[Value], inverse: bool) -> Result<Value, AdytumError> {
    let name = if inverse { "ifft" } else { "fft" };
    let Some(x) = args.first() else {
        return Err(rt_error(
            "Adytum:InvalidCall",
            format!("{name}: not enough input arguments"),
        ));
    };
    let (dims, data) = to_complex(x)?;
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    if shape.len() < 2 {
        shape.resize(2, 1);
    }
    let n_opt = match args.get(1) {
        None => None,
        Some(v) => parse_nonneg_int(v, name)?,
    };
    let dim = match args.get(2).and_then(|v| v.as_f64()) {
        Some(d) => {
            if !d.is_finite() || d < 1.0 || (d - d.round()).abs() > 1e-12 {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    format!("{name}: dim must be a positive integer"),
                ));
            }
            d.round() as usize
        }
        None => shape
            .iter()
            .position(|&s| s != 1)
            .map(|i| i + 1)
            .unwrap_or(1),
    };
    if dim > shape.len() {
        shape.resize(dim, 1);
    }
    let (out_shape, out) = fft_along_dim(&data, &shape, dim, n_opt, inverse);
    Ok(Value::Complex(ComplexArray::from_column_major(
        Dims::new(out_shape),
        out,
    )))
}

fn resize_to(data: &[Complex], shape: &[usize], new_shape: &[usize]) -> Vec<Complex> {
    let total: usize = new_shape.iter().product();
    let mut out = vec![Complex::default(); total];
    if total == 0 || data.is_empty() {
        return out;
    }
    let nd = shape.len();
    let mut new_stride = vec![1usize; nd];
    for i in 1..nd {
        new_stride[i] = new_stride[i - 1] * new_shape[i - 1];
    }
    for (oi, z) in data.iter().enumerate() {
        let mut rem = oi;
        let mut ni = 0usize;
        let mut ok = true;
        for d in 0..nd {
            let c = rem % shape[d];
            rem /= shape[d];
            if c >= new_shape[d] {
                ok = false;
                break;
            }
            ni += c * new_stride[d];
        }
        if ok {
            out[ni] = *z;
        }
    }
    out
}

fn fft2_impl(args: &[Value], inverse: bool) -> Result<Value, AdytumError> {
    let name = if inverse { "ifft2" } else { "fft2" };
    let Some(x) = args.first() else {
        return Err(rt_error(
            "Adytum:InvalidCall",
            format!("{name}: not enough input arguments"),
        ));
    };
    let (dims, data) = to_complex(x)?;
    let mut shape = dims.as_slice().to_vec();
    if shape.len() < 2 {
        shape.resize(2, 1);
    }
    let mut target = shape.clone();
    if let Some(v) = args.get(1) {
        if let Some(m) = parse_nonneg_int(v, name)? {
            target[0] = m;
        }
    }
    if let Some(v) = args.get(2) {
        if let Some(n) = parse_nonneg_int(v, name)? {
            target[1] = n;
        }
    }
    let mut cur_data = if target != shape {
        resize_to(&data, &shape, &target)
    } else {
        data
    };
    let mut cur_shape = target;
    for dim in 1..=2 {
        let (s2, d2) = fft_along_dim(&cur_data, &cur_shape, dim, None, inverse);
        cur_shape = s2;
        cur_data = d2;
    }
    Ok(Value::Complex(ComplexArray::from_column_major(
        Dims::new(cur_shape),
        cur_data,
    )))
}

fn fftn_impl(args: &[Value], inverse: bool) -> Result<Value, AdytumError> {
    let name = if inverse { "ifftn" } else { "fftn" };
    let Some(x) = args.first() else {
        return Err(rt_error(
            "Adytum:InvalidCall",
            format!("{name}: not enough input arguments"),
        ));
    };
    let (dims, mut data) = to_complex(x)?;
    let mut shape = dims.as_slice().to_vec();
    if shape.is_empty() {
        shape = vec![1, 1];
    }
    if let Some(v) = args.get(1) {
        let sz: Vec<usize> = match v {
            Value::Double(a) => {
                let mut out = Vec::with_capacity(a.numel());
                for &z in a.data() {
                    if !z.is_finite() || z < 0.0 || (z - z.round()).abs() > 1e-12 {
                        return Err(rt_error(
                            "Adytum:InvalidArgument",
                            format!("{name}: sz must contain non-negative integers"),
                        ));
                    }
                    out.push(z.round() as usize);
                }
                out
            }
            _ => {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    format!("{name}: sz must be a numeric vector"),
                ));
            }
        };
        if !sz.is_empty() {
            let nd = sz.len().max(shape.len());
            shape.resize(nd, 1);
            let mut target = shape.clone();
            for (i, &s) in sz.iter().enumerate() {
                target[i] = s;
            }
            if target != shape {
                data = resize_to(&data, &shape, &target);
            }
            shape = target;
        }
    }
    let mut cur_shape = shape;
    let mut cur_data = data;
    for dim in 1..=cur_shape.len() {
        let (s2, d2) = fft_along_dim(&cur_data, &cur_shape, dim, None, inverse);
        cur_shape = s2;
        cur_data = d2;
    }
    Ok(Value::Complex(ComplexArray::from_column_major(
        Dims::new(cur_shape),
        cur_data,
    )))
}

/// Builtin `fft2(x [, m [, n]])`.
pub fn fft2(args: &[Value]) -> Result<Value, AdytumError> {
    fft2_impl(args, false)
}

/// Builtin `ifft2(x [, m [, n]])`.
pub fn ifft2(args: &[Value]) -> Result<Value, AdytumError> {
    fft2_impl(args, true)
}

/// Builtin `fftn(x [, sz])`.
pub fn fftn(args: &[Value]) -> Result<Value, AdytumError> {
    fftn_impl(args, false)
}

/// Builtin `ifftn(x [, sz])`.
pub fn ifftn(args: &[Value]) -> Result<Value, AdytumError> {
    fftn_impl(args, true)
}

/// Builtin `fft(x [, n [, dim]])`.
pub fn fft(args: &[Value]) -> Result<Value, AdytumError> {
    fft_impl(args, false)
}

/// Builtin `ifft(x [, n [, dim]])`.
pub fn ifft(args: &[Value]) -> Result<Value, AdytumError> {
    fft_impl(args, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn naive_dft(x: &[Complex], inverse: bool) -> Vec<Complex> {
        let n = x.len();
        let sign = if inverse { 1.0 } else { -1.0 };
        let mut out = vec![Complex::default(); n];
        for (k, o) in out.iter_mut().enumerate() {
            let mut acc = Complex::default();
            for (j, xj) in x.iter().enumerate() {
                let ang = sign * 2.0 * PI * (j * k) as f64 / n as f64;
                acc = acc + *xj * Complex::new(0.0, ang).exp();
            }
            *o = acc;
        }
        out
    }

    fn sample(n: usize, phase: f64) -> Vec<Complex> {
        (0..n)
            .map(|k| {
                let t = k as f64;
                Complex::new((0.7 * t + phase).sin() + 0.05 * t, (0.3 * t).cos())
            })
            .collect()
    }

    fn cval(v: &Value) -> (Vec<usize>, Vec<Complex>) {
        match v {
            Value::Complex(a) => (a.dims().as_slice().to_vec(), a.data().to_vec()),
            other => panic!("expected complex result, got {:?}", other),
        }
    }

    #[test]
    fn fft_matches_naive_dft_lengths() {
        let mut lens: Vec<usize> = (1..=40).collect();
        lens.extend([64usize, 100, 256, 105, 125, 121]);
        for n in lens {
            let x = sample(n, 0.1);
            let mut v = x.clone();
            fft1d(&mut v, false);
            let want = naive_dft(&x, false);
            let mut max_err = 0.0f64;
            for i in 0..n {
                max_err = max_err.max((v[i] - want[i]).abs());
            }
            assert!(
                max_err <= 1e-9 * n as f64,
                "n={n}: max err {max_err:e} > {}",
                1e-9 * n as f64
            );
        }
    }

    #[test]
    fn fft_parseval_and_roundtrip() {
        let n = 64usize;
        let x = sample(n, 0.3);
        let mut v = x.clone();
        fft1d(&mut v, false);
        let sx: f64 = x.iter().map(|z| z.abs().powi(2)).sum();
        let sv: f64 = v.iter().map(|z| z.abs().powi(2)).sum();
        assert!((sv / n as f64 - sx).abs() < 1e-9 * sx.max(1.0));
        let mut back = v.clone();
        fft1d(&mut back, true);
        for z in back.iter_mut() {
            *z = z.scale(1.0 / n as f64);
        }
        let err = back
            .iter()
            .zip(x.iter())
            .map(|(a, b)| (*a - *b).abs())
            .fold(0.0f64, f64::max);
        assert!(err < 1e-12, "roundtrip err {err:e}");
    }

    #[test]
    fn ifft_roundtrip_scaled() {
        let x = [1.0f64, -1.0, 2.0, 0.5, 3.0];
        let v = Value::Double(adytum_core::NumericArray::from_column_major(
            Dims::matrix(1, 5),
            x.to_vec(),
        ));
        let f = fft(std::slice::from_ref(&v)).unwrap();
        let b = ifft(&[f]).unwrap();
        let (dims, data) = cval(&b);
        assert_eq!(dims, vec![1, 5]);
        for (i, xi) in x.iter().enumerate() {
            assert!((data[i] - Complex::new(*xi, 0.0)).abs() < 1e-12);
        }
    }

    #[test]
    fn fft_shapes_column_row_matrix() {
        // 32x1 column stays 32x1
        let col: Vec<f64> = (0..32).map(|k| (k as f64).sin()).collect();
        let v = Value::Double(adytum_core::NumericArray::from_column_major(
            Dims::matrix(32, 1),
            col.clone(),
        ));
        let (dims, data) = cval(&fft(&[v]).unwrap());
        assert_eq!(dims, vec![32, 1]);
        assert!((data.len() - 32) == 0);
        // 1x32 row stays 1x32
        let v = Value::Double(adytum_core::NumericArray::from_column_major(
            Dims::matrix(1, 32),
            col.clone(),
        ));
        let (dims, _) = cval(&fft(&[v]).unwrap());
        assert_eq!(dims, vec![1, 32]);
        // 4x4 matrix: column-wise FFT
        let data4: Vec<f64> = (0..16).map(|k| (k as f64) * 0.25 - 1.0).collect();
        let v = Value::Double(adytum_core::NumericArray::from_column_major(
            Dims::matrix(4, 4),
            data4.clone(),
        ));
        let (dims, out) = cval(&fft(&[v]).unwrap());
        assert_eq!(dims, vec![4, 4]);
        for c in 0..4usize {
            let mut colv = vec![Complex::default(); 4];
            for r in 0..4 {
                colv[r] = Complex::new(data4[r + c * 4], 0.0);
            }
            fft1d(&mut colv, false);
            for r in 0..4 {
                assert!((out[r + c * 4] - colv[r]).abs() < 1e-10);
            }
        }
    }

    #[test]
    fn fft_truncate_and_pad() {
        let x = sample(5, 0.0);
        let vf: Vec<f64> = x.iter().map(|z| z.re).collect();
        let row = Value::Double(adytum_core::NumericArray::from_column_major(
            Dims::matrix(1, 5),
            vf.clone(),
        ));
        let (d8, d) = cval(&fft(&[row.clone(), Value::scalar(8.0)]).unwrap());
        assert_eq!(d8, vec![1, 8]);
        for k in 5..8 {
            // padded input zeros -> spectrum is not simply zero; verify via naive DFT of padded input
            let mut padded = vec![Complex::default(); 8];
            for j in 0..5 {
                padded[j] = Complex::new(vf[j], 0.0);
            }
            let want = naive_dft(&padded, false);
            assert!((d[k] - want[k]).abs() < 1e-9 * 8.0);
        }
        let (d64, _) = cval(&fft(&[row.clone(), Value::scalar(64.0)]).unwrap());
        assert_eq!(d64, vec![1, 64]);
        let (d3, _) = cval(&fft(&[row.clone(), Value::scalar(3.0)]).unwrap());
        assert_eq!(d3, vec![1, 3]);
        // invalid n / dim
        assert!(fft(&[row.clone(), Value::scalar(-1.0)]).is_err());
        assert!(fft(&[row.clone(), Value::scalar(2.5)]).is_err());
        assert!(fft(&[row, Value::scalar(4.0), Value::scalar(0.0)]).is_err());
    }

    fn dmat(rows: usize, cols: usize, data: Vec<f64>) -> Value {
        Value::Double(adytum_core::NumericArray::from_column_major(
            Dims::matrix(rows, cols),
            data,
        ))
    }

    fn d3(dims: Vec<usize>, data: Vec<f64>) -> Value {
        Value::Double(adytum_core::NumericArray::from_column_major(
            Dims::new(dims),
            data,
        ))
    }

    #[test]
    fn fft2_ones_sparse_energy() {
        let v = dmat(4, 4, vec![1.0; 16]);
        let (dims, d) = cval(&fft2(&[v]).unwrap());
        assert_eq!(dims, vec![4, 4]);
        assert!((d[0].re - 16.0).abs() < 1e-9 && d[0].im.abs() < 1e-9);
        for z in d.iter().skip(1) {
            assert!(z.abs() < 1e-9, "unexpected energy {:?}", z);
        }
        let v = dmat(2, 3, vec![1.0; 6]);
        let (_, d) = cval(&fft2(&[v]).unwrap());
        assert!((d[0].re - 6.0).abs() < 1e-9);
        for z in d.iter().skip(1) {
            assert!(z.abs() < 1e-9);
        }
    }

    #[test]
    fn fft2_roundtrip_and_shape() {
        for n in [4usize, 8] {
            let data: Vec<f64> = (0..n * n).map(|k| ((k % 7) as f64) - 2.0).collect();
            let v = dmat(n, n, data.clone());
            let f = fft2(std::slice::from_ref(&v)).unwrap();
            let (dims, _) = cval(&f);
            assert_eq!(dims, vec![n, n]);
            let b = ifft2(&[f]).unwrap();
            let (bdims, bd) = cval(&b);
            assert_eq!(bdims, vec![n, n]);
            for (i, x) in data.iter().enumerate() {
                assert!((bd[i] - Complex::new(*x, 0.0)).abs() < 1e-12, "n={n} i={i}");
            }
        }
        // fft2(x, 8, 8) pads to 8x8
        let v = dmat(2, 2, vec![1.0, 2.0, 3.0, 4.0]);
        let (dims, _) = cval(&fft2(&[v, Value::scalar(8.0), Value::scalar(8.0)]).unwrap());
        assert_eq!(dims, vec![8, 8]);
    }

    #[test]
    fn fftn_roundtrip_3d_and_sz() {
        let n = 2 * 3 * 4;
        let data: Vec<f64> = (0..n).map(|k| (k as f64) * 0.25 - 1.5).collect();
        let v = d3(vec![2, 3, 4], data.clone());
        let f = fftn(std::slice::from_ref(&v)).unwrap();
        let (dims, _) = cval(&f);
        assert_eq!(dims, vec![2, 3, 4]);
        let b = ifftn(&[f]).unwrap();
        let (bdims, bd) = cval(&b);
        assert_eq!(bdims, vec![2, 3, 4]);
        for (i, x) in data.iter().enumerate() {
            assert!((bd[i] - Complex::new(*x, 0.0)).abs() < 1e-12, "i={i}");
        }
        // fftn with sz vector resizes
        let v2 = dmat(2, 2, vec![1.0, 2.0, 3.0, 4.0]);
        let sz = Value::Double(adytum_core::NumericArray::from_column_major(
            Dims::matrix(1, 3),
            vec![2.0, 3.0, 4.0],
        ));
        let (dims2, _) = cval(&fftn(&[v2, sz]).unwrap());
        assert_eq!(dims2, vec![2, 3, 4]);
    }

    #[test]
    fn fft2_vector_matches_fft() {
        let v = dmat(1, 4, vec![1.0, 2.0, 3.0, 4.0]);
        let (d1, a) = cval(&fft(std::slice::from_ref(&v)).unwrap());
        let (d2, b) = cval(&fft2(&[v]).unwrap());
        assert_eq!(d1, d2);
        for i in 0..4 {
            assert!((a[i] - b[i]).abs() < 1e-10);
        }
    }

    #[test]
    fn fft_performance_smoke() {
        if cfg!(debug_assertions) {
            return; // timing assertions only meaningful in release
        }
        for (n, ms) in [(16384usize, 20.0f64), (1_000_000usize, 500.0)] {
            let mut v = sample(n, 0.2);
            let t0 = std::time::Instant::now();
            fft1d(&mut v, false);
            let dt = t0.elapsed().as_secs_f64() * 1000.0;
            assert!(dt <= ms, "fft({n}) took {dt:.1} ms (limit {ms} ms)");
        }
    }
}
