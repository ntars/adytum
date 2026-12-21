//! Core value model for the Adytum runtime.
//!
//! M2 carries the full value set planned for the value-model freeze:
//! dimensions (`Dims`), column-major arrays for double (real/complex),
//! single, integer, logical and char storage, cell and struct arrays, and
//! function handles, plus the shared `AdytumError` / `MException` types and
//! MATLAB numeric promotion rules.

pub mod arrays;
pub mod complex;
pub mod dims;
pub mod error;
pub mod sparse;
pub mod tables;
pub mod value;

pub use arrays::{
    CellArray, CharArray, ComplexArray, IntArray, IntKind, LogicalArray, NumericArray, SingleArray,
    StringArray, StructArray,
};
pub use complex::Complex;
pub use dims::Dims;
pub use error::{AdytumError, MException, rt_error};
pub use sparse::SparseArray;
pub use tables::TableValue;
pub use value::{ClassObject, FunctionHandle, Promoted, Value, promote_binary};
