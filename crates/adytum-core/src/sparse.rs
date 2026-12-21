//! Sparse matrix storage (MATLAB `sparse` class).
//!
//! Compressed sparse column (CSC) layout, matching MATLAB's column-major
//! orientation: `col_ptr` has `ncols + 1` entries, `row_idx`/`values` hold the
//! stored entries per column in ascending row order. Explicit zeros are not
//! stored.

use crate::dims::Dims;
use crate::error::AdytumError;
use crate::rt_error;

/// A sparse matrix with real or complex entries.
#[derive(Debug, Clone, PartialEq)]
pub struct SparseArray {
    dims: Dims,
    col_ptr: Vec<usize>,
    row_idx: Vec<usize>,
    values: Vec<f64>,
    imag: Vec<f64>,
}

impl SparseArray {
    /// Creates an all-zero sparse matrix with the given dimensions.
    pub fn zeros(dims: Dims) -> Self {
        let ncols = dims.as_slice().get(1).copied().unwrap_or(0);
        Self {
            dims,
            col_ptr: vec![0; ncols + 1],
            row_idx: Vec::new(),
            values: Vec::new(),
            imag: Vec::new(),
        }
    }

    /// Identity-like sparse matrix.
    pub fn eye(rows: usize, cols: usize) -> Self {
        let n = rows.min(cols);
        let mut triplets = Vec::with_capacity(n);
        for i in 0..n {
            triplets.push((i, i, 1.0, 0.0));
        }
        Self::from_triplets(rows, cols, &triplets)
            .unwrap_or_else(|_| Self::zeros(Dims::matrix(rows, cols)))
    }

    /// Builds a sparse matrix from `(row, col, value, imaginary)` triplets
    /// (0-based). Duplicate positions are summed; zeros are dropped.
    pub fn from_triplets(
        rows: usize,
        cols: usize,
        triplets: &[(usize, usize, f64, f64)],
    ) -> Result<Self, AdytumError> {
        // Group by column, then row, summing duplicates.
        let mut per_col: Vec<Vec<(usize, f64, f64)>> = vec![Vec::new(); cols];
        for &(r, c, v, im) in triplets {
            if r >= rows || c >= cols {
                return Err(rt_error(
                    "Adytum:IndexOutOfBounds",
                    format!(
                        "sparse index ({}, {}) out of bounds for {}x{}",
                        r + 1,
                        c + 1,
                        rows,
                        cols
                    ),
                ));
            }
            per_col[c].push((r, v, im));
        }
        let mut col_ptr = Vec::with_capacity(cols + 1);
        col_ptr.push(0);
        let mut row_idx = Vec::new();
        let mut values = Vec::new();
        let mut imag = Vec::new();
        for column in &mut per_col {
            column.sort_by_key(|(r, _, _)| *r);
            let mut k = 0;
            while k < column.len() {
                let r = column[k].0;
                let mut v = column[k].1;
                let mut im = column[k].2;
                let mut j = k + 1;
                while j < column.len() && column[j].0 == r {
                    v += column[j].1;
                    im += column[j].2;
                    j += 1;
                }
                if v != 0.0 || im != 0.0 {
                    row_idx.push(r);
                    values.push(v);
                    imag.push(im);
                }
                k = j;
            }
            col_ptr.push(row_idx.len());
        }
        Ok(Self {
            dims: Dims::matrix(rows, cols),
            col_ptr,
            row_idx,
            values,
            imag,
        })
    }

    /// Dimensions.
    pub fn dims(&self) -> &Dims {
        &self.dims
    }

    /// Number of rows.
    pub fn rows(&self) -> usize {
        self.dims.rows()
    }

    /// Number of columns.
    pub fn cols(&self) -> usize {
        self.dims.cols()
    }

    /// Number of stored (nonzero) entries.
    pub fn nnz(&self) -> usize {
        self.values.len()
    }

    /// Dense element count (`rows * cols`).
    pub fn numel(&self) -> usize {
        self.dims.numel()
    }

    /// Density ratio `nnz / numel` (0 for empty).
    pub fn density(&self) -> f64 {
        if self.numel() == 0 {
            0.0
        } else {
            self.nnz() as f64 / self.numel() as f64
        }
    }

    /// Column pointers (CSC).
    pub fn col_ptr(&self) -> &[usize] {
        &self.col_ptr
    }

    /// Row indices (CSC).
    pub fn row_idx(&self) -> &[usize] {
        &self.row_idx
    }

    /// Real values.
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// Imaginary values (parallel to `values`).
    pub fn imag(&self) -> &[f64] {
        &self.imag
    }

    /// True when any imaginary part is nonzero.
    pub fn is_complex(&self) -> bool {
        self.imag.iter().any(|&x| x != 0.0)
    }

    /// Finds the stored slot for `(row, col)`, if present.
    fn slot(&self, row: usize, col: usize) -> Option<usize> {
        if col >= self.cols() || row >= self.rows() {
            return None;
        }
        let start = self.col_ptr[col];
        let end = self.col_ptr[col + 1];
        self.row_idx[start..end]
            .binary_search(&row)
            .ok()
            .map(|i| start + i)
    }

    /// Reads `(row, col)` (0-based), returning `(real, imag)`.
    pub fn get(&self, row: usize, col: usize) -> (f64, f64) {
        match self.slot(row, col) {
            Some(i) => (self.values[i], self.imag[i]),
            None => (0.0, 0.0),
        }
    }

    /// Nonzero stored values as a column vector (MATLAB `nonzeros`).
    pub fn nonzeros(&self) -> Vec<(f64, f64)> {
        self.values
            .iter()
            .copied()
            .zip(self.imag.iter().copied())
            .collect()
    }

    /// Converts to dense `(rows, cols, real, imag)` column-major.
    pub fn to_dense(&self) -> (usize, usize, Vec<f64>, Vec<f64>) {
        let rows = self.rows();
        let cols = self.cols();
        let mut re = vec![0.0; rows * cols];
        let mut im = vec![0.0; rows * cols];
        for c in 0..cols {
            for i in self.col_ptr[c]..self.col_ptr[c + 1] {
                let r = self.row_idx[i];
                re[r + c * rows] = self.values[i];
                im[r + c * rows] = self.imag[i];
            }
        }
        (rows, cols, re, im)
    }

    /// Builds from dense column-major data, dropping zeros.
    pub fn from_dense(rows: usize, cols: usize, re: &[f64], im: &[f64]) -> Self {
        let mut triplets = Vec::new();
        for c in 0..cols {
            for r in 0..rows {
                let idx = r + c * rows;
                let v = re.get(idx).copied().unwrap_or(0.0);
                let z = im.get(idx).copied().unwrap_or(0.0);
                if v != 0.0 || z != 0.0 {
                    triplets.push((r, c, v, z));
                }
            }
        }
        Self::from_triplets(rows, cols, &triplets)
            .unwrap_or_else(|_| Self::zeros(Dims::matrix(rows, cols)))
    }

    /// Transpose (swapping stored entries).
    pub fn transpose(&self, conjugate: bool) -> Self {
        let rows = self.rows();
        let cols = self.cols();
        let mut triplets = Vec::with_capacity(self.nnz());
        for c in 0..cols {
            for i in self.col_ptr[c]..self.col_ptr[c + 1] {
                let im = if conjugate {
                    -self.imag[i]
                } else {
                    self.imag[i]
                };
                triplets.push((c, self.row_idx[i], self.values[i], im));
            }
        }
        Self::from_triplets(cols, rows, &triplets)
            .unwrap_or_else(|_| Self::zeros(Dims::matrix(cols, rows)))
    }

    /// Scales every stored entry.
    pub fn scale(&self, factor: f64, factor_im: f64) -> Self {
        let mut out = self.clone();
        for i in 0..out.values.len() {
            let (a, b) = (out.values[i], out.imag[i]);
            out.values[i] = a * factor - b * factor_im;
            out.imag[i] = a * factor_im + b * factor;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(s: &SparseArray) -> Vec<(usize, usize, f64)> {
        let mut out = Vec::new();
        for c in 0..s.cols() {
            for i in s.col_ptr()[c]..s.col_ptr()[c + 1] {
                out.push((s.row_idx()[i], c, s.values()[i]));
            }
        }
        out
    }

    #[test]
    fn triplets_dedupe_and_drop_zeros() {
        let s = SparseArray::from_triplets(
            3,
            3,
            &[
                (0, 0, 1.0, 0.0),
                (0, 0, 2.0, 0.0),
                (1, 2, 0.0, 0.0),
                (2, 1, -4.0, 0.0),
            ],
        )
        .unwrap();
        assert_eq!(s.dims().as_slice(), &[3, 3]);
        assert_eq!(s.nnz(), 2);
        assert_eq!(entries(&s), vec![(0, 0, 3.0), (2, 1, -4.0)]);
        assert_eq!(s.get(0, 0), (3.0, 0.0));
        assert_eq!(s.get(1, 2), (0.0, 0.0));
    }

    #[test]
    fn dense_roundtrip_and_transpose() {
        let re = vec![0.0, 2.0, 0.0, 3.0, 0.0, 5.0];
        let im = vec![0.0; 6];
        let s = SparseArray::from_dense(2, 3, &re, &im);
        assert_eq!(s.nnz(), 3);
        let (r, c, dr, di) = s.to_dense();
        assert_eq!((r, c), (2, 3));
        assert_eq!(dr, re);
        assert_eq!(di, im);
        let t = s.transpose(false);
        assert_eq!(t.dims().as_slice(), &[3, 2]);
        assert_eq!(t.get(0, 1), (2.0, 0.0));
        assert_eq!(t.get(1, 1), (3.0, 0.0));
        assert_eq!(t.get(2, 1), (5.0, 0.0));
    }

    #[test]
    fn out_of_bounds_is_error() {
        assert!(SparseArray::from_triplets(2, 2, &[(2, 0, 1.0, 0.0)]).is_err());
    }
}
