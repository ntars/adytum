//! Lexer, parser and diagnostics for MATLAB/Octave `.m` source.
//!
//! M0 only fixes the public stand-in; the real tokenizer and parser land in M1.

use adytum_core::AdytumError;

/// Byte range in a UTF-8 source file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// Inclusive start byte offset.
    pub start: usize,
    /// Exclusive end byte offset.
    pub end: usize,
}

/// Placeholder for parsing `.m` source into an AST.
///
/// M1 replaces this stub with `lex` + `parse` returning a spanned AST and a
/// list of recoverable diagnostics.
pub fn parse(_source: &str) -> Result<(), AdytumError> {
    Err(AdytumError::Unimplemented {
        feature: "adytum-syntax::parse",
        milestone: "M1",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_reports_m1_stub() {
        let error = parse("x = 1;").unwrap_err();
        assert_eq!(
            error,
            AdytumError::Unimplemented {
                feature: "adytum-syntax::parse",
                milestone: "M1"
            }
        );
    }
}
