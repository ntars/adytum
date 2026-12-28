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

/// True when Chinese localization is requested: `ADYTUM_LANG=zh*` (explicit
/// non-zh value wins), otherwise `LC_ALL`/`LC_MESSAGES`/`LANG` starting `zh`.
pub fn lang_zh() -> bool {
    if let Ok(v) = std::env::var("ADYTUM_LANG") {
        let v = v.trim().to_ascii_lowercase();
        if !v.is_empty() {
            return v.starts_with("zh");
        }
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            let v = v.trim().to_ascii_lowercase();
            if !v.is_empty() {
                return v.starts_with("zh");
            }
        }
    }
    false
}

/// True when `st` has the datetime fields (Year/Month/Day/Hour/Minute/Second).
pub fn is_datetime_struct(st: &StructArray) -> bool {
    ["Year", "Month", "Day", "Hour", "Minute", "Second"]
        .iter()
        .all(|f| st.slot_of(f).is_some())
}

/// True when `st` has the categorical fields (Categories + Values).
pub fn is_categorical_struct(st: &StructArray) -> bool {
    st.slot_of("Categories").is_some() && st.slot_of("Values").is_some()
}
