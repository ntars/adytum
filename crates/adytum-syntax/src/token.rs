//! Tokens, spans and keywords for the `.m` lexer.

use std::fmt;

/// Byte range in a UTF-8 source file (`start` inclusive, `end` exclusive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// Inclusive start byte offset.
    pub start: usize,
    /// Exclusive end byte offset.
    pub end: usize,
}

impl Span {
    /// Creates a span from `start` to `end` byte offsets.
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// Length in bytes.
    pub fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// True when the span is empty.
    pub fn is_empty(&self) -> bool {
        self.start >= self.end
    }

    /// Smallest span covering both inputs.
    pub fn join(self, other: Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

/// Reserved words recognised by the lexer.
///
/// `arguments`, `properties` and `methods` are contextual: the lexer emits
/// them as keywords, and the parser accepts them as identifiers where the
/// language allows that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    /// `function`
    Function,
    /// `end`
    End,
    /// `if`
    If,
    /// `elseif`
    Elseif,
    /// `else`
    Else,
    /// `for`
    For,
    /// `while`
    While,
    /// `switch`
    Switch,
    /// `case`
    Case,
    /// `otherwise`
    Otherwise,
    /// `try`
    Try,
    /// `catch`
    Catch,
    /// `break`
    Break,
    /// `continue`
    Continue,
    /// `return`
    Return,
    /// `global`
    Global,
    /// `persistent`
    Persistent,
    /// `classdef`
    Classdef,
    /// `properties`
    Properties,
    /// `methods`
    Methods,
    /// `events`
    Events,
    /// `enumeration`
    Enumeration,
    /// `parfor`
    Parfor,
    /// `spmd`
    Spmd,
}

impl Keyword {
    /// Maps an identifier-like word to a keyword, if it is reserved.
    pub fn from_word(word: &str) -> Option<Self> {
        Some(match word {
            "function" => Self::Function,
            "end" => Self::End,
            "if" => Self::If,
            "elseif" => Self::Elseif,
            "else" => Self::Else,
            "for" => Self::For,
            "while" => Self::While,
            "switch" => Self::Switch,
            "case" => Self::Case,
            "otherwise" => Self::Otherwise,
            "try" => Self::Try,
            "catch" => Self::Catch,
            "break" => Self::Break,
            "continue" => Self::Continue,
            "return" => Self::Return,
            "global" => Self::Global,
            "persistent" => Self::Persistent,
            "classdef" => Self::Classdef,
            "properties" => Self::Properties,
            "methods" => Self::Methods,
            "events" => Self::Events,
            "enumeration" => Self::Enumeration,
            "parfor" => Self::Parfor,
            "spmd" => Self::Spmd,
            _ => return None,
        })
    }

    /// Spelling of the keyword in source.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Function => "function",
            Self::End => "end",
            Self::If => "if",
            Self::Elseif => "elseif",
            Self::Else => "else",
            Self::For => "for",
            Self::While => "while",
            Self::Switch => "switch",
            Self::Case => "case",
            Self::Otherwise => "otherwise",
            Self::Try => "try",
            Self::Catch => "catch",
            Self::Break => "break",
            Self::Continue => "continue",
            Self::Return => "return",
            Self::Global => "global",
            Self::Persistent => "persistent",
            Self::Classdef => "classdef",
            Self::Properties => "properties",
            Self::Methods => "methods",
            Self::Events => "events",
            Self::Enumeration => "enumeration",
            Self::Parfor => "parfor",
            Self::Spmd => "spmd",
        }
    }

    /// True for keywords that open a block closed by `end`.
    pub fn opens_block(&self) -> bool {
        matches!(
            self,
            Self::Function
                | Self::If
                | Self::For
                | Self::While
                | Self::Switch
                | Self::Try
                | Self::Parfor
                | Self::Spmd
                | Self::Classdef
        )
    }
}

/// Operators and punctuation that are not grouping delimiters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `\`
    Backslash,
    /// `^`
    Caret,
    /// `.*`
    DotStar,
    /// `./`
    DotSlash,
    /// `.\`
    DotBackslash,
    /// `.^`
    DotCaret,
    /// `'` transpose
    Transpose,
    /// `.'`
    DotTranspose,
    /// `==`
    Eq,
    /// `~=`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
    /// `&`
    And,
    /// `|`
    Or,
    /// `&&`
    ShortAnd,
    /// `||`
    ShortOr,
    /// `~`
    Not,
    /// `=`
    Assign,
    /// `:`
    Colon,
    /// `.`
    Dot,
    /// `@`
    At,
}

impl Op {
    /// Spelling of the operator.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Star => "*",
            Self::Slash => "/",
            Self::Backslash => "\\",
            Self::Caret => "^",
            Self::DotStar => ".*",
            Self::DotSlash => "./",
            Self::DotBackslash => ".\\",
            Self::DotCaret => ".^",
            Self::Transpose => "'",
            Self::DotTranspose => ".'",
            Self::Eq => "==",
            Self::Ne => "~=",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
            Self::And => "&",
            Self::Or => "|",
            Self::ShortAnd => "&&",
            Self::ShortOr => "||",
            Self::Not => "~",
            Self::Assign => "=",
            Self::Colon => ":",
            Self::Dot => ".",
            Self::At => "@",
        }
    }
}

/// A numeric literal as written in source.
#[derive(Debug, Clone, PartialEq)]
pub struct NumberLit {
    /// Raw text, including any imaginary suffix.
    pub raw: String,
    /// Numeric value of the real part, or of the imaginary coefficient when
    /// `imaginary` is true.
    pub value: f64,
    /// True when the literal carries an `i` / `j` suffix.
    pub imaginary: bool,
    /// True when written in hexadecimal (`0x...`).
    pub hex: bool,
}

/// Lexical token kind.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    /// Identifier that is not a reserved keyword.
    Ident(String),
    /// Reserved keyword.
    Keyword(Keyword),
    /// Numeric literal.
    Number(NumberLit),
    /// Character literal contents (decoded, without quotes).
    String(String),
    /// Double-quoted string literal contents (decoded, MIT-level string class).
    DqString(String),
    /// Operator or punctuation.
    Op(Op),
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `[`
    LBracket,
    /// `]`
    RBracket,
    /// `{`
    LBrace,
    /// `}`
    RBrace,
    /// `,`
    Comma,
    /// `;`
    Semicolon,
    /// Statement-separating newline.
    Newline,
    /// Invalid input; a matching diagnostic was reported by the lexer.
    Error(String),
    /// End of input.
    Eof,
}

impl TokenKind {
    /// Best-effort source-like text of the token.
    pub fn text(&self) -> String {
        match self {
            Self::Ident(name) => name.clone(),
            Self::Keyword(keyword) => keyword.as_str().to_string(),
            Self::Number(number) => number.raw.clone(),
            Self::String(value) | Self::DqString(value) => value.clone(),
            Self::Op(op) => op.as_str().to_string(),
            Self::LParen => "(".into(),
            Self::RParen => ")".into(),
            Self::LBracket => "[".into(),
            Self::RBracket => "]".into(),
            Self::LBrace => "{".into(),
            Self::RBrace => "}".into(),
            Self::Comma => ",".into(),
            Self::Semicolon => ";".into(),
            Self::Newline => "\\n".into(),
            Self::Error(text) => text.clone(),
            Self::Eof => "<eof>".into(),
        }
    }

    /// Short human-readable description used in diagnostics.
    pub fn describe(&self) -> String {
        match self {
            Self::Ident(name) => format!("identifier '{name}'"),
            Self::Keyword(keyword) => format!("'{}'", keyword.as_str()),
            Self::Number(number) => format!("number '{}'", number.raw),
            Self::String(_) => "char literal".into(),
            Self::DqString(_) => "string literal".into(),
            Self::Op(op) => format!("'{}'", op.as_str()),
            Self::LParen => "'('".into(),
            Self::RParen => "')'".into(),
            Self::LBracket => "'['".into(),
            Self::RBracket => "']'".into(),
            Self::LBrace => "'{'".into(),
            Self::RBrace => "'}'".into(),
            Self::Comma => "','".into(),
            Self::Semicolon => "';'".into(),
            Self::Newline => "newline".into(),
            Self::Error(text) => format!("invalid token '{text}'"),
            Self::Eof => "end of input".into(),
        }
    }
}

/// A lexical token with its source span.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// What the token is.
    pub kind: TokenKind,
    /// Byte range in the source.
    pub span: Span,
    /// True when whitespace or a comment separated this token from the
    /// previous one. Matrix literals need this to disambiguate `[1 -2]`.
    pub space_before: bool,
}

impl Token {
    /// Creates a token.
    pub fn new(kind: TokenKind, span: Span, space_before: bool) -> Self {
        Self {
            kind,
            span,
            space_before,
        }
    }
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text())
    }
}
