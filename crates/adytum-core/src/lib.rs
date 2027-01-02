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

/// Builtins whose statement-level call must not create or display `ans`.
/// MATLAB treats these as side-effect statements even when the underlying
/// builtin returns a value (e.g. `fprintf` returns the byte count, but
/// `fprintf('\n')` prints only a newline).
pub const NO_ANS_BUILTINS: &[&str] = &[
    "disp",
    "display",
    "fprintf",
    "fwrite",
    "save",
    "clear",
    "clearvars",
    "clc",
    "format",
    "beep",
];

/// True when `st` has the datetime fields (Year/Month/Day/Hour/Minute/Second).
pub fn is_datetime_struct(st: &StructArray) -> bool {
    !is_duration_struct(st)
        && !is_calendar_duration_struct(st)
        && ["Year", "Month", "Day", "Hour", "Minute", "Second"]
            .iter()
            .all(|f| st.slot_of(f).is_some())
}

/// True for a duration struct (scalar or array): exactly one numeric `Seconds` field.
/// Empty 0x0 duration arrays carry the same single `Seconds` field with no data.
pub fn is_duration_struct(st: &StructArray) -> bool {
    if st.nfields() != 1 || st.slot_of("Seconds").is_none() {
        return false;
    }
    if st.numel() == 0 {
        return true;
    }
    st.data()
        .first()
        .map(|v| v.as_f64().is_some())
        .unwrap_or(false)
}

/// True for a calendarDuration struct (scalar or array) with `Months` and `Days`.
pub fn is_calendar_duration_struct(st: &StructArray) -> bool {
    st.numel() >= 1 && st.slot_of("Months").is_some() && st.slot_of("Days").is_some()
}

/// True when `st` has the categorical fields (Categories + Values).
pub fn is_categorical_struct(st: &StructArray) -> bool {
    st.slot_of("Categories").is_some() && st.slot_of("Values").is_some()
}

/// True when `st` is a timetable descriptor (Time + Data fields).
pub fn is_timetable_struct(st: &StructArray) -> bool {
    st.numel() >= 1 && st.slot_of("Time").is_some() && st.slot_of("Data").is_some()
}
