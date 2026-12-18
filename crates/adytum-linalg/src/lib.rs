//! Dense linear algebra kernels for Adytum.
//!
//! M0 only fixes the public stand-in; LU/QR/Cholesky/SVD/eig land in M4.

use adytum_core::{AdytumError, NumericArray};

/// Placeholder for solving `A x = b` (`mldivide`).
pub fn solve(_a: &NumericArray, _b: &NumericArray) -> Result<NumericArray, AdytumError> {
    Err(AdytumError::Unimplemented {
        feature: "adytum-linalg::solve",
        milestone: "M4",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use adytum_core::Dims;

    #[test]
    fn solve_reports_m4_stub() {
        let a = NumericArray::zeros(Dims::matrix(1, 1));
        let b = NumericArray::zeros(Dims::matrix(1, 1));
        let error = solve(&a, &b).unwrap_err();
        assert_eq!(
            error,
            AdytumError::Unimplemented {
                feature: "adytum-linalg::solve",
                milestone: "M4"
            }
        );
    }
}
