//! Lexer, parser and diagnostics for .m source aligned with MATLAB behavior.
//!
//! M1 provides a hand-written lexer (`lex`) and a recursive-descent parser
//! (`parse`) for the statement, expression, function, control-flow, matrix
//! and cell syntax of `.m` files. The parser recovers at statement boundaries
//! and reports diagnostics with `A1xx` (lexical) and `A2xx` (syntax) codes.
//!
//! `classdef` and `arguments` blocks are recognised and kept opaque at M1;
//! their semantics belong to later milestones.

pub mod ast;
pub mod diagnostic;
pub mod lexer;
pub mod parser;
pub mod token;

pub use ast::{Expr, ExprKind, FunctionDef, Program, Stmt, StmtKind};
pub use diagnostic::Diagnostic;
pub use lexer::{LexResult, lex};
pub use parser::{ParseResult, parse};
pub use token::{Keyword, NumberLit, Op, Span, Token, TokenKind};
