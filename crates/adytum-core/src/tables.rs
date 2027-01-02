//! MATLAB `table` type: column-oriented named columns with a row count.

use crate::error::AdytumError;
use crate::value::Value;

/// Words that cannot be used as table variable names.
const RESERVED_WORDS: &[&str] = &[
    "break",
    "case",
    "catch",
    "classdef",
    "continue",
    "else",
    "elseif",
    "end",
    "for",
    "function",
    "global",
    "if",
    "otherwise",
    "parfor",
    "persistent",
    "return",
    "spmd",
    "switch",
    "try",
    "while",
];

/// True when `name` is a MATLAB reserved word.
pub fn is_reserved_word(name: &str) -> bool {
    RESERVED_WORDS.contains(&name)
}

/// Cleans `raw` into a valid variable name (`VariableNamingRule='modified'`):
/// invalid characters become `_`, names must start with a letter (prefix `x`),
/// are truncated to 63 characters and reserved words are prefixed with `x`.
pub fn make_valid_varname(raw: &str, used: &[String]) -> String {
    let mut name: String = raw
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if name.is_empty() {
        name = "x".to_string();
    }
    let starts_ok = name
        .chars()
        .next()
        .map(|c| c.is_alphabetic())
        .unwrap_or(false);
    if !starts_ok {
        name = format!("x{name}");
    }
    if name.chars().count() > 63 {
        name = name.chars().take(63).collect();
    }
    if is_reserved_word(&name) {
        name = format!("x{name}");
    }
    let base = name.clone();
    let mut cand = name;
    let mut i = 1usize;
    while used.contains(&cand) {
        i += 1;
        cand = format!("{base}_{i}");
    }
    cand
}

/// True when `name` is a valid MATLAB variable name: non-empty, starts with a
/// Unicode letter or `_`, continues with letters/digits/`_`, at most 63
/// characters and not a reserved word.
pub fn is_valid_varname(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_alphabetic() || first == '_') {
        return false;
    }
    if name.chars().count() > 63 {
        return false;
    }
    if !chars.all(|c| c.is_alphanumeric() || c == '_') {
        return false;
    }
    !RESERVED_WORDS.contains(&name)
}

/// A table with named columns, each a column vector of equal length.
#[derive(Debug, Clone, PartialEq)]
pub struct TableValue {
    /// Column names in order.
    pub names: Vec<String>,
    /// Column data (each column has exactly `nrows` elements).
    pub columns: Vec<Value>,
    /// Number of rows.
    pub nrows: usize,
    /// Row names (empty, or exactly `nrows` unique names).
    pub row_names: Vec<String>,
    /// Dimension names: `[Rows, Variables]`.
    pub dimension_names: [String; 2],
    /// Variable descriptions (empty, or one per column).
    pub descriptions: Vec<String>,
    /// Variable units (empty, or one per column).
    pub units: Vec<String>,
    /// Optional user data attached to the table.
    pub user_data: Option<Box<Value>>,
}

impl TableValue {
    /// An empty 0x0 table with default dimension names.
    pub fn empty() -> Self {
        Self {
            names: Vec::new(),
            columns: Vec::new(),
            nrows: 0,
            row_names: Vec::new(),
            dimension_names: ["Rows".to_string(), "Variables".to_string()],
            descriptions: Vec::new(),
            units: Vec::new(),
            user_data: None,
        }
    }

    /// Builds a table from positionally-given columns.
    ///
    /// `nrows` equals `columns[0].dims().rows()`: column vectors N x 1 give N
    /// rows, row vectors 1 x N give a single row, scalars give one row. Every
    /// column must have the same row count (no scalar broadcasting). Names
    /// must be unique valid variable names.
    pub fn from_columns(names: Vec<String>, columns: Vec<Value>) -> Result<Self, AdytumError> {
        Self::from_columns_impl(names, columns, true)
    }

    /// Builds a table preserving arbitrary non-empty unique variable names
    /// (`VariableNamingRule='preserve'`), such as names with spaces or leading
    /// digits from a CSV header.
    pub fn from_columns_preserve(
        names: Vec<String>,
        columns: Vec<Value>,
    ) -> Result<Self, AdytumError> {
        Self::from_columns_impl(names, columns, false)
    }

    fn from_columns_impl(
        names: Vec<String>,
        columns: Vec<Value>,
        strict_names: bool,
    ) -> Result<Self, AdytumError> {
        if names.len() != columns.len() {
            return Err(crate::rt_error(
                "Adytum:InvalidTableArgument",
                "table: number of names does not match number of columns",
            ));
        }
        let mut seen = std::collections::HashSet::new();
        for name in &names {
            if (strict_names && !is_valid_varname(name)) || (!strict_names && name.is_empty()) {
                return Err(crate::rt_error(
                    "Adytum:InvalidTableVariableName",
                    format!("table: invalid variable name '{name}'"),
                ));
            }
            if !seen.insert(name.as_str()) {
                return Err(crate::rt_error(
                    "Adytum:TableDuplicateName",
                    format!("table: duplicate variable name '{name}'"),
                ));
            }
        }
        if columns.is_empty() {
            return Ok(Self::empty());
        }
        let column_rows = |col: &Value| -> usize {
            if let Value::Struct(st) = col {
                if crate::is_categorical_struct(st) {
                    if let Some(slot) = st.slot_of("Values") {
                        if let Some(v) = st.data().get(slot) {
                            return v.dims().rows();
                        }
                    }
                }
            }
            col.dims().rows()
        };
        let nrows = column_rows(&columns[0]);
        for (i, col) in columns.iter().enumerate() {
            let rows = column_rows(col);
            if rows != nrows {
                return Err(crate::rt_error(
                    "Adytum:TableDimensionMismatch",
                    format!(
                        "table variable '{}' has {} rows, expected {}",
                        names[i], rows, nrows
                    ),
                ));
            }
        }
        let mut out = Self::empty();
        out.names = names;
        out.columns = columns;
        out.nrows = nrows;
        Ok(out)
    }

    /// Builds a table from name/value pairs (delegates to [`from_columns`]).
    pub fn new(pairs: Vec<(String, Value)>) -> Result<Self, AdytumError> {
        let (names, columns): (Vec<String>, Vec<Value>) = pairs.into_iter().unzip();
        Self::from_columns(names, columns)
    }

    /// Sets and validates row names (`nrows` unique non-empty strings, or an
    /// empty vector to clear them).
    pub fn set_row_names(&mut self, names: Vec<String>) -> Result<(), AdytumError> {
        if !names.is_empty() {
            if names.len() != self.nrows {
                return Err(crate::rt_error(
                    "Adytum:InvalidRowNames",
                    format!(
                        "RowNames must have {} entries, got {}",
                        self.nrows,
                        names.len()
                    ),
                ));
            }
            let mut seen = std::collections::HashSet::new();
            for name in &names {
                if name.is_empty() || !seen.insert(name.as_str()) {
                    return Err(crate::rt_error(
                        "Adytum:InvalidRowNames",
                        "RowNames must be unique non-empty strings",
                    ));
                }
            }
        }
        self.row_names = names;
        Ok(())
    }

    /// Column index by name.
    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|n| n == name)
    }

    /// Column by name.
    pub fn column(&self, name: &str) -> Option<&Value> {
        self.column_index(name).map(|i| &self.columns[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Dims, NumericArray};

    fn col(n: usize) -> Value {
        let data: Vec<f64> = (1..=n).map(|x| x as f64).collect();
        Value::Double(NumericArray::from_column_major(Dims::matrix(n, 1), data))
    }

    #[test]
    fn table_columns_named() {
        let t = TableValue::new(vec![("Age".into(), col(3)), ("Score".into(), col(3))]).unwrap();
        assert_eq!(t.nrows, 3);
        assert_eq!(t.names, vec!["Age", "Score"]);
        assert!(t.column("Age").is_some());
        assert!(t.column("Missing").is_none());
    }

    #[test]
    fn table_from_columns_semantics() {
        // column vector N x 1 -> N rows
        let t =
            TableValue::from_columns(vec!["a".into(), "b".into()], vec![col(3), col(3)]).unwrap();
        assert_eq!(t.nrows, 3);
        assert_eq!(
            t.dimension_names,
            ["Rows".to_string(), "Variables".to_string()]
        );
        assert!(t.row_names.is_empty() && t.descriptions.is_empty() && t.units.is_empty());
        assert!(t.user_data.is_none());
        // row vector 1 x N -> one row; scalar -> one row
        let row = Value::Double(NumericArray::from_column_major(
            Dims::matrix(1, 3),
            vec![1.0, 2.0, 3.0],
        ));
        let t =
            TableValue::from_columns(vec!["r".into(), "s".into()], vec![row, Value::scalar(7.0)])
                .unwrap();
        assert_eq!(t.nrows, 1);
        // no scalar broadcast: scalar 1 row vs column 2 rows -> mismatch
        let err = TableValue::from_columns(
            vec!["a".into(), "b".into()],
            vec![col(2), Value::scalar(1.0)],
        );
        assert!(
            err.unwrap_err()
                .to_string()
                .contains("Adytum:TableDimensionMismatch")
        );
        // duplicate names
        let err = TableValue::from_columns(vec!["a".into(), "a".into()], vec![col(2), col(2)]);
        assert!(
            err.unwrap_err()
                .to_string()
                .contains("Adytum:TableDuplicateName")
        );
        // invalid names
        for bad in ["1x", "a-b", "", "for"] {
            let err = TableValue::from_columns(vec![bad.into()], vec![col(1)]);
            assert!(
                err.unwrap_err()
                    .to_string()
                    .contains("Adytum:InvalidTableVariableName"),
                "{bad}"
            );
        }
        // empty table
        assert_eq!(TableValue::empty().nrows, 0);
    }

    #[test]
    fn table_row_names_validation() {
        let mut t = TableValue::from_columns(vec!["a".into()], vec![col(3)]).unwrap();
        t.set_row_names(vec!["r1".into(), "r2".into(), "r3".into()])
            .unwrap();
        assert_eq!(t.row_names.len(), 3);
        // wrong length
        assert!(t.set_row_names(vec!["r1".into()]).is_err());
        // duplicates
        assert!(
            t.set_row_names(vec!["r1".into(), "r1".into(), "r2".into()])
                .is_err()
        );
        // clearing is allowed
        t.set_row_names(Vec::new()).unwrap();
        assert!(t.row_names.is_empty());
    }

    #[test]
    fn table_rejects_mismatched_rows() {
        let err = TableValue::new(vec![("a".into(), col(3)), ("b".into(), col(2))]).unwrap_err();
        assert_eq!(err.kind(), "runtime");
    }
}
