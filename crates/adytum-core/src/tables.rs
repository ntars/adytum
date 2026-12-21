//! MATLAB `table` type: column-oriented named columns with a row count.

use crate::error::AdytumError;
use crate::value::Value;

/// A table with named columns, each a column vector of equal length.
#[derive(Debug, Clone, PartialEq)]
pub struct TableValue {
    /// Column names in order.
    pub names: Vec<String>,
    /// Column data (each column has exactly `nrows` elements).
    pub columns: Vec<Value>,
    /// Number of rows.
    pub nrows: usize,
}

impl TableValue {
    /// Builds a table from name/value pairs. All columns must have the same
    /// number of rows; scalar values are treated as one-row values.
    pub fn new(pairs: Vec<(String, Value)>) -> Result<Self, AdytumError> {
        if pairs.is_empty() {
            return Ok(Self {
                names: Vec::new(),
                columns: Vec::new(),
                nrows: 0,
            });
        }
        let mut nrows = 0usize;
        for (_, v) in &pairs {
            let d = v.dims();
            let n = if d.rows() == 1 && d.cols() > 1 {
                d.cols()
            } else {
                d.rows().max(d.cols())
            };
            nrows = nrows.max(n);
        }
        let mut names = Vec::with_capacity(pairs.len());
        let mut columns = Vec::with_capacity(pairs.len());
        for (name, value) in pairs {
            let d = value.dims();
            let got = if d.rows() == 1 && d.cols() > 1 {
                d.cols()
            } else {
                d.rows().max(d.cols())
            };
            if got != nrows && d.numel() != 1 {
                return Err(crate::rt_error(
                    "Adytum:TableDimensionMismatch",
                    format!(
                        "table variable '{}' has {} rows, expected {}",
                        name, got, nrows
                    ),
                ));
            }
            names.push(name);
            columns.push(value);
        }
        Ok(Self {
            names,
            columns,
            nrows,
        })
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
    fn table_rejects_mismatched_rows() {
        let err = TableValue::new(vec![("a".into(), col(3)), ("b".into(), col(2))]).unwrap_err();
        assert_eq!(err.kind(), "runtime");
    }
}
