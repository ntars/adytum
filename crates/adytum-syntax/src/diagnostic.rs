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

/// Chinese short description for a diagnostic code (self-authored).
pub fn zh_code_hint(code: &str) -> Option<&'static str> {
    match code {
        "A101" => Some("无效字符"),
        "A102" => Some("字符串字面量未结束"),
        "A103" => Some("数字字面量格式错误"),
        "A104" => Some("块注释未结束"),
        "A201" => Some("意外的记号"),
        "A202" => Some("缺少期望的记号或结构"),
        "A203" => Some("未闭合的定界符"),
        "A204" => Some("缺少语句分隔符"),
        "A205" => Some("赋值目标无效"),
        "A206" => Some("代码块缺少 end"),
        "A207" => Some("多余的块结束符"),
        "A208" => Some("函数头无效"),
        "A209" => Some("switch 中 case 之前有文本"),
        _ => None,
    }
}

impl Diagnostic {
    /// Creates a diagnostic from a span. When Chinese is requested
    /// (`ADYTUM_LANG=zh`), a self-authored Chinese hint is appended in
    /// full-width parentheses.
    pub fn new(span: Span, code: &'static str, message: impl Into<String>) -> Self {
        let message = message.into();
        let message = if adytum_core::lang_zh() {
            match zh_code_hint(code) {
                Some(zh) => format!("{message}（{zh}）"),
                None => message,
            }
        } else {
            message
        };
        Self {
            offset: span.start,
            length: span.len(),
            code,
            message,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zh_hints_cover_all_codes() {
        for code in [
            "A101", "A102", "A103", "A104", "A201", "A202", "A203", "A204", "A205", "A206", "A207",
            "A208", "A209",
        ] {
            assert!(zh_code_hint(code).is_some(), "missing hint for {code}");
        }
        assert!(zh_code_hint("Z999").is_none());
    }
}
