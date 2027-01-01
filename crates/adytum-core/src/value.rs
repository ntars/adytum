//! Runtime value model: the top-level [`Value`] enum and promotion rules.

use crate::arrays::{
    CellArray, CharArray, ComplexArray, IntArray, IntKind, LogicalArray, NumericArray, SingleArray,
    StringArray, StructArray,
};
use crate::complex::Complex;
use crate::dims::Dims;
use crate::sparse::SparseArray;
use crate::tables::TableValue;

/// Shared property buffer for one object-array element.
type PropertyBuffer = std::sync::Arc<std::sync::Mutex<Vec<(String, Value)>>>;

/// A `classdef` instance: class name and ordered property values. Instances
/// can be scalar (the common case) or N-D object arrays (one property buffer
/// per element).
pub struct ClassObject {
    /// Class name.
    pub class: String,
    /// Property buffers, one per array element (column-major). Handle classes
    /// share each element buffer between copies; value classes copy an
    /// element buffer on first write (copy-on-write).
    fields: Vec<PropertyBuffer>,
    /// Array dimensions (1x1 for scalar instances).
    dims: Dims,
    /// True for handle classes.
    pub handle: bool,
}

impl std::fmt::Debug for ClassObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClassObject")
            .field("class", &self.class)
            .field("fields", &*self.fields[0].lock().unwrap())
            .field("dims", &self.dims)
            .field("handle", &self.handle)
            .finish()
    }
}

impl PartialEq for ClassObject {
    fn eq(&self, other: &Self) -> bool {
        if self.class != other.class || self.handle != other.handle || self.dims != other.dims {
            return false;
        }
        self.fields.len() == other.fields.len()
            && self
                .fields
                .iter()
                .zip(other.fields.iter())
                .all(|(a, b)| *a.lock().unwrap() == *b.lock().unwrap())
    }
}

impl Clone for ClassObject {
    fn clone(&self) -> Self {
        Self {
            class: self.class.clone(),
            fields: self.fields.clone(),
            dims: self.dims.clone(),
            handle: self.handle,
        }
    }
}

impl ClassObject {
    /// Creates an instance with all properties set to empty doubles.
    pub fn new(class: impl Into<String>, properties: &[String], handle: bool) -> Self {
        Self {
            class: class.into(),
            fields: vec![std::sync::Arc::new(std::sync::Mutex::new(
                properties
                    .iter()
                    .map(|name| (name.clone(), Value::empty_double()))
                    .collect(),
            ))],
            dims: Dims::scalar(),
            handle,
        }
    }

    /// Builds an N-D object array from per-element property buffers.
    pub fn from_elements(
        class: impl Into<String>,
        handle: bool,
        dims: Dims,
        elements: Vec<Vec<(String, Value)>>,
    ) -> Self {
        Self {
            class: class.into(),
            fields: elements
                .into_iter()
                .map(|e| std::sync::Arc::new(std::sync::Mutex::new(e)))
                .collect(),
            dims,
            handle,
        }
    }

    /// Array dimensions of the instance.
    pub fn dims(&self) -> &Dims {
        &self.dims
    }

    /// Number of elements in the object array.
    pub fn numel(&self) -> usize {
        self.fields.len()
    }

    /// Returns element `index` as a scalar object (shared buffer).
    pub fn element(&self, index: usize) -> Self {
        let idx = index.min(self.fields.len().saturating_sub(1));
        Self {
            class: self.class.clone(),
            fields: vec![self.fields[idx].clone()],
            dims: Dims::scalar(),
            handle: self.handle,
        }
    }

    /// Replaces element `index` with a scalar object's buffer.
    pub fn set_element(&mut self, index: usize, value: &Self) {
        if index < self.fields.len() && !value.fields.is_empty() {
            self.fields[index] = value.fields[0].clone();
        }
    }

    /// Property names of the first element (used to default-fill arrays).
    pub fn property_names(&self) -> Vec<String> {
        self.fields[0]
            .lock()
            .unwrap()
            .iter()
            .map(|(k, _)| k.clone())
            .collect()
    }

    /// Returns a scalar default instance with the same class/properties
    /// (empty double property values).
    pub fn default_element(&self) -> Self {
        let props = self.property_names();
        Self::new(self.class.clone(), &props, self.handle)
    }

    /// True when both references point at the same shared handle object
    /// (MATLAB handle-class `==` identity semantics).
    pub fn same_handle(&self, other: &Self) -> bool {
        self.handle
            && other.handle
            && self.class == other.class
            && self.dims == other.dims
            && self.fields.len() == other.fields.len()
            && self
                .fields
                .iter()
                .zip(other.fields.iter())
                .all(|(a, b)| std::sync::Arc::ptr_eq(a, b))
    }

    /// Class name (MATLAB `class()` returns the concrete class name).
    pub fn class_name(&self) -> &'static str {
        "object"
    }

    /// Reads a property by name from the first element (cloned snapshot).
    pub fn get(&self, name: &str) -> Option<Value> {
        self.fields[0]
            .lock()
            .unwrap()
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
    }

    /// All property values of the first element (cloned snapshot).
    pub fn entries(&self) -> Vec<(String, Value)> {
        self.fields[0].lock().unwrap().clone()
    }

    /// Sets or appends a property on the first element. Handle objects mutate
    /// the shared buffer; value objects copy it first when shared.
    pub fn set(&mut self, name: &str, value: Value) {
        if self.fields.is_empty() {
            self.fields
                .push(std::sync::Arc::new(std::sync::Mutex::new(Vec::new())));
        }
        if !self.handle && std::sync::Arc::strong_count(&self.fields[0]) > 1 {
            let copied = self.fields[0].lock().unwrap().clone();
            self.fields[0] = std::sync::Arc::new(std::sync::Mutex::new(copied));
        }
        let mut fields = self.fields[0].lock().unwrap();
        if let Some((_, slot)) = fields.iter_mut().find(|(k, _)| k == name) {
            *slot = value;
        } else {
            fields.push((name.to_string(), value));
        }
    }
}

/// A function-handle value. Anonymous functions carry their captured
/// workspace by name so the VM can snapshot values at closure time.
#[derive(Debug, Clone)]
pub enum FunctionHandle {
    /// `@name` or `@pkg.name`.
    Named(String),
    /// A nested-function handle that keeps its captured workspace alive
    /// after the parent function returns (closure escape).
    Nested {
        /// Nested function name in the unit function table.
        name: String,
        /// Captured parent workspace (shared between handle and calls).
        shared: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String, Value>>>,
    },
    /// A bound method: `object.method` where `object` is a class instance.
    BoundMethod {
        /// Class name.
        class: String,
        /// Method name.
        method: String,
        /// The receiver (snapshot of the instance).
        receiver: Box<Value>,
    },
    /// `@(args) expr` with the captured variables and a body index into the
    /// owning IR unit's function table.
    Anon {
        /// Function name (for error messages), usually `anonymous`.
        name: String,
        /// Parameter names.
        params: Vec<String>,
        /// Captured variables (name and value) snapped at closure creation.
        captured: Vec<(String, Value)>,
        /// Shared workspace of the enclosing function, so anonymous closures
        /// created in the same parent frame see each other's nested updates.
        shared: Option<std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String, Value>>>>,
        /// Enclosing function scope for nested-function lookup.
        scope: String,
        /// Index into the owning unit's function table.
        body: usize,
        /// Source text as written (used by `func2str`).
        text: String,
    },
}

impl PartialEq for FunctionHandle {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Named(a), Self::Named(b)) => a == b,
            (
                Self::Nested {
                    name: a,
                    shared: sa,
                },
                Self::Nested {
                    name: b,
                    shared: sb,
                },
            ) => a == b && *sa.lock().unwrap() == *sb.lock().unwrap(),
            (
                Self::BoundMethod {
                    class: ca,
                    method: ma,
                    receiver: ra,
                },
                Self::BoundMethod {
                    class: cb,
                    method: mb,
                    receiver: rb,
                },
            ) => ca == cb && ma == mb && ra == rb,
            (
                Self::Anon {
                    name: na,
                    params: pa,
                    captured: ca,
                    shared: _,
                    scope: _,
                    body: ba,
                    text: ta,
                },
                Self::Anon {
                    name: nb,
                    params: pb,
                    captured: cb,
                    shared: _,
                    scope: _,
                    body: bb,
                    text: tb,
                },
            ) => na == nb && pa == pb && ca == cb && ba == bb && ta == tb,
            _ => false,
        }
    }
}

/// Runtime value. The M2 set covers double, single, integer, logical, char,
/// cell, struct and function handles.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Real double array.
    Double(NumericArray),
    /// Complex double array.
    Complex(ComplexArray),
    /// Single-precision array.
    Single(SingleArray),
    /// Integer array of a fixed kind.
    Int(IntArray),
    /// Logical array.
    Logical(LogicalArray),
    /// Char array (UTF-16 units).
    Char(CharArray),
    /// Cell array.
    Cell(CellArray),
    /// Struct array.
    Struct(StructArray),
    /// String array (MATLAB `string` class, double-quoted literals).
    String(StringArray),
    /// Class instance (MATLAB `classdef` value/handle class).
    ClassObject(ClassObject),
    /// MATLAB `table` (named columns).
    Table(TableValue),
    /// Sparse matrix (CSC).
    Sparse(SparseArray),
    /// Function handle.
    Handle(FunctionHandle),
    /// The `:` all-elements marker used only inside index expressions.
    Colon,
}

impl Value {
    /// Empty `0x0` double array (`[]`).
    pub fn empty_double() -> Self {
        Self::Double(NumericArray::zeros(Dims::empty()))
    }

    /// Scalar double convenience constructor.
    pub fn scalar(value: f64) -> Self {
        Self::Double(NumericArray::from_column_major(Dims::scalar(), vec![value]))
    }

    /// Scalar logical convenience constructor.
    pub fn logical_scalar(value: bool) -> Self {
        Self::Logical(LogicalArray::from_column_major(Dims::scalar(), vec![value]))
    }

    /// Scalar char convenience constructor (1x1).
    pub fn char_scalar(unit: u16) -> Self {
        Self::Char(CharArray::from_column_major(Dims::scalar(), vec![unit]))
    }

    /// Scalar complex convenience constructor.
    pub fn complex_scalar(value: Complex) -> Self {
        Self::Complex(ComplexArray::from_column_major(Dims::scalar(), vec![value]))
    }

    /// MATLAB `class()` name.
    pub fn class_name(&self) -> &'static str {
        match self {
            Self::Double(_) => "double",
            Self::Complex(_) => "double",
            Self::Single(_) => "single",
            Self::Int(array) => array.kind().class_name(),
            Self::Logical(_) => "logical",
            Self::Char(_) => "char",
            Self::String(_) => "string",
            Self::ClassObject(a) => a.class_name(),
            Self::Table(_) => "table",
            Self::Sparse(_) => "double",
            Self::Cell(_) => "cell",
            Self::Struct(_) => "struct",
            Self::Handle(_) => "function_handle",
            Self::Colon => "double",
        }
    }

    /// Dimensions of the value.
    pub fn dims(&self) -> Dims {
        match self {
            Self::Double(a) => a.dims().clone(),
            Self::Complex(a) => a.dims().clone(),
            Self::Single(a) => a.dims().clone(),
            Self::Int(a) => a.dims().clone(),
            Self::Logical(a) => a.dims().clone(),
            Self::Char(a) => a.dims().clone(),
            Self::String(a) => a.dims().clone(),
            Self::ClassObject(a) => a.dims().clone(),
            Self::Table(a) => Dims::matrix(a.nrows, a.names.len()),
            Self::Sparse(a) => a.dims().clone(),
            Self::Cell(a) => a.dims().clone(),
            Self::Struct(a) => a.dims().clone(),
            Self::Handle(_) => Dims::scalar(),
            Self::Colon => Dims::scalar(),
        }
    }

    /// Element count.
    pub fn numel(&self) -> usize {
        self.dims().numel()
    }

    /// True when the value is a `1x1` numeric/logical/char scalar.
    pub fn is_scalar(&self) -> bool {
        self.dims().is_scalar()
    }

    /// True for numeric values that are not complex (`double` real, `single`,
    /// integer, logical).
    pub fn is_real_numeric(&self) -> bool {
        matches!(
            self,
            Self::Double(_) | Self::Single(_) | Self::Int(_) | Self::Logical(_)
        )
    }

    /// True for `Double`, `Complex`, `Single` and `Int`.
    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            Self::Double(_) | Self::Complex(_) | Self::Single(_) | Self::Int(_)
        )
    }

    /// Scalar double read when the value is a real numeric scalar.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Double(a) => a.data().first().copied(),
            Self::Single(a) => a.data().first().map(|&v| v as f64),
            Self::Int(a) => a.data().first().map(|&v| v as f64),
            Self::Logical(a) => a.data().first().map(|&v| if v { 1.0 } else { 0.0 }),
            _ => None,
        }
    }

    /// Scalar complex read for double/complex scalars.
    pub fn as_complex(&self) -> Option<Complex> {
        match self {
            Self::Double(a) => a.data().first().map(|&re| Complex::new(re, 0.0)),
            Self::Complex(a) => a.data().first().copied(),
            Self::Single(a) => a.data().first().map(|&v| Complex::new(v as f64, 0.0)),
            Self::Int(a) => a.data().first().map(|&v| Complex::new(v as f64, 0.0)),
            Self::Logical(a) => a
                .data()
                .first()
                .map(|&v| Complex::new(if v { 1.0 } else { 0.0 }, 0.0)),
            _ => None,
        }
    }

    /// Scalar logical read following MATLAB truthiness (nonzero is true).
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Logical(a) => a.data().first().copied(),
            Self::Double(a) => a.data().first().map(|&v| v != 0.0),
            Self::Complex(a) => a.data().first().map(|v| *v != Complex::default()),
            Self::Single(a) => a.data().first().map(|&v| v != 0.0),
            Self::Int(a) => a.data().first().map(|&v| v != 0),
            _ => None,
        }
    }

    /// Scalar char read.
    pub fn as_char(&self) -> Option<char> {
        match self {
            Self::Char(a) => char::from_u32(*a.data().first()? as u32),
            _ => None,
        }
    }
}

/// Result type of promoting two numeric operands for a binary operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Promoted {
    /// Both sides real doubles.
    Real,
    /// At least one side is complex.
    Complex,
    /// At least one side is single.
    Single,
    /// Both sides share an integer kind (returned as the kind).
    Int(IntKind),
    /// Operand kinds cannot be combined (for example char + numeric).
    Invalid,
}

/// MATLAB binary numeric promotion: integer wins over double, single wins
/// over double, logical participates as double, complex wins over real.
pub fn promote_binary(lhs: &Value, rhs: &Value) -> Promoted {
    let int_kind = |v: &Value| match v {
        Value::Int(a) => Some(a.kind()),
        _ => None,
    };
    match (int_kind(lhs), int_kind(rhs)) {
        (Some(a), Some(b)) => {
            return if a == b {
                Promoted::Int(a)
            } else {
                Promoted::Invalid
            };
        }
        (Some(_), None) | (None, Some(_)) => {
            let other = if int_kind(lhs).is_some() { rhs } else { lhs };
            return if matches!(other, Value::Double(_) | Value::Logical(_)) {
                Promoted::Int(if int_kind(lhs).is_some() {
                    int_kind(lhs).unwrap()
                } else {
                    int_kind(rhs).unwrap()
                })
            } else {
                Promoted::Invalid
            };
        }
        (None, None) => {}
    }
    let complex = matches!(lhs, Value::Complex(_)) || matches!(rhs, Value::Complex(_));
    let single = matches!(lhs, Value::Single(_)) || matches!(rhs, Value::Single(_));
    match (complex, single) {
        (true, _) => Promoted::Complex,
        (false, true) => Promoted::Single,
        (false, false) => {
            let both_ok = lhs.is_real_numeric() && rhs.is_real_numeric();
            if both_ok {
                Promoted::Real
            } else {
                Promoted::Invalid
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeros_are_zero_and_value_reports_class() {
        let value = Value::Double(NumericArray::zeros(Dims::empty()));
        assert_eq!(value.class_name(), "double");
        assert_eq!(value.dims().numel(), 0);
        assert_eq!(value.dims().as_slice(), &[0, 0]);
    }

    #[test]
    fn class_names_match_matlab() {
        assert_eq!(
            Value::Complex(ComplexArray::from_column_major(
                Dims::scalar(),
                vec![Complex::I]
            ))
            .class_name(),
            "double"
        );
        assert_eq!(Value::logical_scalar(true).class_name(), "logical");
        assert_eq!(Value::Char(CharArray::row("ab")).class_name(), "char");
        let int = Value::Int(IntArray::from_column_major_saturating(
            IntKind::I32,
            Dims::scalar(),
            vec![1],
        ));
        assert_eq!(int.class_name(), "int32");
    }

    #[test]
    fn scalar_reads() {
        assert_eq!(Value::scalar(3.5).as_f64(), Some(3.5));
        assert_eq!(Value::logical_scalar(true).as_f64(), Some(1.0));
        assert_eq!(Value::logical_scalar(false).as_bool(), Some(false));
        assert_eq!(Value::scalar(0.0).as_bool(), Some(false));
        assert_eq!(
            Value::scalar(2.0).as_complex(),
            Some(Complex::new(2.0, 0.0))
        );
        assert_eq!(Value::char_scalar(b'a' as u16).as_char(), Some('a'));
    }

    #[test]
    fn promotion_rules() {
        let d = Value::scalar(1.0);
        let l = Value::logical_scalar(true);
        let s = Value::Single(SingleArray::from_column_major(Dims::scalar(), vec![1.0]));
        let c = Value::complex_scalar(Complex::I);
        let i = Value::Int(IntArray::from_column_major_saturating(
            IntKind::I8,
            Dims::scalar(),
            vec![1],
        ));
        assert_eq!(promote_binary(&d, &d), Promoted::Real);
        assert_eq!(promote_binary(&d, &l), Promoted::Real);
        assert_eq!(promote_binary(&d, &s), Promoted::Single);
        assert_eq!(promote_binary(&d, &c), Promoted::Complex);
        assert_eq!(promote_binary(&d, &i), Promoted::Int(IntKind::I8));
        assert_eq!(promote_binary(&c, &i), Promoted::Invalid);
        let ch = Value::Char(CharArray::row("a"));
        assert_eq!(promote_binary(&d, &ch), Promoted::Invalid);
    }
}
