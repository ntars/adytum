//! Core value model for the Adytum runtime.
//!
//! M0 carries only the minimal shape of the model: dimensions (`Dims`),
//! a column-major real `f64` array (`NumericArray`), the top-level `Value`
//! enum and the shared `AdytumError` type. Logical, char, cell, struct,
//! function-handle and complex variants are added in M2.

use std::fmt;

/// Error type shared by every Adytum crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdytumError {
    /// Feature is scheduled for a later milestone and is not implemented yet.
    Unimplemented {
        /// Fully qualified entry point that was called.
        feature: &'static str,
        /// Milestone that delivers it.
        milestone: &'static str,
    },
    /// Lexical or syntax error at a byte offset in a source file.
    Syntax {
        /// Byte offset in the UTF-8 source.
        offset: usize,
        /// Human-readable diagnostic.
        message: String,
    },
    /// Runtime error with a MATLAB-style identifier and message.
    Runtime {
        /// Error identifier (for example `Adytum:UndefinedFunction`).
        id: String,
        /// Human-readable diagnostic.
        message: String,
    },
    /// I/O error raised while reading or writing a file.
    Io {
        /// Human-readable diagnostic.
        message: String,
    },
}

impl AdytumError {
    /// Stable machine-readable kind name.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Unimplemented { .. } => "unimplemented",
            Self::Syntax { .. } => "syntax",
            Self::Runtime { .. } => "runtime",
            Self::Io { .. } => "io",
        }
    }
}

impl fmt::Display for AdytumError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unimplemented { feature, milestone } => {
                write!(
                    f,
                    "{feature} is not implemented yet (scheduled for {milestone})"
                )
            }
            Self::Syntax { offset, message } => {
                write!(f, "syntax error at byte {offset}: {message}")
            }
            Self::Runtime { id, message } => write!(f, "{id}: {message}"),
            Self::Io { message } => write!(f, "I/O error: {message}"),
        }
    }
}

impl std::error::Error for AdytumError {}

/// Array dimensions in MATLAB order.
///
/// MATLAB arrays always have at least two dimensions (`ndims >= 2`); trailing
/// singleton dimensions are not stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dims {
    dims: Vec<usize>,
}

impl Dims {
    /// Creates dimensions from a list. Empty input becomes `1x1`; a single
    /// value gets a trailing singleton; trailing `1`s are trimmed.
    pub fn new(mut dims: Vec<usize>) -> Self {
        if dims.is_empty() {
            dims.push(1);
        }
        while dims.len() < 2 {
            dims.push(1);
        }
        while dims.len() > 2 && dims.last() == Some(&1) {
            dims.pop();
        }
        Self { dims }
    }

    /// `rows x cols` dimensions.
    pub fn matrix(rows: usize, cols: usize) -> Self {
        Self::new(vec![rows, cols])
    }

    /// Scalar `1x1` dimensions.
    pub fn scalar() -> Self {
        Self::new(vec![1, 1])
    }

    /// Empty `0x0` dimensions.
    pub fn empty() -> Self {
        Self::new(vec![0, 0])
    }

    /// Dimension list, at least two entries.
    pub fn as_slice(&self) -> &[usize] {
        &self.dims
    }

    /// Number of dimensions (always at least 2).
    pub fn ndims(&self) -> usize {
        self.dims.len()
    }

    /// Number of rows (first dimension).
    pub fn rows(&self) -> usize {
        self.dims[0]
    }

    /// Number of columns (second dimension).
    pub fn cols(&self) -> usize {
        self.dims[1]
    }

    /// Total number of elements.
    pub fn numel(&self) -> usize {
        self.dims.iter().product()
    }

    /// True when every dimension is `1`.
    pub fn is_scalar(&self) -> bool {
        self.dims.iter().all(|&d| d == 1)
    }

    /// True when dimensions match exactly.
    pub fn matches(&self, other: &Dims) -> bool {
        self.dims == other.dims
    }
}

/// Rectangle real matrix of `f64` values in column-major order.
#[derive(Debug, Clone, PartialEq)]
pub struct NumericArray {
    dims: Dims,
    data: Vec<f64>,
}

impl NumericArray {
    /// Allocates an array filled with zeros.
    pub fn zeros(dims: Dims) -> Self {
        let len = dims.numel();
        Self {
            dims,
            data: vec![0.0; len],
        }
    }

    /// Builds an array from column-major data.
    ///
    /// # Panics
    ///
    /// Panics if `data.len()` differs from the number of elements in `dims`.
    pub fn from_column_major(dims: Dims, data: Vec<f64>) -> Self {
        assert_eq!(
            dims.numel(),
            data.len(),
            "column-major data length must equal numel"
        );
        Self { dims, data }
    }

    /// Dimensions of the array.
    pub fn dims(&self) -> &Dims {
        &self.dims
    }

    /// Element count.
    pub fn numel(&self) -> usize {
        self.data.len()
    }

    /// True when every element is finite.
    pub fn all_finite(&self) -> bool {
        self.data.iter().all(|v| v.is_finite())
    }

    /// Read-only access to the column-major buffer.
    pub fn data(&self) -> &[f64] {
        &self.data
    }

    /// Linear (column-major) read of one element, `None` when out of bounds.
    pub fn get_linear(&self, index: usize) -> Option<f64> {
        self.data.get(index).copied()
    }

    /// Element at 0-based `(row, col)`.
    pub fn get(&self, row: usize, col: usize) -> Option<f64> {
        if row < self.dims.rows() && col < self.dims.cols() {
            Some(self.data[col * self.dims.rows() + row])
        } else {
            None
        }
    }
}

/// Runtime value. M0 only carries real double arrays; further variants land in M2.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Real double-precision numeric array.
    Double(NumericArray),
}

impl Value {
    /// MATLAB `class()` name of the value.
    pub fn class_name(&self) -> &'static str {
        match self {
            Self::Double(_) => "double",
        }
    }

    /// Dimensions of the value.
    pub fn dims(&self) -> &Dims {
        match self {
            Self::Double(array) => array.dims(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_is_1x1() {
        let dims = Dims::scalar();
        assert_eq!(dims.as_slice(), &[1, 1]);
        assert_eq!(dims.ndims(), 2);
        assert_eq!(dims.numel(), 1);
        assert!(dims.is_scalar());
    }

    #[test]
    fn dims_pad_single_and_trim_trailing_ones() {
        assert_eq!(Dims::new(vec![3]).as_slice(), &[3, 1]);
        assert_eq!(Dims::new(vec![2, 3, 1, 1]).as_slice(), &[2, 3]);
        assert_eq!(Dims::new(vec![1, 1, 4]).as_slice(), &[1, 1, 4]);
        assert_eq!(Dims::new(vec![]).as_slice(), &[1, 1]);
    }

    #[test]
    fn numeric_array_is_column_major() {
        let dims = Dims::matrix(2, 3);
        let array =
            NumericArray::from_column_major(dims.clone(), vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(array.numel(), 6);
        assert_eq!(array.get(0, 0), Some(1.0));
        assert_eq!(array.get(1, 0), Some(2.0));
        assert_eq!(array.get(0, 1), Some(3.0));
        assert_eq!(array.get(1, 2), Some(6.0));
        assert_eq!(array.get(2, 0), None);
        assert_eq!(array.get_linear(5), Some(6.0));
        assert!(array.all_finite());
    }

    #[test]
    fn zeros_are_zero_and_value_reports_class() {
        let value = Value::Double(NumericArray::zeros(Dims::empty()));
        assert_eq!(value.class_name(), "double");
        assert_eq!(value.dims().numel(), 0);
        assert_eq!(value.dims().as_slice(), &[0, 0]);
    }

    #[test]
    fn unimplemented_error_displays_milestone() {
        let error = AdytumError::Unimplemented {
            feature: "adytum-syntax::parse",
            milestone: "M1",
        };
        assert_eq!(error.kind(), "unimplemented");
        assert_eq!(
            error.to_string(),
            "adytum-syntax::parse is not implemented yet (scheduled for M1)"
        );
    }
}
