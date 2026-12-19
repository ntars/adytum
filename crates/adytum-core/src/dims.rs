//! Array dimensions in MATLAB order.

/// Array dimensions.
///
/// MATLAB arrays always have at least two dimensions (`ndims >= 2`); trailing
/// singleton dimensions beyond the second are not stored.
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

    /// True when every element of the dimension list is `1` (an empty array
    /// with nonzero dims is not a scalar).
    pub fn is_vector(&self) -> bool {
        self.numel() > 0 && self.dims.iter().filter(|&&d| d != 1).count() <= 1
    }

    /// True when dimensions match exactly.
    pub fn matches(&self, other: &Dims) -> bool {
        self.dims == other.dims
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
    fn vector_detection() {
        assert!(Dims::matrix(1, 5).is_vector());
        assert!(Dims::matrix(5, 1).is_vector());
        assert!(!Dims::matrix(2, 3).is_vector());
        assert!(!Dims::empty().is_vector());
    }
}
