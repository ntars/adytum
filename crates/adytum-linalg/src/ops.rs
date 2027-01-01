//! Linear-algebra operators: `\` (mldivide), `/` (mrdivide), matrix power,
//! `trace`, `norm`, `cond`, plus the `NumericArray` `solve` wrapper kept for
//! the bench harness.

use adytum_core::{AdytumError, Complex, NumericArray, Value, rt_error};

use crate::decomp::{lu_factor, lu_solve_mat_relaxed, mat_mul, svd_economy};
use crate::{Mat, from_mat, to_mat};

/// Solves `A x = b` for `A x = b` with `A` square (`\` semantics).
pub fn mldivide(a: &Value, b: &Value) -> Result<Value, AdytumError> {
    let a_m = to_mat(a)?;
    let b_m = to_mat(b)?;
    if b_m.rows != a_m.rows {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            format!(
                "operator \\: dimensions do not match ({}x{} and {}x{})",
                a_m.rows, a_m.cols, b_m.rows, b_m.cols
            ),
        ));
    }
    if a_m.rows == a_m.cols {
        let lu = lu_factor(&a_m);
        Ok(from_mat(lu_solve_mat_relaxed(&lu, &b_m)?))
    } else if a_m.rows > a_m.cols {
        let qr = crate::decomp::qr_solve_lstsq(&a_m, &b_m)?;
        Ok(from_mat(qr))
    } else {
        // Underdetermined: minimum-norm solution via pinv.
        let pinv = crate::pinv(&from_mat(a_m))?;
        let p = to_mat(&pinv)?;
        Ok(from_mat(mat_mul(&p, &b_m)))
    }
}

/// Solves `x A = b` (`/` semantics) via `(A^H)^-1 b^H` transposition.
pub fn mrdivide(b: &Value, a: &Value) -> Result<Value, AdytumError> {
    let b_m = to_mat(b)?;
    let a_m = to_mat(a)?;
    if b_m.cols != a_m.cols {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            format!(
                "operator /: dimensions do not match ({}x{} and {}x{})",
                b_m.rows, b_m.cols, a_m.rows, a_m.cols
            ),
        ));
    }
    let x = mldivide(&from_mat(a_m.ctranspose()), &from_mat(b_m.ctranspose()))?;
    Ok(from_mat(to_mat(&x)?.ctranspose()))
}

/// Linear-algebra entry point `trace`.
pub fn trace(a: &Value) -> Result<Value, AdytumError> {
    let m = to_mat(a)?;
    if !m.is_square() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "trace: matrix must be square",
        ));
    }
    let mut acc = Complex::default();
    for i in 0..m.rows {
        acc = acc + m.get(i, i);
    }
    Ok(if acc.im == 0.0 {
        Value::scalar(acc.re)
    } else {
        Value::complex_scalar(acc)
    })
}

/// `norm(A)` / `norm(A, p)`:
/// - vectors: `1`, `2`, `inf`, `-inf` / `'fro'`;
/// - matrices: `1` (max column sum), `2` (largest singular value), `inf`
///   (max row sum), `'fro'` (Frobenius).
pub fn norm(args: &[Value]) -> Result<Value, AdytumError> {
    let m = to_mat(
        args.first()
            .ok_or_else(|| rt_error("Adytum:InvalidCall", "norm needs an argument"))?,
    )?;
    let p = match args.get(1) {
        None => None,
        Some(Value::Char(c)) => {
            let text = c.as_string();
            match text.as_str() {
                "fro" => Some(NormKind::Fro),
                "inf" => Some(NormKind::Inf),
                other => {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        format!("norm: unknown norm '{other}'"),
                    ));
                }
            }
        }
        Some(Value::Double(a)) if a.numel() == 1 => {
            let v = a.data()[0];
            if v == 1.0 {
                Some(NormKind::One)
            } else if v == 2.0 {
                Some(NormKind::Two)
            } else if v == f64::INFINITY {
                Some(NormKind::Inf)
            } else if v == f64::NEG_INFINITY {
                Some(NormKind::NegInf)
            } else {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    format!("norm: unsupported p-norm {v}"),
                ));
            }
        }
        Some(_) => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "norm: invalid norm argument",
            ));
        }
    };
    let is_vector = m.rows == 1 || m.cols == 1;
    let kind = p.unwrap_or(NormKind::Two);
    let value = match kind {
        NormKind::Fro => m.data.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt(),
        NormKind::NegInf => {
            let vals: Vec<f64> = m.data.iter().map(|z| z.re.abs()).collect();
            vals.iter().cloned().fold(f64::INFINITY, f64::min)
        }
        NormKind::Inf => {
            if is_vector {
                m.data.iter().map(|z| z.abs()).fold(0.0, f64::max)
            } else {
                let mut best = 0.0f64;
                for r in 0..m.rows {
                    let mut s = 0.0;
                    for c in 0..m.cols {
                        s += m.get(r, c).abs();
                    }
                    best = best.max(s);
                }
                best
            }
        }
        NormKind::One => {
            if is_vector {
                m.data.iter().map(|z| z.abs()).sum()
            } else {
                let mut best = 0.0f64;
                for c in 0..m.cols {
                    let mut s = 0.0;
                    for r in 0..m.rows {
                        s += m.get(r, c).abs();
                    }
                    best = best.max(s);
                }
                best
            }
        }
        NormKind::Two => {
            if is_vector {
                m.data.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt()
            } else {
                let (_, s, _) = svd_economy(&m);
                s.first().copied().unwrap_or(0.0)
            }
        }
    };
    Ok(Value::scalar(value))
}

enum NormKind {
    One,
    Two,
    Inf,
    NegInf,
    Fro,
}

/// Condition number: default 2-norm ratio `smax / smin`.
pub fn cond(args: &[Value]) -> Result<Value, AdytumError> {
    let a = args
        .first()
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "cond needs an argument"))?;
    let m = to_mat(a)?;
    let kind = match args.get(1) {
        None => "2",
        Some(Value::Char(c)) => {
            let text = c.as_string();
            match text.as_str() {
                "fro" => "fro",
                "inf" => "inf",
                _ => "2",
            }
        }
        Some(_) => "2",
    };
    let (_, s, _) = svd_economy(&m);
    let max_s = s.first().copied().unwrap_or(0.0);
    let min_s = s.last().copied().unwrap_or(0.0);
    let value = match kind {
        "fro" => {
            let fro = m.data.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt();
            let fro_inv = m.data.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt();
            if fro_inv == 0.0 {
                f64::INFINITY
            } else {
                fro / min_s.max(f64::MIN_POSITIVE) * 0.0 + fro / min_s.max(f64::MIN_POSITIVE)
            }
        }
        "inf" => {
            let norm_inf = |x: &Mat| -> f64 {
                let mut best = 0.0f64;
                for r in 0..x.rows {
                    let mut sum = 0.0;
                    for c in 0..x.cols {
                        sum += x.get(r, c).abs();
                    }
                    best = best.max(sum);
                }
                best
            };
            let a_inf = norm_inf(&m);
            let inv = crate::inv(&from_mat(m.clone()))?;
            let inv_inf = norm_inf(&to_mat(&inv)?);
            a_inf * inv_inf
        }
        _ => {
            if min_s <= f64::MIN_POSITIVE {
                f64::INFINITY
            } else {
                max_s / min_s
            }
        }
    };
    Ok(Value::scalar(value))
}

/// Matrix power: square matrix `A` to a non-negative integer power, or
/// repeated multiplication by `inv(A)` for negative powers.
pub fn matrix_power(a: &Value, n: &Value) -> Result<Value, AdytumError> {
    let m = to_mat(a)?;
    if !m.is_square() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "matrix power requires a square matrix",
        ));
    }
    let Some(p) = n.as_f64() else {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "matrix power requires a scalar exponent",
        ));
    };
    if p.fract() != 0.0 {
        return Err(rt_error(
            "Adytum:Unsupported",
            "non-integer matrix powers land in a later milestone",
        ));
    }
    let p = p as i64;
    let mut base = m.clone();
    if p < 0 {
        base = to_mat(&crate::inv(&from_mat(base))?)?;
    }
    let mut exp = p.unsigned_abs();
    let mut result = Mat::identity(m.rows);
    while exp > 0 {
        if exp & 1 == 1 {
            result = mat_mul(&result, &base);
        }
        exp >>= 1;
        if exp > 0 {
            base = mat_mul(&base, &base);
        }
    }
    Ok(from_mat(result))
}

/// Real-only `NumericArray` wrapper around `mldivide` (bench harness API).
pub fn solve(a: &NumericArray, b: &NumericArray) -> Result<NumericArray, AdytumError> {
    let va = Value::Double(a.clone());
    let vb = Value::Double(b.clone());
    let out = mldivide(&va, &vb)?;
    match out {
        Value::Double(arr) => Ok(arr),
        other => Err(rt_error(
            "Adytum:InvalidOperand",
            format!("solve produced a {} result", other.class_name()),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use adytum_core::{Dims, NumericArray};

    fn dmat(data: &[f64], r: usize, c: usize) -> Value {
        Value::Double(NumericArray::from_column_major(
            Dims::matrix(r, c),
            data.to_vec(),
        ))
    }

    fn nums(v: &Value) -> Vec<f64> {
        match v {
            Value::Double(a) => a.data().to_vec(),
            other => panic!("unexpected {:?}", other),
        }
    }

    #[test]
    fn solve_square_and_rect() {
        let a = dmat(&[2.0, 1.0, 1.0, 3.0], 2, 2);
        let b = dmat(&[5.0, 10.0], 2, 1);
        let x = mldivide(&a, &b).unwrap();
        let xd = nums(&x);
        assert!((xd[0] - 1.0).abs() < 1e-12);
        assert!((xd[1] - 3.0).abs() < 1e-12);
        let xr = mrdivide(
            &dmat(&[5.0, 10.0], 1, 2),
            &dmat(&[2.0, 1.0, 1.0, 3.0], 2, 2),
        )
        .unwrap();
        let xrd = nums(&xr);
        assert!((xrd[0] - 1.0).abs() < 1e-12);
        assert!((xrd[1] - 3.0).abs() < 1e-12);
        // Overdetermined least squares.
        let a = dmat(&[1.0, 1.0, 1.0, 2.0, 3.0, 4.0], 3, 2);
        let b = dmat(&[1.0, 2.0, 3.0], 3, 1);
        let x = nums(&mldivide(&a, &b).unwrap());
        assert!((x[0] + 1.0).abs() < 1e-10, "x0={}", x[0]);
        assert!((x[1] - 1.0).abs() < 1e-10, "x1={}", x[1]);
    }

    #[test]
    fn norms_cond_trace() {
        let a = dmat(&[3.0, 0.0, 0.0, 4.0], 2, 2);
        assert_eq!(trace(&a).unwrap().as_f64(), Some(7.0));
        assert!((norm(std::slice::from_ref(&a)).unwrap().as_f64().unwrap() - 4.0).abs() < 1e-12);
        assert!(
            (norm(&[a.clone(), Value::Char(adytum_core::CharArray::row("fro"))])
                .unwrap()
                .as_f64()
                .unwrap()
                - 5.0)
                .abs()
                < 1e-12
        );
        assert!(
            (norm(&[a.clone(), Value::scalar(1.0)])
                .unwrap()
                .as_f64()
                .unwrap()
                - 4.0)
                .abs()
                < 1e-12
        );
        assert!(
            (cond(std::slice::from_ref(&a)).unwrap().as_f64().unwrap() - 4.0 / 3.0).abs() < 1e-12
        );
        let v = dmat(&[3.0, 4.0], 2, 1);
        assert!((norm(std::slice::from_ref(&v)).unwrap().as_f64().unwrap() - 5.0).abs() < 1e-12);
    }

    #[test]
    fn matrix_power_and_singular() {
        let a = dmat(&[1.0, 1.0, 0.0, 1.0], 2, 2);
        let p = matrix_power(&a, &Value::scalar(3.0)).unwrap();
        assert_eq!(nums(&p), vec![1.0, 3.0, 0.0, 1.0]);
        let sing = dmat(&[1.0, 2.0, 2.0, 4.0], 2, 2);
        // R7 E02: MATLAB returns Inf/NaN for a singular system instead of throwing.
        let out = mldivide(&sing, &dmat(&[1.0, 2.0], 2, 1)).unwrap();
        let vals = nums(&out);
        assert!(vals.iter().any(|v| v.is_nan() || v.is_infinite()));
    }

    #[test]
    fn numericarray_solve_wrapper() {
        let a = NumericArray::from_column_major(Dims::matrix(1, 1), vec![2.0]);
        let b = NumericArray::from_column_major(Dims::matrix(1, 1), vec![4.0]);
        assert_eq!(solve(&a, &b).unwrap().data(), &[2.0]);
    }
}
