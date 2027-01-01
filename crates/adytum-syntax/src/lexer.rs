//! Hand-written lexer for .m source aligned with MATLAB behavior.
//!
//! The lexer never panics on arbitrary input: every byte produces a token or
//! a diagnostic. It emits `Newline` tokens as statement separators, handles
//! `...` continuations, `%` line comments, `%{ ... %}` block comments and
//! distinguishes the transpose operator `'` from a character literal by
//! adjacency to the previous value token.

use crate::diagnostic::{Diagnostic, codes};
use crate::token::{Keyword, NumberLit, Op, Span, Token, TokenKind};

/// Output of [`lex`]: tokens followed by an explicit [`TokenKind::Eof`].
#[derive(Debug, Clone, PartialEq)]
pub struct LexResult {
    /// All tokens, ending with one [`TokenKind::Eof`].
    pub tokens: Vec<Token>,
    /// Lexical diagnostics, in source order.
    pub diagnostics: Vec<Diagnostic>,
}

/// Tokenizes `.m` source.
pub fn lex(source: &str) -> LexResult {
    let mut lexer = Lexer::new(source);
    lexer.run();
    LexResult {
        tokens: lexer.tokens,
        diagnostics: lexer.diagnostics,
    }
}

struct Lexer<'a> {
    source: &'a str,
    bytes: &'a [u8],
    pos: usize,
    space_before: bool,
    prev_value: bool,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            bytes: source.as_bytes(),
            pos: 0,
            space_before: true,
            prev_value: false,
            tokens: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    fn len(&self) -> usize {
        self.bytes.len()
    }

    fn push(&mut self, kind: TokenKind, start: usize, end: usize) {
        self.prev_value = ends_value(&kind);
        self.tokens
            .push(Token::new(kind, Span::new(start, end), self.space_before));
        self.space_before = false;
    }

    fn error(&mut self, start: usize, end: usize, code: &'static str, message: impl Into<String>) {
        self.diagnostics
            .push(Diagnostic::new(Span::new(start, end), code, message));
    }

    fn run(&mut self) {
        // A UTF-8 BOM at the very start of a `.m` file is skipped silently
        // (MATLAB accepts BOM-prefixed source).
        if self.bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
            self.pos = 3;
        }
        // A POSIX shebang on the first line (`#!/usr/bin/env adytum`) lets
        // executable `.m` scripts be run directly; treat it as a comment.
        if self.bytes.starts_with(b"#!") {
            while self.pos < self.len() && self.bytes[self.pos] != b'\n' {
                self.pos += 1;
            }
            self.space_before = true;
        }
        while self.pos < self.len() {
            let b = self.bytes[self.pos];
            match b {
                b' ' | b'\t' | 0x0C => {
                    self.pos += 1;
                    self.space_before = true;
                }
                b'\n' | b'\r' => self.lex_newline(),
                b'%' => self.lex_comment(),
                b'.' => self.lex_dot(),
                b'0'..=b'9' => self.lex_number_at(self.pos),
                b'a'..=b'z' | b'A'..=b'Z' | b'_' => self.lex_ident(),
                _ if b >= 0x80 && is_unicode_ident_start(self.bytes, self.pos) => {
                    self.lex_unicode_ident();
                }
                b'\'' | b'"' => self.lex_string_or_transpose(b),
                b'(' => self.single(TokenKind::LParen, 1),
                b')' => self.single(TokenKind::RParen, 1),
                b'[' => self.single(TokenKind::LBracket, 1),
                b']' => self.single(TokenKind::RBracket, 1),
                b'{' => self.single(TokenKind::LBrace, 1),
                b'}' => self.single(TokenKind::RBrace, 1),
                b',' => self.single(TokenKind::Comma, 1),
                b';' => self.single(TokenKind::Semicolon, 1),
                b'+' => self.single(TokenKind::Op(Op::Plus), 1),
                b'-' => self.single(TokenKind::Op(Op::Minus), 1),
                b'*' => self.single(TokenKind::Op(Op::Star), 1),
                b'/' => self.single(TokenKind::Op(Op::Slash), 1),
                b'\\' => self.single(TokenKind::Op(Op::Backslash), 1),
                b'^' => self.single(TokenKind::Op(Op::Caret), 1),
                b':' => self.single(TokenKind::Op(Op::Colon), 1),
                b'@' => self.single(TokenKind::Op(Op::At), 1),
                b'<' => self.op_with_equals(Op::Lt, Op::Le),
                b'>' => self.op_with_equals(Op::Gt, Op::Ge),
                b'=' => self.assign_or_eq(),
                b'~' => self.not_or_ne(),
                b'&' => self.and_or_short(),
                b'|' => self.or_short(),
                b'#' => {
                    let start = self.pos;
                    self.error(
                        start,
                        start + 1,
                        codes::INVALID_CHAR,
                        "invalid character '#' (Octave-only comment syntax is not accepted)",
                    );
                    self.push(TokenKind::Error("#".into()), start, start + 1);
                    self.pos += 1;
                }
                _ => self.invalid_char(),
            }
        }
        let end = self.len();
        self.tokens.push(Token::new(
            TokenKind::Eof,
            Span::new(end, end),
            self.space_before,
        ));
    }

    fn single(&mut self, kind: TokenKind, width: usize) {
        let start = self.pos;
        self.pos += width;
        self.push(kind, start, self.pos);
    }

    fn lex_newline(&mut self) {
        let start = self.pos;
        if self.bytes[self.pos] == b'\r'
            && self.pos + 1 < self.len()
            && self.bytes[self.pos + 1] == b'\n'
        {
            self.pos += 2;
        } else {
            self.pos += 1;
        }
        self.push(TokenKind::Newline, start, self.pos);
    }

    fn lex_comment(&mut self) {
        let start = self.pos;
        if self.is_block_comment_start() {
            if let Some(end) = self.find_block_comment_end() {
                self.pos = end;
                self.space_before = true;
                self.prev_value = false;
                return;
            }
            self.error(
                start,
                start + 2,
                codes::UNTERMINATED_BLOCK_COMMENT,
                "unterminated block comment: expected a line containing only '%}'",
            );
            self.pos = self.len();
            return;
        }
        // Line comment: skip up to (not including) the newline.
        while self.pos < self.len()
            && self.bytes[self.pos] != b'\n'
            && self.bytes[self.pos] != b'\r'
        {
            self.pos += 1;
        }
        self.space_before = true;
    }

    fn is_block_comment_start(&self) -> bool {
        if self.pos + 1 >= self.len() || self.bytes[self.pos + 1] != b'{' {
            return false;
        }
        // Nothing but horizontal whitespace before `%` on this line.
        let line_start = self.bytes[..self.pos]
            .iter()
            .rposition(|&b| b == b'\n' || b == b'\r')
            .map_or(0, |i| i + 1);
        if !self.bytes[line_start..self.pos]
            .iter()
            .all(|&b| b == b' ' || b == b'\t')
        {
            return false;
        }
        // Nothing but horizontal whitespace after `%{` on this line.
        let mut i = self.pos + 2;
        while i < self.len() && self.bytes[i] != b'\n' && self.bytes[i] != b'\r' {
            if self.bytes[i] != b' ' && self.bytes[i] != b'\t' {
                return false;
            }
            i += 1;
        }
        true
    }

    /// Returns the position just after the line holding the closing `%}`, if any.
    fn find_block_comment_end(&self) -> Option<usize> {
        let mut line_start = self.pos;
        // Skip the remainder of the opening line.
        while line_start < self.len()
            && self.bytes[line_start] != b'\n'
            && self.bytes[line_start] != b'\r'
        {
            line_start += 1;
        }
        while line_start < self.len() {
            // Move past the newline that ends the previous line.
            if self.bytes[line_start] == b'\r'
                && line_start + 1 < self.len()
                && self.bytes[line_start + 1] == b'\n'
            {
                line_start += 2;
            } else {
                line_start += 1;
            }
            let mut line_end = line_start;
            while line_end < self.len()
                && self.bytes[line_end] != b'\n'
                && self.bytes[line_end] != b'\r'
            {
                line_end += 1;
            }
            let trimmed_start = self.bytes[line_start..line_end]
                .iter()
                .position(|&b| b != b' ' && b != b'\t')
                .map_or(line_end, |i| line_start + i);
            let trimmed_len = self.bytes[trimmed_start..line_end]
                .iter()
                .rev()
                .position(|&b| b != b' ' && b != b'\t')
                .map_or(0, |i| line_end - trimmed_start - i);
            if trimmed_len == 2 && &self.bytes[trimmed_start..trimmed_start + 2] == b"%}" {
                let mut end = line_end;
                if end < self.len() {
                    if self.bytes[end] == b'\r'
                        && end + 1 < self.len()
                        && self.bytes[end + 1] == b'\n'
                    {
                        end += 2;
                    } else {
                        end += 1;
                    }
                }
                return Some(end);
            }
            line_start = line_end;
        }
        None
    }

    fn lex_dot(&mut self) {
        let start = self.pos;
        if start + 2 < self.len() && self.bytes[start + 1] == b'.' && self.bytes[start + 2] == b'.'
        {
            // `...` continuation: skip rest of line including the newline.
            self.pos += 3;
            while self.pos < self.len()
                && self.bytes[self.pos] != b'\n'
                && self.bytes[self.pos] != b'\r'
            {
                self.pos += 1;
            }
            if self.pos < self.len() {
                if self.bytes[self.pos] == b'\r'
                    && self.pos + 1 < self.len()
                    && self.bytes[self.pos + 1] == b'\n'
                {
                    self.pos += 2;
                } else {
                    self.pos += 1;
                }
            }
            self.space_before = true;
            return;
        }
        if start + 1 < self.len() {
            if self.bytes[start + 1].is_ascii_digit() {
                self.lex_number_at(start);
                return;
            }
            let two = match self.bytes[start + 1] {
                b'\'' => Some(Op::DotTranspose),
                b'*' => Some(Op::DotStar),
                b'/' => Some(Op::DotSlash),
                b'\\' => Some(Op::DotBackslash),
                b'^' => Some(Op::DotCaret),
                _ => None,
            };
            if let Some(op) = two {
                self.pos += 2;
                self.push(TokenKind::Op(op), start, self.pos);
                return;
            }
        }
        self.pos += 1;
        self.push(TokenKind::Op(Op::Dot), start, self.pos);
    }

    fn lex_ident(&mut self) {
        let start = self.pos;
        self.pos += 1;
        while self.pos < self.len() {
            let b = self.bytes[self.pos];
            if is_ident_continue(b) {
                self.pos += 1;
            } else if b >= 0x80 && is_unicode_ident_start(self.bytes, self.pos) {
                let ch = self.source[self.pos..].chars().next().unwrap();
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
        let word = &self.source[start..self.pos];
        let kind = match Keyword::from_word(word) {
            Some(keyword) => TokenKind::Keyword(keyword),
            None => TokenKind::Ident(word.to_string()),
        };
        self.push(kind, start, self.pos);
    }

    fn lex_unicode_ident(&mut self) {
        let start = self.pos;
        let ch = self.source[self.pos..].chars().next().unwrap();
        self.pos += ch.len_utf8();
        while self.pos < self.len() {
            let c = self.source[self.pos..].chars().next().unwrap();
            if c.is_alphanumeric() || c == '_' {
                self.pos += c.len_utf8();
            } else {
                break;
            }
        }
        let word = &self.source[start..self.pos];
        let kind = match Keyword::from_word(word) {
            Some(keyword) => TokenKind::Keyword(keyword),
            None => TokenKind::Ident(word.to_string()),
        };
        self.push(kind, start, self.pos);
    }

    fn lex_number_at(&mut self, start: usize) {
        let (end, result) = scan_number(self.source, self.bytes, start);
        match result {
            Ok(number) => {
                self.pos = end;
                self.push(TokenKind::Number(number), start, end);
            }
            Err(message) => {
                self.pos = end;
                self.error(start, end, codes::INVALID_NUMBER, message);
                self.push(
                    TokenKind::Error(self.source[start..end].to_string()),
                    start,
                    end,
                );
            }
        }
    }

    fn lex_string_or_transpose(&mut self, quote: u8) {
        let start = self.pos;
        if quote == b'\'' && !self.space_before && self.prev_value {
            self.pos += 1;
            self.push(TokenKind::Op(Op::Transpose), start, self.pos);
            return;
        }
        let (end, result) = scan_string(self.source, self.bytes, start, quote);
        match result {
            Ok(content) => {
                self.pos = end;
                let kind = if quote == b'"' {
                    TokenKind::DqString(content)
                } else {
                    TokenKind::String(content)
                };
                self.push(kind, start, end);
            }
            Err(message) => {
                self.pos = end;
                self.error(start, end, codes::UNTERMINATED_STRING, message);
                self.push(
                    TokenKind::Error(self.source[start..end].to_string()),
                    start,
                    end,
                );
            }
        }
    }

    fn op_with_equals(&mut self, lone: Op, paired: Op) {
        let start = self.pos;
        if self.pos + 1 < self.len() && self.bytes[self.pos + 1] == b'=' {
            self.pos += 2;
            self.push(TokenKind::Op(paired), start, self.pos);
        } else {
            self.pos += 1;
            self.push(TokenKind::Op(lone), start, self.pos);
        }
    }

    fn assign_or_eq(&mut self) {
        let start = self.pos;
        if self.pos + 1 < self.len() && self.bytes[self.pos + 1] == b'=' {
            self.pos += 2;
            self.push(TokenKind::Op(Op::Eq), start, self.pos);
        } else {
            self.pos += 1;
            self.push(TokenKind::Op(Op::Assign), start, self.pos);
        }
    }

    fn not_or_ne(&mut self) {
        let start = self.pos;
        if self.pos + 1 < self.len() && self.bytes[self.pos + 1] == b'=' {
            self.pos += 2;
            self.push(TokenKind::Op(Op::Ne), start, self.pos);
        } else {
            self.pos += 1;
            self.push(TokenKind::Op(Op::Not), start, self.pos);
        }
    }

    fn and_or_short(&mut self) {
        let start = self.pos;
        if self.pos + 1 < self.len() && self.bytes[self.pos + 1] == b'&' {
            self.pos += 2;
            self.push(TokenKind::Op(Op::ShortAnd), start, self.pos);
        } else {
            self.pos += 1;
            self.push(TokenKind::Op(Op::And), start, self.pos);
        }
    }

    fn or_short(&mut self) {
        let start = self.pos;
        if self.pos + 1 < self.len() && self.bytes[self.pos + 1] == b'|' {
            self.pos += 2;
            self.push(TokenKind::Op(Op::ShortOr), start, self.pos);
        } else {
            self.pos += 1;
            self.push(TokenKind::Op(Op::Or), start, self.pos);
        }
    }

    fn invalid_char(&mut self) {
        let start = self.pos;
        let ch = self.source[start..].chars().next().unwrap_or('\u{FFFD}');
        let end = start + ch.len_utf8();
        self.pos = end;
        self.error(
            start,
            end,
            codes::INVALID_CHAR,
            format!("invalid character '{ch}'"),
        );
        self.push(TokenKind::Error(ch.to_string()), start, end);
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_unicode_ident_start(bytes: &[u8], pos: usize) -> bool {
    let ch = std::str::from_utf8(&bytes[pos..])
        .ok()
        .and_then(|s| s.chars().next());
    matches!(ch, Some(c) if c.is_alphabetic())
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn ends_value(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Ident(_)
            | TokenKind::Number(_)
            | TokenKind::String(_)
            | TokenKind::RParen
            | TokenKind::RBracket
            | TokenKind::RBrace
    ) || matches!(kind, TokenKind::Op(Op::Transpose | Op::DotTranspose))
        || matches!(kind, TokenKind::Keyword(Keyword::End))
}

fn scan_string(
    source: &str,
    bytes: &[u8],
    start: usize,
    quote: u8,
) -> (usize, Result<String, String>) {
    let len = bytes.len();
    let mut i = start + 1;
    let mut out = String::new();
    let mut seg_start = i;
    while i < len {
        let b = bytes[i];
        if b == quote {
            if i + 1 < len && bytes[i + 1] == quote {
                out.push_str(&source[seg_start..i]);
                out.push(quote as char);
                i += 2;
                seg_start = i;
                continue;
            }
            out.push_str(&source[seg_start..i]);
            i += 1;
            return (i, Ok(out));
        }
        if b == b'\n' || b == b'\r' {
            return (i, Err("unterminated string literal".to_string()));
        }
        i += source[i..]
            .chars()
            .next()
            .map(|c| c.len_utf8())
            .unwrap_or(1);
    }
    (len, Err("unterminated string literal".to_string()))
}

fn scan_number(source: &str, bytes: &[u8], start: usize) -> (usize, Result<NumberLit, String>) {
    let len = bytes.len();
    let mut i = start;
    let is_hex = bytes[i] == b'0' && i + 1 < len && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X');
    let value;
    if is_hex {
        i += 2;
        let digits_start = i;
        while i < len && bytes[i].is_ascii_hexdigit() {
            i += 1;
        }
        if i == digits_start {
            return (i, Err("malformed hexadecimal literal".to_string()));
        }
        let text = &source[digits_start..i];
        match u64::from_str_radix(text, 16) {
            Ok(parsed) => value = parsed as f64,
            Err(_) => return (i, Err("malformed hexadecimal literal".to_string())),
        }
    } else {
        while i < len && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i < len && bytes[i] == b'.' {
            // Do not consume a '.' that starts a dot operator (./ .* .\ .^ .').
            let dot_op = i + 1 < len && matches!(bytes[i + 1], b'/' | b'*' | b'\\' | b'^' | b'\'');
            if !dot_op {
                i += 1;
                while i < len && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
        }
        let mut exp_part = false;
        if i < len && (bytes[i] == b'e' || bytes[i] == b'E') {
            let e_pos = i;
            i += 1;
            if i < len && (bytes[i] == b'+' || bytes[i] == b'-') {
                i += 1;
            }
            let digits_start = i;
            while i < len && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i == digits_start {
                return (
                    i,
                    Err(format!("malformed exponent in '{}'", &source[start..i])),
                );
            }
            let _ = e_pos;
            exp_part = true;
        }
        let _ = exp_part;
        let text = &source[start..i];
        let normalized = if text.starts_with('.') {
            format!("0{text}")
        } else {
            text.to_string()
        };
        match normalized.parse::<f64>() {
            Ok(parsed) => value = parsed,
            Err(_) => return (i, Err(format!("malformed numeric literal '{text}'"))),
        }
    }

    let mut imaginary = false;
    if i < len
        && (bytes[i] == b'i' || bytes[i] == b'j')
        && (i + 1 >= len || !is_ident_continue(bytes[i + 1]))
    {
        imaginary = true;
        i += 1;
    }

    if i < len && is_ident_start(bytes[i]) {
        while i < len && is_ident_continue(bytes[i]) {
            i += 1;
        }
        return (
            i,
            Err(format!("invalid numeric literal '{}'", &source[start..i])),
        );
    }

    let raw = source[start..i].to_string();
    (
        i,
        Ok(NumberLit {
            raw,
            value,
            imaginary,
            hex: is_hex,
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<TokenKind> {
        lex(source).tokens.into_iter().map(|t| t.kind).collect()
    }

    #[test]
    fn lexes_shebang_as_first_line_comment() {
        let result = lex("#!/usr/bin/env adytum\nx = 1;\n");
        assert!(
            result.diagnostics.is_empty(),
            "unexpected diagnostics: {:?}",
            result.diagnostics
        );
        assert!(kinds("#!/usr/bin/env adytum\nx = 1;\n").contains(&TokenKind::Ident("x".into())));
        assert!(!lex("x = 1; # comment\n").diagnostics.is_empty());
    }

    #[test]
    fn lexes_arithmetic_assignment() {
        let tokens = kinds("x = 1 + 2*3;");
        assert_eq!(
            tokens,
            vec![
                TokenKind::Ident("x".into()),
                TokenKind::Op(Op::Assign),
                TokenKind::Number(NumberLit {
                    raw: "1".into(),
                    value: 1.0,
                    imaginary: false,
                    hex: false
                }),
                TokenKind::Op(Op::Plus),
                TokenKind::Number(NumberLit {
                    raw: "2".into(),
                    value: 2.0,
                    imaginary: false,
                    hex: false
                }),
                TokenKind::Op(Op::Star),
                TokenKind::Number(NumberLit {
                    raw: "3".into(),
                    value: 3.0,
                    imaginary: false,
                    hex: false
                }),
                TokenKind::Semicolon,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn keywords_and_identifiers() {
        let tokens = kinds("if x end");
        assert_eq!(
            tokens,
            vec![
                TokenKind::Keyword(Keyword::If),
                TokenKind::Ident("x".into()),
                TokenKind::Keyword(Keyword::End),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn numbers_cover_hex_decimal_and_imaginary() {
        let tokens = kinds("0x1F .5 1. 1e3 2.5j");
        let values: Vec<(f64, bool, bool)> = tokens
            .iter()
            .filter_map(|k| match k {
                TokenKind::Number(n) => Some((n.value, n.imaginary, n.hex)),
                _ => None,
            })
            .collect();
        assert_eq!(
            values,
            vec![
                (31.0, false, true),
                (0.5, false, false),
                (1.0, false, false),
                (1000.0, false, false),
                (2.5, true, false)
            ]
        );
    }

    #[test]
    fn transpose_vs_string_by_adjacency() {
        let tokens = kinds("a' ; [a ' b'] ; 'ab''c'");
        assert!(tokens.contains(&TokenKind::Op(Op::Transpose)));
        let strings: Vec<_> = tokens
            .iter()
            .filter_map(|k| match k {
                TokenKind::String(s) => Some(s.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(strings, vec![" b".to_string(), "ab'c".to_string()]);
    }

    #[test]
    fn string_double_quote_escapes() {
        let tokens = kinds("\"a\"\"b\"");
        assert_eq!(
            tokens,
            vec![TokenKind::DqString("a\"b".into()), TokenKind::Eof]
        );
    }

    #[test]
    fn comments_and_continuations() {
        let result = lex("x = 1; % comment\n%{\nblock\n%}\ny = 2;\nz = 1 + ... comment\n 2;");
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        let names: Vec<_> = result
            .tokens
            .iter()
            .filter_map(|t| match &t.kind {
                TokenKind::Ident(name) => Some(name.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(names, vec!["x", "y", "z"]);
    }

    #[test]
    fn rejects_hash_and_reports_unterminated_string() {
        let hash = lex("# not a comment");
        assert!(
            hash.diagnostics
                .iter()
                .any(|d| d.code == codes::INVALID_CHAR)
        );
        let string = lex("x = 'abc\n");
        assert!(
            string
                .diagnostics
                .iter()
                .any(|d| d.code == codes::UNTERMINATED_STRING)
        );
    }

    #[test]
    fn dot_operators_and_transpose() {
        let tokens = kinds("a.' b.*c ./d .\\e .^f");
        for expected in [
            Op::DotTranspose,
            Op::DotStar,
            Op::DotSlash,
            Op::DotBackslash,
            Op::DotCaret,
        ] {
            assert!(
                tokens.contains(&TokenKind::Op(expected)),
                "missing {expected:?}"
            );
        }
    }

    #[test]
    fn arbitrary_bytes_never_panic() {
        let inputs = [
            "\u{0}\u{7f}",
            "é",
            "'",
            "\"",
            "0x",
            "1e",
            "1e+",
            "....",
            "%{",
            "~",
            "\r\n",
        ];
        for input in inputs {
            let result = lex(input);
            assert_eq!(result.tokens.last().map(|t| &t.kind), Some(&TokenKind::Eof));
        }
    }

    #[test]
    fn space_before_is_recorded_for_matrix_disambiguation() {
        let tokens = lex("[1 -2] [1 - 2]").tokens;
        let positions: Vec<(String, bool)> = tokens
            .iter()
            .map(|t| (t.kind.text(), t.space_before))
            .collect();
        assert_eq!(positions[2], ("-".to_string(), true)); // [1 -2]
        assert_eq!(positions[3], ("2".to_string(), false));
        assert!(positions.iter().any(|(text, space)| text == "-" && *space));
    }
}
