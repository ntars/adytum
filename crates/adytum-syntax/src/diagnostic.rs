//! Diagnostics produced by the lexer and parser.

use crate::token::Span;

/// A lexical or syntax diagnostic at a byte range in the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Byte offset where the problem starts.
    pub offset: usize,
    /// Length in bytes (may be zero at end of input).
    pub length: usize,
    /// Stable diagnostic code (`A1xx` lexical, `A2xx` syntax).
    pub code: &'static str,
    /// Human-readable message.
    pub message: String,
}

impl Diagnostic {
    /// Creates a diagnostic from a span.
    pub fn new(span: Span, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            offset: span.start,
            length: span.len(),
            code,
            message: message.into(),
        }
    }
}

/// Lexer/parser diagnostic codes.
pub mod codes {
    /// Invalid character in source.
    pub const INVALID_CHAR: &str = "A101";
    /// Unterminated string literal.
    pub const UNTERMINATED_STRING: &str = "A102";
    /// Malformed numeric literal.
    pub const INVALID_NUMBER: &str = "A103";
    /// Unterminated block comment.
    pub const UNTERMINATED_BLOCK_COMMENT: &str = "A104";
    /// Unexpected token.
    pub const UNEXPECTED_TOKEN: &str = "A201";
    /// Expected a specific token or construct.
    pub const EXPECTED: &str = "A202";
    /// Unclosed delimiter.
    pub const UNCLOSED_DELIMITER: &str = "A203";
    /// Missing statement separator or separator expected.
    pub const MISSING_SEPARATOR: &str = "A204";
    /// Invalid assignment target.
    pub const INVALID_LVALUE: &str = "A205";
    /// Block is missing its `end`.
    pub const MISSING_END: &str = "A206";
    /// Stray block terminator such as `end`, `else`, `case`.
    pub const STRAY_TERMINATOR: &str = "A207";
    /// Invalid function header.
    pub const BAD_FUNCTION_HEADER: &str = "A208";
    /// Text before the first `case` in a `switch`.
    pub const SWITCH_PREAMBLE: &str = "A209";
}
