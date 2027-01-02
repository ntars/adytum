//! Dense linear algebra kernels for Adytum (M4).
//!
//! Pure-Rust dense kernels over complex arithmetic with real results
//! converted back to `double` when imaginary parts vanish: LU with partial
//! pivoting, Householder QR, Cholesky, one-sided Jacobi SVD, Jacobi Hermitian
//! eigen-decomposition, Hessenberg + shifted QR for general eigenvalues,
//! and the MATLAB linear-algebra function surface (`\`, `/`, `inv`, `det`,
//! `rank`, `trace`, `norm`, `cond`, `pinv`, `null`, `orth`, `lu`, `qr`,
//! `chol`, `eig`, `svd`, `qz`, `gsvd`, `kron`).

#![allow(clippy::needless_range_loop)]

use adytum_core::{AdytumError, Complex, ComplexArray, Dims, NumericArray, Value, rt_error};

mod decomp;
mod ops;

pub use decomp::{
    charpoly, chol, chol_with, chol_with_p, det, eig, eig_generalized, gsvd, gsvd_with, hess,
    inv, kron, lu, lu_with, null_space, orth, pinv, qr, qr_with, qz, qz_with, rank, schur,
    schur_with, sqrtm, svd, svd_with,
};
pub use ops::{cond, matrix_power, mldivide, mrdivide, norm, solve, trace};

/// Internal dense complex matrix in column-major order.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Mat {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<Complex>,
}

impl Mat {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![Complex::default(); rows * cols],
        }
    }

    pub fn identity(n: usize) -> Self {
        let mut m = Self::zeros(n, n);
        for i in 0..n {
            m.set(i, i, Complex::new(1.0, 0.0));
        }
        m
    }

    #[inline]
    pub fn get(&self, r: usize, c: usize) -> Complex {
        self.data[r + c * self.rows]
    }

    #[inline]
    pub fn set(&mut self, r: usize, c: usize, v: Complex) {
        self.data[r + c * self.rows] = v;
    }

    #[allow(dead_code)]
    pub fn transpose(&self) -> Self {
        let mut out = Self::zeros(self.cols, self.rows);
        for c in 0..self.cols {
            for r in 0..self.rows {
                out.set(c, r, self.get(r, c));
            }
        }
        out
    }

    pub fn ctranspose(&self) -> Self {
        let mut out = Self::zeros(self.cols, self.rows);
        for c in 0..self.cols {
            for r in 0..self.rows {
                out.set(c, r, self.get(r, c).conj());
            }
        }
        out
    }

    pub fn is_square(&self) -> bool {
        self.rows == self.cols
    }
}

/// Converts a `Value` into a numeric matrix (complex-capable).
pub(crate) fn to_mat(value: &Value) -> Result<Mat, AdytumError> {
    let (dims, data): (Dims, Vec<Complex>) = match value {
        Value::Double(a) => (
            a.dims().clone(),
            a.data().iter().map(|&x| Complex::new(x, 0.0)).collect(),
        ),
        Value::Complex(a) => (a.dims().clone(), a.data().to_vec()),
        Value::Single(a) => (
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&x| Complex::new(x as f64, 0.0))
                .collect(),
        ),
        Value::Int(a) => (
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&x| Complex::new(x as f64, 0.0))
                .collect(),
        ),
        Value::Logical(a) => (
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&b| Complex::new(if b { 1.0 } else { 0.0 }, 0.0))
                .collect(),
        ),
        other => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                format!("expected a numeric matrix, got {}", other.class_name()),
            ));
        }
    };
    if dims.ndims() != 2 {
        return Err(rt_error(
            "Adytum:Unsupported",
            "linear algebra supports 2-D matrices only",
        ));
    }
    Ok(Mat {
        rows: dims.rows(),
        cols: dims.cols(),
        data,
    })
}

/// Converts a matrix back to `Double` (all real) or `Complex`.
pub(crate) fn from_mat(m: Mat) -> Value {
    let real = m.data.iter().all(|z| z.im == 0.0);
    let dims = Dims::matrix(m.rows, m.cols);
    if real {
        Value::Double(NumericArray::from_column_major(
            dims,
            m.data.into_iter().map(|z| z.re).collect(),
        ))
    } else {
        Value::Complex(ComplexArray::from_column_major(dims, m.data))
    }
}

pub(crate) fn vec_to_col(data: Vec<Complex>) -> Value {
    let n = data.len();
    from_mat(Mat {
        rows: n,
        cols: 1,
        data,
    })
}

/// Machine-epsilon based tolerance used for rank/pivot tests.
pub(crate) fn tol_for(scale: f64, n: usize) -> f64 {
    f64::EPSILON * (n.max(1) as f64) * scale.max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mat_roundtrip() {
        let v = Value::Double(NumericArray::from_column_major(
            Dims::matrix(2, 2),
            vec![1.0, 2.0, 3.0, 4.0],
        ));
        let m = to_mat(&v).unwrap();
        assert_eq!(m.rows, 2);
        assert_eq!(m.get(1, 0), Complex::new(2.0, 0.0));
        assert_eq!(from_mat(m.clone()), v);
        assert_eq!(m.transpose().get(0, 1), Complex::new(2.0, 0.0));
    }
}
