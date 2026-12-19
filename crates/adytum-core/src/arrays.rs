//! Typed, column-major arrays backing the [`Value`](crate::Value) model.

use crate::complex::Complex;
use crate::dims::Dims;
use crate::value::Value;

/// Dense real `f64` array in column-major order.
#[derive(Debug, Clone, PartialEq)]
pub struct NumericArray {
    dims: Dims,
    data: Vec<f64>,
}

impl NumericArray {
    /// Allocates an array filled with zeros.
    pub fn zeros(dims: Dims) -> Self {
        let len = dims.numel();
        Self { dims, data: vec![0.0; len] }
    }

    /// Allocates an array filled with one value.
    pub fn filled(dims: Dims, value: f64) -> Self {
        let len = dims.numel();
        Self { dims, data: vec![value; len] }
    }

    /// Builds an array from column-major data.
    ///
    /// # Panics
    ///
    /// Panics if `data.len()` differs from the number of elements in `dims`.
    pub fn from_column_major(dims: Dims, data: Vec<f64>) -> Self {
        assert_eq!(dims.numel(), data.len(), "column-major data length must equal numel");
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

    /// Mutable access to the column-major buffer.
    pub fn data_mut(&mut self) -> &mut [f64] {
        &mut self.data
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

    /// Sets the element at 0-based `(row, col)`.
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        if row < self.dims.rows() && col < self.dims.cols() {
            self.data[col * self.dims.rows() + row] = value;
        }
    }

    /// Converts the buffer to a complex array with zero imaginary parts.
    pub fn to_complex(&self) -> Vec<Complex> {
        self.data.iter().map(|&re| Complex::new(re, 0.0)).collect()
    }
}

/// Dense complex array in column-major order.
#[derive(Debug, Clone, PartialEq)]
pub struct ComplexArray {
    dims: Dims,
    data: Vec<Complex>,
}

impl ComplexArray {
    /// Builds a complex array from column-major data.
    ///
    /// # Panics
    ///
    /// Panics when `data.len()` differs from `dims.numel()`.
    pub fn from_column_major(dims: Dims, data: Vec<Complex>) -> Self {
        assert_eq!(dims.numel(), data.len());
        Self { dims, data }
    }

    /// Dimensions.
    pub fn dims(&self) -> &Dims {
        &self.dims
    }

    /// Element count.
    pub fn numel(&self) -> usize {
        self.data.len()
    }

    /// Buffer access.
    pub fn data(&self) -> &[Complex] {
        &self.data
    }

    /// Mutable buffer access.
    pub fn data_mut(&mut self) -> &mut [Complex] {
        &mut self.data
    }
}

/// Dense single-precision array in column-major order.
#[derive(Debug, Clone, PartialEq)]
pub struct SingleArray {
    dims: Dims,
    data: Vec<f32>,
}

impl SingleArray {
    /// Builds a single array from column-major data.
    ///
    /// # Panics
    ///
    /// Panics when `data.len()` differs from `dims.numel()`.
    pub fn from_column_major(dims: Dims, data: Vec<f32>) -> Self {
        assert_eq!(dims.numel(), data.len());
        Self { dims, data }
    }

    /// Dimensions.
    pub fn dims(&self) -> &Dims {
        &self.dims
    }

    /// Element count.
    pub fn numel(&self) -> usize {
        self.data.len()
    }

    /// Buffer access.
    pub fn data(&self) -> &[f32] {
        &self.data
    }
}

/// Integer array kinds with MATLAB class names and saturating bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntKind {
    /// `int8`
    I8,
    /// `int16`
    I16,
    /// `int32`
    I32,
    /// `int64`
    I64,
    /// `uint8`
    U8,
    /// `uint16`
    U16,
    /// `uint32`
    U32,
    /// `uint64`
    U64,
}

impl IntKind {
    /// MATLAB `class()` name.
    pub fn class_name(&self) -> &'static str {
        match self {
            Self::I8 => "int8",
            Self::I16 => "int16",
            Self::I32 => "int32",
            Self::I64 => "int64",
            Self::U8 => "uint8",
            Self::U16 => "uint16",
            Self::U32 => "uint32",
            Self::U64 => "uint64",
        }
    }

    /// Inclusive lower bound of the kind.
    pub fn min(&self) -> i64 {
        match self {
            Self::I8 => i8::MIN as i64,
            Self::I16 => i16::MIN as i64,
            Self::I32 => i32::MIN as i64,
            Self::I64 => i64::MIN,
            Self::U8 | Self::U16 | Self::U32 | Self::U64 => 0,
        }
    }

    /// Inclusive upper bound of the kind.
    pub fn max(&self) -> i64 {
        match self {
            Self::I8 => i8::MAX as i64,
            Self::I16 => i16::MAX as i64,
            Self::I32 => i32::MAX as i64,
            Self::I64 | Self::U64 => i64::MAX,
            Self::U8 => u8::MAX as i64,
            Self::U16 => u16::MAX as i64,
            Self::U32 => u32::MAX as i64,
        }
    }

    /// Saturates a value into the kind's range.
    pub fn saturate(&self, value: i64) -> i64 {
        value.clamp(self.min(), self.max())
    }

    /// Parses a MATLAB class name into a kind.
    pub fn from_class(name: &str) -> Option<Self> {
        Some(match name {
            "int8" => Self::I8,
            "int16" => Self::I16,
            "int32" => Self::I32,
            "int64" => Self::I64,
            "uint8" => Self::U8,
            "uint16" => Self::U16,
            "uint32" => Self::U32,
            "uint64" => Self::U64,
            _ => return None,
        })
    }
}

/// Dense integer array in column-major order; values saturate to the kind.
#[derive(Debug, Clone, PartialEq)]
pub struct IntArray {
    kind: IntKind,
    dims: Dims,
    data: Vec<i64>,
}

impl IntArray {
    /// Builds an integer array from column-major data, saturating each value.
    ///
    /// # Panics
    ///
    /// Panics when `data.len()` differs from `dims.numel()`.
    pub fn from_column_major_saturating(kind: IntKind, dims: Dims, data: Vec<i64>) -> Self {
        assert_eq!(dims.numel(), data.len());
        Self { kind, dims, data: data.iter().map(|&v| kind.saturate(v)).collect() }
    }

    /// Integer kind.
    pub fn kind(&self) -> IntKind {
        self.kind
    }

    /// Dimensions.
    pub fn dims(&self) -> &Dims {
        &self.dims
    }

    /// Element count.
    pub fn numel(&self) -> usize {
        self.data.len()
    }

    /// Buffer access.
    pub fn data(&self) -> &[i64] {
        &self.data
    }
}

/// Dense logical array in column-major order.
#[derive(Debug, Clone, PartialEq)]
pub struct LogicalArray {
    dims: Dims,
    data: Vec<bool>,
}

impl LogicalArray {
    /// Builds a logical array from column-major data.
    ///
    /// # Panics
    ///
    /// Panics when `data.len()` differs from `dims.numel()`.
    pub fn from_column_major(dims: Dims, data: Vec<bool>) -> Self {
        assert_eq!(dims.numel(), data.len());
        Self { dims, data }
    }

    /// Dimensions.
    pub fn dims(&self) -> &Dims {
        &self.dims
    }

    /// Element count.
    pub fn numel(&self) -> usize {
        self.data.len()
    }

    /// Buffer access.
    pub fn data(&self) -> &[bool] {
        &self.data
    }
}

/// Dense `char` array: UTF-16 code units in column-major order.
#[derive(Debug, Clone, PartialEq)]
pub struct CharArray {
    dims: Dims,
    data: Vec<u16>,
}

impl CharArray {
    /// Builds a char array from column-major UTF-16 units.
    ///
    /// # Panics
    ///
    /// Panics when `data.len()` differs from `dims.numel()`.
    pub fn from_column_major(dims: Dims, data: Vec<u16>) -> Self {
        assert_eq!(dims.numel(), data.len());
        Self { dims, data }
    }

    /// Builds a `1 x n` row vector from a Rust string.
    pub fn row(text: &str) -> Self {
        let units: Vec<u16> = text.encode_utf16().collect();
        let n = units.len();
        Self::from_column_major(Dims::matrix(1, n), units)
    }

    /// Dimensions.
    pub fn dims(&self) -> &Dims {
        &self.dims
    }

    /// Element count.
    pub fn numel(&self) -> usize {
        self.data.len()
    }

    /// UTF-16 units access.
    pub fn data(&self) -> &[u16] {
        &self.data
    }

    /// Lossy conversion back to a Rust string (row-wise for 1 x n arrays).
    pub fn as_string(&self) -> String {
        String::from_utf16_lossy(&self.data)
    }
}

/// Cell array holding arbitrary [`Value`]s.
#[derive(Debug, Clone, PartialEq)]
pub struct CellArray {
    dims: Dims,
    data: Vec<Value>,
}

impl CellArray {
    /// Builds a cell array from column-major data.
    ///
    /// # Panics
    ///
    /// Panics when `data.len()` differs from `dims.numel()`.
    pub fn from_column_major(dims: Dims, data: Vec<Value>) -> Self {
        assert_eq!(dims.numel(), data.len());
        Self { dims, data }
    }

    /// Dimensions.
    pub fn dims(&self) -> &Dims {
        &self.dims
    }

    /// Element count.
    pub fn numel(&self) -> usize {
        self.data.len()
    }

    /// Elements access.
    pub fn data(&self) -> &[Value] {
        &self.data
    }

    /// Mutable elements access.
    pub fn data_mut(&mut self) -> &mut [Value] {
        &mut self.data
    }
}

/// Struct array: ordered fields, one [`Value`] per (element, field) pair.
#[derive(Debug, Clone, PartialEq)]
pub struct StructArray {
    dims: Dims,
    fields: Vec<String>,
    data: Vec<Value>,
}

impl StructArray {
    /// Builds a struct array; `data` layout is
    /// `data[element * nfields + field]`.
    ///
    /// # Panics
    ///
    /// Panics when `data.len()` differs from `dims.numel() * fields.len()`.
    pub fn from_column_major(dims: Dims, fields: Vec<String>, data: Vec<Value>) -> Self {
        assert_eq!(data.len(), dims.numel() * fields.len());
        Self { dims, fields, data }
    }

    /// Dimensions.
    pub fn dims(&self) -> &Dims {
        &self.dims
    }

    /// Ordered field names.
    pub fn fields(&self) -> &[String] {
        &self.fields
    }

    /// Field slot index for `element`, appending unknown fields on demand.
    pub fn field_slot(&mut self, name: &str, numel: usize) -> usize {
        if let Some(index) = self.fields.iter().position(|f| f == name) {
            return index;
        }
        self.fields.push(name.to_string());
        let new_slot = self.fields.len() - 1;
        self.data.resize(numel * self.fields.len(), Value::empty_double());
        new_slot
    }

    /// Field slot index if present.
    pub fn slot_of(&self, name: &str) -> Option<usize> {
        self.fields.iter().position(|f| f == name)
    }

    /// Number of fields.
    pub fn nfields(&self) -> usize {
        self.fields.len()
    }

    /// Element count.
    pub fn numel(&self) -> usize {
        self.dims.numel()
    }

    /// Raw slot data access.
    pub fn data(&self) -> &[Value] {
        &self.data
    }

    /// Raw slot data access.
    pub fn data_mut(&mut self) -> &mut [Value] {
        &mut self.data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_array_is_column_major() {
        let dims = Dims::matrix(2, 3);
        let mut array =
            NumericArray::from_column_major(dims, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(array.numel(), 6);
        assert_eq!(array.get(0, 0), Some(1.0));
        assert_eq!(array.get(1, 0), Some(2.0));
        assert_eq!(array.get(0, 1), Some(3.0));
        assert_eq!(array.get(1, 2), Some(6.0));
        assert_eq!(array.get(2, 0), None);
        assert_eq!(array.get_linear(5), Some(6.0));
        array.set(1, 2, 9.0);
        assert_eq!(array.get(1, 2), Some(9.0));
        assert!(array.all_finite());
    }

    #[test]
    fn int_saturates() {
        let array = IntArray::from_column_major_saturating(
            IntKind::U8,
            Dims::matrix(1, 2),
            vec![300, -5],
        );
        let data = array.data();
        assert_eq!(data[0], 255);
        assert_eq!(data[1], 0);
    }

    #[test]
    fn char_row_roundtrip() {
        let array = CharArray::row("ab'c");
        assert_eq!(array.numel(), 4);
        assert_eq!(array.as_string(), "ab'c");
        assert_eq!(array.dims().as_slice(), &[1, 4]);
    }

    #[test]
    fn struct_field_slots() {
        let mut s = StructArray::from_column_major(
            Dims::scalar(),
            vec!["a".into()],
            vec![Value::Double(NumericArray::filled(Dims::scalar(), 1.0))],
        );
        let slot = s.field_slot("b", 1);
        assert_eq!(slot, 1);
        assert_eq!(s.data().len(), 2);
        assert_eq!(s.slot_of("a"), Some(0));
    }
}
