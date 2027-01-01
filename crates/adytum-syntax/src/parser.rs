//! Recursive-descent parser for the M1 `.m` syntax subset.
//!
//! The parser recovers at statement boundaries and reports multiple
//! diagnostics. It never loops without consuming input on malformed source.

use crate::ast::{
    ArgEntry, ArgumentsBlock, ClassDef, ClassProperty, Expr, ExprKind, FunctionDef, Program, Stmt,
    StmtKind,
};
use crate::diagnostic::{Diagnostic, codes};
use crate::lexer::lex;
use crate::token::{Keyword, Op, Span, Token, TokenKind};

/// Result of parsing one source file.
#[derive(Debug, Clone, PartialEq)]
pub struct ParseResult {
    /// Parsed program (always present; errors are represented as diagnostics
    /// and error placeholder nodes).
    pub program: Program,
    /// Lexical and syntax diagnostics, sorted by source offset.
    pub diagnostics: Vec<Diagnostic>,
}

impl ParseResult {
    /// True when no diagnostics were produced.
    pub fn ast_ok(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

/// Parses `.m` source into a [`ParseResult`].
pub fn parse(source: &str) -> ParseResult {
    let lexed = lex(source);
    let mut parser = Parser::new(&lexed.tokens, source);
    parser.diagnostics.extend(lexed.diagnostics);
    let body = parser.parse_body_until(&[]);
    let mut diagnostics = parser.diagnostics;
    diagnostics.sort_by_key(|d| d.offset);
    ParseResult {
        program: Program {
            body,
            span: Span::new(0, source.len()),
        },
        diagnostics,
    }
}

struct Parser<'a> {
    tokens: &'a [Token],
    source: &'a str,
    pos: usize,
    diagnostics: Vec<Diagnostic>,
    matrix_stack: Vec<usize>,
    paren_depth: usize,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token], source: &'a str) -> Self {
        Self {
            tokens,
            source,
            pos: 0,
            diagnostics: Vec::new(),
            matrix_stack: Vec::new(),
            paren_depth: 0,
        }
    }

    fn cur(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn cur_kind(&self) -> TokenKind {
        self.cur().kind.clone()
    }

    fn peek_kind(&self, offset: usize) -> &TokenKind {
        let index = (self.pos + offset).min(self.tokens.len() - 1);
        &self.tokens[index].kind
    }

    fn at_eof(&self) -> bool {
        matches!(self.cur().kind, TokenKind::Eof)
    }

    fn at_kw(&self, keyword: Keyword) -> bool {
        matches!(self.cur().kind, TokenKind::Keyword(k) if k == keyword)
    }

    fn at_any_kw(&self, keywords: &[Keyword]) -> bool {
        matches!(self.cur().kind, TokenKind::Keyword(k) if keywords.contains(&k))
    }

    fn at_op(&self, op: Op) -> bool {
        matches!(self.cur().kind, TokenKind::Op(o) if o == op)
    }

    fn bump(&mut self) -> Token {
        let token = self.tokens[self.pos.min(self.tokens.len() - 1)].clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        token
    }

    fn eat_kw(&mut self, keyword: Keyword) -> bool {
        if self.at_kw(keyword) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn eat_op(&mut self, op: Op) -> bool {
        if self.at_op(op) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn prev_end(&self) -> usize {
        if self.pos == 0 {
            0
        } else {
            self.tokens[(self.pos - 1).min(self.tokens.len() - 1)]
                .span
                .end
        }
    }

    fn error_at(&mut self, span: Span, code: &'static str, message: impl Into<String>) {
        self.diagnostics.push(Diagnostic::new(span, code, message));
    }

    fn error_here(&mut self, code: &'static str, message: impl Into<String>) {
        let span = self.cur().span;
        self.error_at(span, code, message);
    }

    fn skip_seps(&mut self) {
        while matches!(
            self.cur().kind,
            TokenKind::Comma | TokenKind::Semicolon | TokenKind::Newline
        ) {
            self.bump();
        }
    }

    fn skip_newlines(&mut self) {
        while matches!(self.cur().kind, TokenKind::Newline) {
            self.bump();
        }
    }

    fn at_block_end(&self) -> bool {
        self.at_any_kw(&[
            Keyword::End,
            Keyword::Else,
            Keyword::Elseif,
            Keyword::Case,
            Keyword::Otherwise,
            Keyword::Catch,
        ])
    }

    // ------------------------------------------------------------------
    // Statements
    // ------------------------------------------------------------------

    fn parse_body_until(&mut self, terminators: &[Keyword]) -> Vec<Stmt> {
        let mut out = Vec::new();
        loop {
            self.skip_seps();
            if self.at_eof() || self.at_any_kw(terminators) {
                break;
            }
            let start = self.pos;
            if let Some(mut stmt) = self.parse_statement() {
                stmt.suppressed = matches!(self.cur().kind, TokenKind::Semicolon);
                out.push(stmt);
            }
            if self.pos == start {
                let token = self.cur().clone();
                self.error_at(
                    token.span,
                    codes::UNEXPECTED_TOKEN,
                    format!("unexpected {}", token.kind.describe()),
                );
                self.bump();
                continue;
            }
            self.finish_statement(terminators);
        }
        out
    }

    fn finish_statement(&mut self, terminators: &[Keyword]) {
        if self.at_eof() {
            return;
        }
        if matches!(
            self.cur().kind,
            TokenKind::Comma | TokenKind::Semicolon | TokenKind::Newline
        ) {
            self.skip_seps();
            return;
        }
        if self.at_any_kw(terminators) || self.at_block_end() || self.at_kw(Keyword::Function) {
            return;
        }
        self.error_here(
            codes::MISSING_SEPARATOR,
            "expected ',', ';' or newline between statements",
        );
        while !self.at_eof()
            && !matches!(
                self.cur().kind,
                TokenKind::Comma | TokenKind::Semicolon | TokenKind::Newline
            )
            && !self.at_any_kw(terminators)
            && !self.at_block_end()
            && !self.at_kw(Keyword::Function)
        {
            self.bump();
        }
        self.skip_seps();
    }

    fn parse_statement(&mut self) -> Option<Stmt> {
        let start = self.cur().span.start;
        match self.cur_kind() {
            TokenKind::Keyword(keyword) => match keyword {
                Keyword::If => Some(self.parse_if()),
                Keyword::For => Some(self.parse_for(false)),
                Keyword::Parfor => Some(self.parse_for(true)),
                Keyword::While => Some(self.parse_while()),
                Keyword::Switch => Some(self.parse_switch()),
                Keyword::Try => Some(self.parse_try()),
                Keyword::Break => {
                    let span = self.bump().span;
                    Some(Stmt::new(StmtKind::Break, span))
                }
                Keyword::Continue => {
                    let span = self.bump().span;
                    Some(Stmt::new(StmtKind::Continue, span))
                }
                Keyword::Return => {
                    let span = self.bump().span;
                    Some(Stmt::new(StmtKind::Return, span))
                }
                Keyword::Global => Some(self.parse_decl_list(true, start)),
                Keyword::Persistent => Some(self.parse_decl_list(false, start)),
                Keyword::Function => Some(self.parse_function()),
                Keyword::Classdef => Some(self.parse_classdef()),
                Keyword::End
                | Keyword::Else
                | Keyword::Elseif
                | Keyword::Case
                | Keyword::Otherwise
                | Keyword::Catch => {
                    let token = self.bump();
                    self.error_at(
                        token.span,
                        codes::STRAY_TERMINATOR,
                        format!("unexpected '{}' with no matching block", keyword.as_str()),
                    );
                    None
                }
                _ => Some(self.parse_simple_statement()),
            },
            TokenKind::Ident(ref name)
                if name == "arguments"
                    && matches!(self.peek_kind(1), TokenKind::Newline | TokenKind::LParen) =>
            {
                Some(self.parse_arguments_block())
            }
            _ => Some(self.parse_simple_statement()),
        }
    }

    fn parse_decl_list(&mut self, global: bool, start: usize) -> Stmt {
        let keyword = if global { "global" } else { "persistent" };
        self.bump();
        let mut names = Vec::new();
        loop {
            match self.cur_kind() {
                TokenKind::Ident(name) => {
                    names.push(name);
                    self.bump();
                }
                TokenKind::Comma => {
                    self.bump();
                }
                _ => break,
            }
        }
        if names.is_empty() {
            self.error_here(
                codes::EXPECTED,
                format!("expected variable name after '{keyword}'"),
            );
        }
        let span = Span::new(start, self.prev_end());
        let kind = if global {
            StmtKind::Global { names }
        } else {
            StmtKind::Persistent { names }
        };
        Stmt::new(kind, span)
    }

    fn consume_condition_end(&mut self) {
        if matches!(
            self.cur().kind,
            TokenKind::Comma | TokenKind::Semicolon | TokenKind::Newline
        ) {
            self.skip_seps();
            return;
        }
        if self.at_eof() || self.at_block_end() || self.at_kw(Keyword::Function) {
            return;
        }
        self.error_here(
            codes::MISSING_SEPARATOR,
            "expected ',' or newline after condition",
        );
    }

    fn parse_if(&mut self) -> Stmt {
        let start = self.bump().span.start;
        let cond = self.parse_expr();
        self.consume_condition_end();
        let mut branches = Vec::new();
        let first = self.parse_body_until(&[Keyword::Elseif, Keyword::Else, Keyword::End]);
        branches.push((cond, first));
        while self.at_kw(Keyword::Elseif) {
            self.bump();
            let cond = self.parse_expr();
            self.consume_condition_end();
            let body = self.parse_body_until(&[Keyword::Elseif, Keyword::Else, Keyword::End]);
            branches.push((cond, body));
        }
        let else_body = if self.at_kw(Keyword::Else) {
            self.bump();
            self.skip_seps();
            Some(self.parse_body_until(&[Keyword::End]))
        } else {
            None
        };
        if !self.eat_kw(Keyword::End) {
            self.error_here(codes::MISSING_END, "missing 'end' for 'if'");
        }
        let span = Span::new(start, self.prev_end().max(start));
        Stmt::new(
            StmtKind::If {
                branches,
                else_body,
            },
            span,
        )
    }

    fn parse_for(&mut self, parfor: bool) -> Stmt {
        let start = self.bump().span.start;
        let var = match self.cur_kind() {
            TokenKind::Ident(name) => {
                self.bump();
                name
            }
            _ => {
                self.error_here(codes::EXPECTED, "expected loop variable after 'for'");
                String::new()
            }
        };
        if !self.eat_op(Op::Assign) {
            self.error_here(codes::EXPECTED, "expected '=' after the loop variable");
        }
        let iter = self.parse_expr();
        self.consume_condition_end();
        let body = self.parse_body_until(&[Keyword::End]);
        if !self.eat_kw(Keyword::End) {
            self.error_here(codes::MISSING_END, "missing 'end' for 'for'");
        }
        let span = Span::new(start, self.prev_end().max(start));
        Stmt::new(
            StmtKind::For {
                var,
                iter,
                body,
                parfor,
            },
            span,
        )
    }

    fn parse_while(&mut self) -> Stmt {
        let start = self.bump().span.start;
        let cond = self.parse_expr();
        self.consume_condition_end();
        let body = self.parse_body_until(&[Keyword::End]);
        if !self.eat_kw(Keyword::End) {
            self.error_here(codes::MISSING_END, "missing 'end' for 'while'");
        }
        let span = Span::new(start, self.prev_end().max(start));
        Stmt::new(StmtKind::While { cond, body }, span)
    }

    fn parse_switch(&mut self) -> Stmt {
        let start = self.bump().span.start;
        let expr = self.parse_expr();
        self.consume_condition_end();
        let preamble = self.parse_body_until(&[Keyword::Case, Keyword::Otherwise, Keyword::End]);
        if let Some(first) = preamble.first() {
            self.error_at(
                first.span,
                codes::SWITCH_PREAMBLE,
                "statements before the first 'case' in 'switch'",
            );
        }
        let mut cases = Vec::new();
        while self.at_kw(Keyword::Case) {
            self.bump();
            let case_expr = self.parse_expr();
            self.consume_condition_end();
            let body = self.parse_body_until(&[Keyword::Case, Keyword::Otherwise, Keyword::End]);
            cases.push((case_expr, body));
        }
        let otherwise = if self.at_kw(Keyword::Otherwise) {
            self.bump();
            self.skip_seps();
            Some(self.parse_body_until(&[Keyword::End]))
        } else {
            None
        };
        if !self.eat_kw(Keyword::End) {
            self.error_here(codes::MISSING_END, "missing 'end' for 'switch'");
        }
        let span = Span::new(start, self.prev_end().max(start));
        Stmt::new(
            StmtKind::Switch {
                expr,
                cases,
                otherwise,
            },
            span,
        )
    }

    fn parse_try(&mut self) -> Stmt {
        let start = self.bump().span.start;
        self.skip_seps();
        let body = self.parse_body_until(&[Keyword::Catch, Keyword::End]);
        let mut catch_var = None;
        let mut catch_body = Vec::new();
        let mut had_catch = false;
        if self.at_kw(Keyword::Catch) {
            had_catch = true;
            self.bump();
            if let TokenKind::Ident(name) = self.cur_kind() {
                catch_var = Some(name);
                self.bump();
            }
            self.skip_seps();
            catch_body = self.parse_body_until(&[Keyword::End]);
        }
        // Octave allows `try ... end` without a catch block; MATLAB code with
        // an explicit catch keeps `had_catch = true`.
        let _ = had_catch;
        if !self.eat_kw(Keyword::End) {
            self.error_here(codes::MISSING_END, "missing 'end' for 'try'");
        }
        let span = Span::new(start, self.prev_end().max(start));
        Stmt::new(
            StmtKind::Try {
                body,
                catch_var,
                catch_body,
            },
            span,
        )
    }

    fn parse_simple_statement(&mut self) -> Stmt {
        let start = self.cur().span.start;
        if let TokenKind::Ident(name) = self.cur_kind() {
            let next = &self.tokens[(self.pos + 1).min(self.tokens.len() - 1)];
            let is_word = matches!(
                next.kind,
                TokenKind::Ident(_)
                    | TokenKind::Number(_)
                    | TokenKind::String(_)
                    | TokenKind::Keyword(_)
            );
            if next.space_before && is_word {
                return self.parse_command(name, start);
            }
        }
        let lhs = self.parse_expr();
        if self.at_op(Op::Assign) {
            self.bump();
            let targets = self.assignment_targets(&lhs);
            let value = self.parse_expr();
            let span = Span::new(start, value.span.end.max(lhs.span.end));
            return Stmt::new(StmtKind::Assign { targets, value }, span);
        }
        let span = lhs.span;
        Stmt::new(StmtKind::Expr(lhs), span)
    }

    fn parse_command(&mut self, name: String, start: usize) -> Stmt {
        self.bump(); // command name
        let mut args = Vec::new();
        let mut current = String::new();
        while !self.at_eof() {
            if matches!(
                self.cur().kind,
                TokenKind::Newline | TokenKind::Semicolon | TokenKind::Comma
            ) {
                break;
            }
            let token = self.cur().clone();
            if token.space_before && !current.is_empty() {
                args.push(std::mem::take(&mut current));
            }
            match &token.kind {
                TokenKind::Ident(text) => current.push_str(text),
                TokenKind::Keyword(keyword) => current.push_str(keyword.as_str()),
                TokenKind::Number(number) => current.push_str(&number.raw),
                TokenKind::String(text) => current.push_str(text),
                TokenKind::Error(_) => {}
                other => current.push_str(&other.text()),
            }
            self.bump();
        }
        if !current.is_empty() {
            args.push(current);
        }
        let span = Span::new(start, self.prev_end().max(start));
        Stmt::new(StmtKind::Command { name, args }, span)
    }

    fn assignment_targets(&mut self, lhs: &Expr) -> Vec<Expr> {
        if let ExprKind::Matrix { rows, brace: false } = &lhs.kind {
            let mut targets = Vec::new();
            for row in rows {
                for element in row {
                    targets.push(element.clone());
                }
            }
            let valid = !targets.is_empty() && targets.iter().all(Expr::is_lvalue);
            if !valid {
                self.error_at(
                    lhs.span,
                    codes::INVALID_LVALUE,
                    "invalid assignment target list",
                );
            }
            return targets;
        }
        if !lhs.is_lvalue() {
            self.error_at(lhs.span, codes::INVALID_LVALUE, "invalid assignment target");
        }
        vec![lhs.clone()]
    }

    // ------------------------------------------------------------------
    // Functions and opaque blocks
    // ------------------------------------------------------------------

    fn parse_function(&mut self) -> Stmt {
        let start = self.bump().span.start;
        let mut outputs = Vec::new();
        if matches!(self.cur().kind, TokenKind::LBracket) {
            self.bump();
            loop {
                match self.cur_kind() {
                    TokenKind::RBracket => {
                        self.bump();
                        break;
                    }
                    TokenKind::Ident(name) => {
                        outputs.push(name);
                        self.bump();
                    }
                    TokenKind::Op(Op::Not) => {
                        outputs.push("~".into());
                        self.bump();
                    }
                    TokenKind::Comma | TokenKind::Newline => {
                        self.bump();
                    }
                    TokenKind::Eof => {
                        self.error_here(
                            codes::UNCLOSED_DELIMITER,
                            "unclosed '[' in function outputs",
                        );
                        break;
                    }
                    other => {
                        self.error_here(
                            codes::BAD_FUNCTION_HEADER,
                            format!("unexpected {} in function outputs", other.describe()),
                        );
                        self.bump();
                    }
                }
            }
            if !self.eat_op(Op::Assign) {
                self.error_here(
                    codes::BAD_FUNCTION_HEADER,
                    "expected '=' after function output list",
                );
            }
        } else if matches!(self.cur().kind, TokenKind::Ident(_))
            && matches!(self.peek_kind(1), TokenKind::Op(Op::Assign))
        {
            let name = self.bump();
            if let TokenKind::Ident(text) = name.kind {
                outputs.push(text);
            }
            self.bump(); // =
        }

        let mut name = String::new();
        match self.cur_kind() {
            TokenKind::Ident(text) => {
                name.push_str(&text);
                self.bump();
            }
            _ => self.error_here(codes::BAD_FUNCTION_HEADER, "expected function name"),
        }
        while self.at_op(Op::Dot) {
            self.bump();
            match self.cur_kind() {
                TokenKind::Ident(text) => {
                    name.push('.');
                    name.push_str(&text);
                    self.bump();
                }
                _ => {
                    self.error_here(codes::BAD_FUNCTION_HEADER, "expected name after '.'");
                    break;
                }
            }
        }

        let mut params = Vec::new();
        let mut param_defaults: Vec<Option<Expr>> = Vec::new();
        if matches!(self.cur().kind, TokenKind::LParen) {
            self.bump();
            self.paren_depth += 1;
            loop {
                self.skip_newlines();
                match self.cur_kind() {
                    TokenKind::RParen => {
                        self.bump();
                        break;
                    }
                    TokenKind::Ident(text) => {
                        params.push(text);
                        self.bump();
                        // Octave default parameter value: `function f(x = 1)`.
                        if self.at_op(Op::Assign) {
                            self.bump();
                            param_defaults.push(Some(self.parse_expr()));
                        } else {
                            param_defaults.push(None);
                        }
                    }
                    TokenKind::Op(Op::Not) => {
                        params.push("~".into());
                        param_defaults.push(None);
                        self.bump();
                    }
                    TokenKind::Comma => {
                        self.bump();
                    }
                    TokenKind::Eof => {
                        self.error_here(codes::UNCLOSED_DELIMITER, "unclosed '(' in parameters");
                        break;
                    }
                    other => {
                        self.error_here(
                            codes::BAD_FUNCTION_HEADER,
                            format!("unexpected {} in function parameters", other.describe()),
                        );
                        self.bump();
                    }
                }
            }
            self.paren_depth -= 1;
        }

        let has_end = self.function_has_end();
        let body = self.parse_function_body(has_end);
        if has_end && !self.eat_kw(Keyword::End) {
            self.error_here(codes::MISSING_END, "missing 'end' for function");
        }
        let span = Span::new(start, self.prev_end().max(start));
        Stmt::new(
            StmtKind::Function(FunctionDef {
                name,
                outputs,
                params,
                param_defaults,
                body,
            }),
            span,
        )
    }

    fn parse_function_body(&mut self, has_end: bool) -> Vec<Stmt> {
        let mut out = Vec::new();
        loop {
            self.skip_seps();
            if self.at_eof() {
                break;
            }
            if self.at_kw(Keyword::End) {
                break;
            }
            if !has_end && self.at_kw(Keyword::Function) {
                break;
            }
            let start = self.pos;
            if let Some(mut stmt) = self.parse_statement() {
                stmt.suppressed = matches!(self.cur().kind, TokenKind::Semicolon);
                out.push(stmt);
            }
            if self.pos == start {
                let token = self.cur().clone();
                self.error_at(
                    token.span,
                    codes::UNEXPECTED_TOKEN,
                    format!("unexpected {}", token.kind.describe()),
                );
                self.bump();
                continue;
            }
            self.finish_statement(&[Keyword::End]);
        }
        out
    }

    /// Scans ahead from the current position (start of a function body) to
    /// decide whether this function is closed by an explicit `end`.
    fn function_has_end(&self) -> bool {
        let mut depth = 1usize;
        let mut bracket = 0i32;
        let mut i = self.pos;
        while i < self.tokens.len() {
            let kind = &self.tokens[i].kind;
            match kind {
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => bracket += 1,
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                    bracket = (bracket - 1).max(0);
                }
                TokenKind::Eof => return false,
                _ if bracket == 0 => match kind {
                    TokenKind::Keyword(keyword)
                        if keyword.opens_block()
                            && !(i > 0
                                && matches!(self.tokens[i - 1].kind, TokenKind::Op(Op::Dot))) =>
                    {
                        depth += 1
                    }
                    TokenKind::Keyword(Keyword::End) => {
                        let is_field =
                            i > 0 && matches!(self.tokens[i - 1].kind, TokenKind::Op(Op::Dot));
                        if !is_field {
                            depth -= 1;
                            if depth == 0 {
                                return true;
                            }
                        }
                    }
                    TokenKind::Ident(text)
                        if text == "arguments"
                            && matches!(
                                self.tokens.get(i + 1).map(|t| &t.kind),
                                Some(TokenKind::Newline)
                            ) =>
                    {
                        depth += 1;
                    }
                    _ => {}
                },
                _ => {}
            }
            i += 1;
        }
        false
    }

    fn parse_arguments_block(&mut self) -> Stmt {
        let start = self.cur().span.start;
        let open = self.bump().span; // the `arguments` identifier
        // Optional `arguments (Repeating)` header.
        let mut repeating = false;
        if matches!(self.cur().kind, TokenKind::LParen) {
            self.bump();
            let mut depth = 1;
            while !self.at_eof() && depth > 0 {
                match self.cur_kind() {
                    TokenKind::LParen => depth += 1,
                    TokenKind::RParen => depth -= 1,
                    TokenKind::Ident(text) if text == "Repeating" => repeating = true,
                    _ => {}
                }
                self.bump();
            }
        }
        let mut entries: Vec<ArgEntry> = Vec::new();
        // Skip the rest of the opening line.
        self.skip_seps();
        loop {
            self.skip_seps();
            if self.at_eof() {
                break;
            }
            if self.at_kw(Keyword::End) {
                self.bump();
                let span = Span::new(start, self.prev_end());
                return Stmt::new(StmtKind::ArgumentsBlock(ArgumentsBlock { entries }), span);
            }
            // Entry: name [ (size) ] [class] [= default]
            let name = match self.cur_kind() {
                TokenKind::Ident(text) => {
                    self.bump();
                    text
                }
                TokenKind::Keyword(k)
                    if matches!(
                        k,
                        Keyword::Properties
                            | Keyword::Methods
                            | Keyword::Events
                            | Keyword::Enumeration
                    ) =>
                {
                    self.bump();
                    k.as_str().to_string()
                }
                _ => {
                    self.error_here(codes::EXPECTED, "expected an arguments entry name");
                    // Skip to the next line to recover.
                    while !self.at_eof()
                        && !matches!(self.cur().kind, TokenKind::Newline | TokenKind::Semicolon)
                    {
                        self.bump();
                    }
                    continue;
                }
            };
            // Name-value entry: `opts.Name class = default`.
            let mut field_name = None;
            if self.at_op(Op::Dot) {
                self.bump();
                if let TokenKind::Ident(part) = self.cur_kind() {
                    field_name = Some(part);
                    self.bump();
                }
            }
            // Optional size specification `(expr, ...)`.
            let mut size = Vec::new();
            if matches!(self.cur().kind, TokenKind::LParen) {
                self.bump();
                loop {
                    if self.at_eof() || matches!(self.cur().kind, TokenKind::RParen) {
                        break;
                    }
                    size.push(self.parse_expr());
                    if matches!(self.cur().kind, TokenKind::Comma) {
                        self.bump();
                        continue;
                    }
                    break;
                }
                if matches!(self.cur().kind, TokenKind::RParen) {
                    self.bump();
                } else {
                    self.error_here(
                        codes::UNCLOSED_DELIMITER,
                        "expected ')' after size specification",
                    );
                }
            }
            // Optional class name.
            let mut class = None;
            if let TokenKind::Ident(text) = self.cur_kind() {
                self.bump();
                class = Some(text);
            }
            // Optional validator list `{mustBePositive, ...}`.
            let mut validators: Vec<String> = Vec::new();
            if matches!(self.cur().kind, TokenKind::LBrace) {
                self.bump();
                loop {
                    self.skip_newlines();
                    match self.cur_kind() {
                        TokenKind::Ident(v) => {
                            validators.push(v);
                            self.bump();
                        }
                        TokenKind::RBrace => {
                            self.bump();
                            break;
                        }
                        TokenKind::Comma => {
                            self.bump();
                        }
                        TokenKind::Eof => {
                            self.error_here(
                                codes::UNCLOSED_DELIMITER,
                                "unclosed '{' in validators",
                            );
                            break;
                        }
                        _ => {
                            self.bump();
                        }
                    }
                }
            }
            // Optional default expression.
            let default = if self.at_op(Op::Assign) {
                self.bump();
                Some(self.parse_expr())
            } else {
                None
            };
            entries.push(ArgEntry {
                name,
                default,
                class,
                field: field_name,
                size,
                validators,
                repeating,
            });
            // Entry must end at a newline / semicolon / comma.
            if matches!(
                self.cur().kind,
                TokenKind::Newline | TokenKind::Semicolon | TokenKind::Comma
            ) {
                self.skip_seps();
            } else if !self.at_kw(Keyword::End) && !self.at_eof() {
                self.error_here(
                    codes::MISSING_SEPARATOR,
                    "expected newline or ';' after an arguments entry",
                );
                while !self.at_eof()
                    && !matches!(self.cur().kind, TokenKind::Newline | TokenKind::Semicolon)
                {
                    self.bump();
                }
            }
        }
        self.error_at(
            open,
            codes::MISSING_END,
            "missing 'end' for arguments block",
        );
        let span = Span::new(start, self.prev_end().max(start));
        Stmt::new(StmtKind::ArgumentsBlock(ArgumentsBlock { entries }), span)
    }

    fn parse_classdef(&mut self) -> Stmt {
        let start = self.cur().span.start;
        self.bump(); // classdef
        // Optional class attribute list `(Sealed)` / `(Abstract, ...)`.
        let mut header_words: Vec<String> = Vec::new();
        if matches!(self.cur().kind, TokenKind::LParen) {
            self.bump();
            let mut depth = 1usize;
            while !self.at_eof() && depth > 0 {
                match self.cur_kind() {
                    TokenKind::LParen => depth += 1,
                    TokenKind::RParen => depth -= 1,
                    TokenKind::Ident(text) => header_words.push(text),
                    _ => {}
                }
                self.bump();
            }
        }
        let sealed = header_words.iter().any(|w| w == "Sealed");
        let abstract_class = header_words.iter().any(|w| w == "Abstract");
        // Class name and optional "< handle" superclass marker.
        let name = match self.cur_kind() {
            TokenKind::Ident(text) => {
                self.bump();
                text
            }
            _ => {
                self.error_here(codes::EXPECTED, "expected class name after 'classdef'");
                String::new()
            }
        };
        let mut handle = false;
        let mut superclass = None;
        if self.at_op(Op::Lt) {
            self.bump();
            if let TokenKind::Ident(text) = self.cur_kind() {
                if text == "handle" {
                    handle = true;
                } else {
                    superclass = Some(text);
                }
                self.bump();
            }
            while !self.at_eof()
                && !matches!(self.cur().kind, TokenKind::Newline | TokenKind::Semicolon)
            {
                self.bump();
            }
            self.skip_seps();
        }
        let mut properties: Vec<ClassProperty> = Vec::new();
        let mut methods: Vec<FunctionDef> = Vec::new();
        let mut static_methods: Vec<String> = Vec::new();
        let mut events: Vec<String> = Vec::new();
        let mut enumeration: Vec<String> = Vec::new();
        let mut private_properties: Vec<String> = Vec::new();
        let mut private_methods: Vec<String> = Vec::new();
        let mut abstract_methods: Vec<String> = Vec::new();
        let mut protected_properties: Vec<String> = Vec::new();
        let mut protected_methods: Vec<String> = Vec::new();
        let mut constant_properties: Vec<String> = Vec::new();
        let mut get_private_properties: Vec<String> = Vec::new();
        let mut set_private_properties: Vec<String> = Vec::new();
        let mut get_protected_properties: Vec<String> = Vec::new();
        let mut set_protected_properties: Vec<String> = Vec::new();
        let mut dependent_properties: Vec<String> = Vec::new();
        // Parse blocks until matching final `end`.
        loop {
            self.skip_seps();
            if self.at_eof() {
                break;
            }
            if self.at_kw(Keyword::End) {
                self.bump();
                break;
            }
            match self.cur_kind() {
                TokenKind::Keyword(Keyword::Properties) => {
                    self.bump();
                    // Optional attribute list `properties (Access=private)`.
                    let mut private_block = false;
                    let mut protected_block = false;
                    let mut constant_block = false;
                    let (mut get_private, mut set_private) = (false, false);
                    let (mut get_protected, mut set_protected) = (false, false);
                    let mut dependent_block = false;
                    if matches!(self.cur().kind, TokenKind::LParen) {
                        self.bump();
                        let mut depth = 1;
                        let mut words: Vec<String> = Vec::new();
                        while !self.at_eof() && depth > 0 {
                            match self.cur_kind() {
                                TokenKind::LParen => depth += 1,
                                TokenKind::RParen => depth -= 1,
                                TokenKind::Ident(text) => words.push(text),
                                _ => {}
                            }
                            self.bump();
                        }
                        for pair in words.windows(2) {
                            match (pair[0].as_str(), pair[1].as_str()) {
                                ("Access", "private") => {
                                    get_private = true;
                                    set_private = true;
                                }
                                ("Access", "protected") => {
                                    get_protected = true;
                                    set_protected = true;
                                }
                                ("GetAccess", "private") => {
                                    get_private = true;
                                    get_protected = false;
                                }
                                ("GetAccess", "protected") => {
                                    get_protected = true;
                                    get_private = false;
                                }
                                ("SetAccess", "private") => {
                                    set_private = true;
                                    set_protected = false;
                                }
                                ("SetAccess", "protected") => {
                                    set_protected = true;
                                    set_private = false;
                                }
                                _ => {}
                            }
                        }
                        constant_block = words.iter().any(|w| w == "Constant");
                        private_block = get_private && set_private;
                        protected_block = get_protected && set_protected;
                        dependent_block = words.iter().any(|w| w == "Dependent");
                    }
                    self.skip_seps();
                    loop {
                        self.skip_seps();
                        if self.at_eof() {
                            break;
                        }
                        if self.at_kw(Keyword::End) {
                            self.bump();
                            break;
                        }
                        if let TokenKind::Ident(pname) = self.cur_kind() {
                            self.bump();
                            let mut prop_size: Vec<Expr> = Vec::new();
                            // Parenthesised group: either a per-property
                            // attribute list `(Access = private)` or a size
                            // validation spec `(1,1)` / `(:,3)`.
                            if matches!(self.cur().kind, TokenKind::LParen) {
                                let is_size = matches!(
                                    self.peek_kind(1),
                                    TokenKind::Number(_) | TokenKind::Op(Op::Colon)
                                );
                                self.bump();
                                if is_size {
                                    loop {
                                        self.skip_newlines();
                                        if matches!(self.cur().kind, TokenKind::RParen)
                                            || self.at_eof()
                                        {
                                            break;
                                        }
                                        prop_size.push(self.parse_expr());
                                        if matches!(self.cur().kind, TokenKind::Comma) {
                                            self.bump();
                                            continue;
                                        }
                                        break;
                                    }
                                    if matches!(self.cur().kind, TokenKind::RParen) {
                                        self.bump();
                                    } else {
                                        self.error_here(
                                            codes::UNCLOSED_DELIMITER,
                                            "expected ')' after property size",
                                        );
                                    }
                                } else {
                                    let mut depth = 1usize;
                                    while !self.at_eof() && depth > 0 {
                                        match self.cur_kind() {
                                            TokenKind::LParen => depth += 1,
                                            TokenKind::RParen => depth -= 1,
                                            _ => {}
                                        }
                                        self.bump();
                                    }
                                }
                            }
                            // Optional type annotation (`double`, `string`,
                            // `pkg.Class`): consume the type name (and dotted
                            // parts) before an optional `= default`.
                            let mut prop_class = None;
                            if let TokenKind::Ident(text) = self.cur_kind() {
                                let mut cname = text;
                                self.bump();
                                while self.at_op(Op::Dot) {
                                    self.bump();
                                    if let TokenKind::Ident(part) = self.cur_kind() {
                                        cname = format!("{cname}.{part}");
                                        self.bump();
                                    }
                                }
                                prop_class = Some(cname);
                            }
                            // Optional validator list `{mustBePositive, ...}`.
                            let mut prop_validators: Vec<String> = Vec::new();
                            if matches!(self.cur().kind, TokenKind::LBrace) {
                                self.bump();
                                let mut depth = 1usize;
                                while !self.at_eof() && depth > 0 {
                                    match self.cur_kind() {
                                        TokenKind::LBrace => {
                                            depth += 1;
                                            self.bump();
                                        }
                                        TokenKind::RBrace => {
                                            depth -= 1;
                                            self.bump();
                                        }
                                        TokenKind::Ident(v) if depth == 1 => {
                                            prop_validators.push(v);
                                            self.bump();
                                        }
                                        _ => {
                                            self.bump();
                                        }
                                    }
                                }
                            }
                            let default = if self.at_op(Op::Assign) {
                                self.bump();
                                Some(self.parse_expr())
                            } else {
                                None
                            };
                            if private_block {
                                private_properties.push(pname.clone());
                            }
                            if protected_block {
                                protected_properties.push(pname.clone());
                            }
                            if dependent_block {
                                dependent_properties.push(pname.clone());
                            }
                            if constant_block {
                                constant_properties.push(pname.clone());
                            }
                            if get_private {
                                get_private_properties.push(pname.clone());
                            }
                            if set_private {
                                set_private_properties.push(pname.clone());
                            }
                            if get_protected {
                                get_protected_properties.push(pname.clone());
                            }
                            if set_protected {
                                set_protected_properties.push(pname.clone());
                            }
                            properties.push(ClassProperty {
                                name: pname,
                                default,
                                size: prop_size,
                                class: prop_class,
                                validators: prop_validators,
                            });
                        } else {
                            self.bump();
                        }
                        if matches!(
                            self.cur().kind,
                            TokenKind::Newline | TokenKind::Semicolon | TokenKind::Comma
                        ) {
                            self.skip_seps();
                        }
                    }
                }
                TokenKind::Keyword(Keyword::Events) => {
                    // `events` block: collect event names; attributes skipped.
                    self.bump();
                    self.skip_seps();
                    let mut depth = 1usize;
                    while !self.at_eof() && depth > 0 {
                        match self.cur_kind() {
                            TokenKind::Keyword(Keyword::End) => {
                                let is_field = self.pos > 0
                                    && matches!(
                                        self.tokens[self.pos - 1].kind,
                                        TokenKind::Op(Op::Dot)
                                    );
                                self.bump();
                                if !is_field {
                                    depth -= 1;
                                }
                            }
                            TokenKind::Ident(name) if depth == 1 => {
                                events.push(name);
                                self.bump();
                            }
                            TokenKind::Keyword(k) if k.opens_block() => {
                                depth += 1;
                                self.bump();
                            }
                            _ => {
                                self.bump();
                            }
                        }
                    }
                }
                TokenKind::Keyword(Keyword::Enumeration) => {
                    // `enumeration` block: collect member names.
                    self.bump();
                    self.skip_seps();
                    let mut depth = 1usize;
                    while !self.at_eof() && depth > 0 {
                        match self.cur_kind() {
                            TokenKind::Keyword(Keyword::End) => {
                                let is_field = self.pos > 0
                                    && matches!(
                                        self.tokens[self.pos - 1].kind,
                                        TokenKind::Op(Op::Dot)
                                    );
                                self.bump();
                                if !is_field {
                                    depth -= 1;
                                }
                            }
                            TokenKind::Ident(name) if depth == 1 => {
                                if !enumeration.contains(&name) {
                                    enumeration.push(name);
                                }
                                self.bump();
                            }
                            TokenKind::Keyword(k) if k.opens_block() => {
                                depth += 1;
                                self.bump();
                            }
                            _ => {
                                self.bump();
                            }
                        }
                    }
                }
                TokenKind::Keyword(Keyword::Methods) => {
                    self.bump();
                    // Optional attribute list `methods (Static, Access=...)`.
                    let mut static_block = false;
                    let mut private_block = false;
                    let mut protected_block = false;
                    let mut abstract_block = false;
                    if matches!(self.cur().kind, TokenKind::LParen) {
                        self.bump();
                        let mut depth = 1;
                        let mut words: Vec<String> = Vec::new();
                        while !self.at_eof() && depth > 0 {
                            match self.cur_kind() {
                                TokenKind::LParen => depth += 1,
                                TokenKind::RParen => depth -= 1,
                                TokenKind::Ident(text) => words.push(text),
                                _ => {}
                            }
                            self.bump();
                        }
                        static_block = words.iter().any(|w| w == "Static");
                        abstract_block = words.iter().any(|w| w == "Abstract");
                        private_block = words.join(",").contains("private");
                        protected_block = words.join(",").contains("protected");
                    }
                    self.skip_seps();
                    loop {
                        self.skip_seps();
                        if self.at_eof() {
                            break;
                        }
                        if self.at_kw(Keyword::End) {
                            self.bump();
                            break;
                        }
                        if self.at_kw(Keyword::Function) {
                            let parsed = self.parse_function();
                            if let StmtKind::Function(def) = parsed.kind {
                                if abstract_block {
                                    if !abstract_methods.contains(&def.name) {
                                        abstract_methods.push(def.name.clone());
                                    }
                                } else {
                                    if static_block {
                                        static_methods.push(def.name.clone());
                                    }
                                    if private_block {
                                        private_methods.push(def.name.clone());
                                    }
                                    if protected_block {
                                        protected_methods.push(def.name.clone());
                                    }
                                    methods.push(def);
                                }
                            }
                        } else if abstract_block {
                            // Signature-only abstract method: `area(obj);`
                            if let TokenKind::Ident(mname) = self.cur_kind() {
                                if matches!(self.peek_kind(1), TokenKind::LParen) {
                                    if !abstract_methods.contains(&mname) {
                                        abstract_methods.push(mname.clone());
                                    }
                                    self.bump();
                                    if matches!(self.cur().kind, TokenKind::LParen) {
                                        self.bump();
                                        let mut depth = 1usize;
                                        while !self.at_eof() && depth > 0 {
                                            match self.cur_kind() {
                                                TokenKind::LParen => depth += 1,
                                                TokenKind::RParen => depth -= 1,
                                                _ => {}
                                            }
                                            self.bump();
                                        }
                                    }
                                    // Consume trailing ';' or newline separator.
                                    if matches!(
                                        self.cur().kind,
                                        TokenKind::Semicolon | TokenKind::Newline
                                    ) {
                                        self.skip_seps();
                                    }
                                    continue;
                                }
                            }
                            self.bump();
                        } else {
                            self.bump();
                        }
                    }
                }
                _ => {
                    self.bump();
                }
            }
        }
        let span = Span::new(start, self.prev_end());
        Stmt::new(
            StmtKind::Classdef(Box::new(ClassDef {
                name,
                properties,
                methods,
                handle,
                superclass,
                static_methods,
                events,
                enumeration,
                private_properties,
                private_methods,
                protected_properties,
                protected_methods,
                constant_properties,
                get_private_properties,
                set_private_properties,
                get_protected_properties,
                set_protected_properties,
                dependent_properties,
                sealed,
                abstract_class,
                abstract_methods,
            })),
            span,
        )
    }

    // ------------------------------------------------------------------
    // Expressions
    // ------------------------------------------------------------------

    fn parse_expr(&mut self) -> Expr {
        self.parse_expr_bp(0)
    }

    fn parse_expr_bp(&mut self, min_bp: u8) -> Expr {
        let mut lhs = self.parse_prefix();
        loop {
            match self.cur_kind() {
                TokenKind::LParen => {
                    lhs = self.parse_index(lhs, false);
                    continue;
                }
                TokenKind::LBrace => {
                    if self.cur().space_before && !self.matrix_stack.is_empty() {
                        break;
                    }
                    lhs = self.parse_index(lhs, true);
                    continue;
                }
                TokenKind::Op(Op::Transpose) => {
                    let tok = self.bump();
                    let span = lhs.span.join(tok.span);
                    lhs = Expr::new(
                        ExprKind::Transpose {
                            non_conjugating: false,
                            expr: Box::new(lhs),
                        },
                        span,
                    );
                    continue;
                }
                TokenKind::Op(Op::DotTranspose) => {
                    let tok = self.bump();
                    let span = lhs.span.join(tok.span);
                    lhs = Expr::new(
                        ExprKind::Transpose {
                            non_conjugating: true,
                            expr: Box::new(lhs),
                        },
                        span,
                    );
                    continue;
                }
                TokenKind::Op(Op::Dot) => {
                    let dot = self.bump();
                    match self.cur_kind() {
                        TokenKind::LParen => {
                            self.bump();
                            self.paren_depth += 1;
                            self.skip_newlines();
                            let name = self.parse_expr();
                            self.skip_newlines();
                            self.paren_depth -= 1;
                            if matches!(self.cur().kind, TokenKind::RParen) {
                                self.bump();
                            } else {
                                self.error_here(codes::UNCLOSED_DELIMITER, "expected ')'");
                            }
                            let span = Span::new(lhs.span.start, self.prev_end());
                            lhs = Expr::new(
                                ExprKind::DynField {
                                    target: Box::new(lhs),
                                    name: Box::new(name),
                                },
                                span,
                            );
                        }
                        TokenKind::Ident(name) => {
                            let token = self.bump();
                            let span = Span::new(lhs.span.start, token.span.end);
                            lhs = Expr::new(
                                ExprKind::Field {
                                    target: Box::new(lhs),
                                    name,
                                },
                                span,
                            );
                        }
                        TokenKind::Keyword(keyword) => {
                            let token = self.bump();
                            let span = Span::new(lhs.span.start, token.span.end);
                            lhs = Expr::new(
                                ExprKind::Field {
                                    target: Box::new(lhs),
                                    name: keyword.as_str().to_string(),
                                },
                                span,
                            );
                        }
                        _ => {
                            self.error_at(
                                dot.span,
                                codes::EXPECTED,
                                "expected field name after '.'",
                            );
                            break;
                        }
                    }
                    continue;
                }
                _ => {}
            }

            // Superclass constructor call: `obj@Parent(args)`.
            if matches!(self.cur().kind, TokenKind::Op(Op::At)) {
                if let ExprKind::Ident(var) = &lhs.kind {
                    let var = var.clone();
                    self.bump(); // @
                    let class = match self.cur_kind() {
                        TokenKind::Ident(text) => {
                            self.bump();
                            text
                        }
                        _ => {
                            self.error_here(codes::EXPECTED, "expected superclass name after '@'");
                            break;
                        }
                    };
                    let mut args = Vec::new();
                    if matches!(self.cur().kind, TokenKind::LParen) {
                        self.bump();
                        loop {
                            self.skip_newlines();
                            if matches!(self.cur().kind, TokenKind::RParen) || self.at_eof() {
                                break;
                            }
                            args.push(self.parse_expr());
                            if matches!(self.cur().kind, TokenKind::Comma) {
                                self.bump();
                                continue;
                            }
                            break;
                        }
                        if matches!(self.cur().kind, TokenKind::RParen) {
                            self.bump();
                        } else {
                            self.error_here(
                                codes::UNCLOSED_DELIMITER,
                                "expected ')' after superclass arguments",
                            );
                        }
                    }
                    let span = Span::new(lhs.span.start, self.prev_end());
                    lhs = Expr::new(ExprKind::SuperCall { var, class, args }, span);
                    continue;
                }
                break;
            }
            let op = match self.cur().kind {
                TokenKind::Op(op) => op,
                _ => break,
            };
            let Some((lbp, rbp)) = binding_power(op) else {
                break;
            };
            if lbp < min_bp {
                break;
            }
            if self.matrix_break_sign(op) {
                break;
            }
            self.bump();
            if op == Op::Colon {
                // `a:b:c` is a three-operand colon, not `(a:b):c`.
                let b = self.parse_expr_bp(rbp);
                if self.at_op(Op::Colon) {
                    self.bump();
                    let c = self.parse_expr_bp(rbp);
                    let span = lhs.span.join(c.span);
                    lhs = Expr::new(
                        ExprKind::Colon3 {
                            start: Box::new(lhs),
                            step: Box::new(b),
                            stop: Box::new(c),
                        },
                        span,
                    );
                    continue;
                }
                let span = lhs.span.join(b.span);
                lhs = Expr::new(
                    ExprKind::Binary {
                        op,
                        lhs: Box::new(lhs),
                        rhs: Box::new(b),
                    },
                    span,
                );
                continue;
            }
            let rhs = self.parse_expr_bp(rbp);
            let span = lhs.span.join(rhs.span);
            lhs = Expr::new(
                ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            );
        }
        lhs
    }

    fn matrix_break_sign(&self, op: Op) -> bool {
        if !matches!(op, Op::Plus | Op::Minus) {
            return false;
        }
        let Some(&base) = self.matrix_stack.last() else {
            return false;
        };
        if self.paren_depth != base {
            return false;
        }
        let cur = self.cur();
        if !cur.space_before {
            return false;
        }
        match self.tokens.get(self.pos + 1) {
            Some(next) => !next.space_before && !matches!(next.kind, TokenKind::Eof),
            None => false,
        }
    }

    fn parse_prefix(&mut self) -> Expr {
        let token = self.cur().clone();
        match &token.kind {
            TokenKind::Number(number) => {
                self.bump();
                Expr::new(ExprKind::Number(number.clone()), token.span)
            }
            TokenKind::String(text) => {
                self.bump();
                Expr::new(ExprKind::String(text.clone()), token.span)
            }
            TokenKind::DqString(text) => {
                self.bump();
                Expr::new(ExprKind::DqString(text.clone()), token.span)
            }
            TokenKind::Ident(name) => {
                self.bump();
                Expr::new(ExprKind::Ident(name.clone()), token.span)
            }
            TokenKind::Keyword(Keyword::End) if self.in_index() => {
                self.bump();
                Expr::new(ExprKind::End, token.span)
            }
            TokenKind::Keyword(keyword)
                if matches!(
                    keyword,
                    Keyword::Properties | Keyword::Methods | Keyword::Events | Keyword::Enumeration
                ) =>
            {
                self.bump();
                Expr::new(ExprKind::Ident(keyword.as_str().to_string()), token.span)
            }
            TokenKind::LParen => {
                self.bump();
                self.paren_depth += 1;
                self.skip_newlines();
                let inner = self.parse_expr();
                self.skip_newlines();
                self.paren_depth -= 1;
                if matches!(self.cur().kind, TokenKind::RParen) {
                    self.bump();
                } else {
                    self.error_here(codes::UNCLOSED_DELIMITER, "expected ')'");
                }
                let span = Span::new(token.span.start, self.prev_end());
                Expr::new(inner.kind, span)
            }
            TokenKind::LBracket => self.parse_matrix(false),
            TokenKind::LBrace => self.parse_matrix(true),
            TokenKind::Op(Op::Plus | Op::Minus) => {
                let op = match token.kind {
                    TokenKind::Op(Op::Plus) => Op::Plus,
                    _ => Op::Minus,
                };
                self.bump();
                let operand = self.parse_expr_bp(9);
                let span = token.span.join(operand.span);
                Expr::new(
                    ExprKind::Unary {
                        op,
                        expr: Box::new(operand),
                    },
                    span,
                )
            }
            TokenKind::Op(Op::Not) => {
                if self.is_placeholder_tilde() {
                    self.bump();
                    Expr::new(ExprKind::Placeholder, token.span)
                } else {
                    self.bump();
                    let operand = self.parse_expr_bp(9);
                    let span = token.span.join(operand.span);
                    Expr::new(
                        ExprKind::Unary {
                            op: Op::Not,
                            expr: Box::new(operand),
                        },
                        span,
                    )
                }
            }
            TokenKind::Op(Op::At) => self.parse_at_expr(),
            TokenKind::Op(Op::Colon) => {
                self.bump();
                Expr::new(ExprKind::Colon, token.span)
            }
            _ => {
                self.error_at(
                    token.span,
                    codes::UNEXPECTED_TOKEN,
                    format!("unexpected {} in expression", token.kind.describe()),
                );
                if !matches!(
                    token.kind,
                    TokenKind::Eof
                        | TokenKind::Newline
                        | TokenKind::Comma
                        | TokenKind::Semicolon
                        | TokenKind::RParen
                        | TokenKind::RBracket
                        | TokenKind::RBrace
                        | TokenKind::Keyword(
                            Keyword::End
                                | Keyword::Else
                                | Keyword::Elseif
                                | Keyword::Case
                                | Keyword::Otherwise
                                | Keyword::Catch
                        )
                ) {
                    self.bump();
                }
                Expr::new(ExprKind::Error, token.span)
            }
        }
    }

    /// `end` is an expression only inside index parentheses/braces.
    fn in_index(&self) -> bool {
        self.paren_depth > 0
    }

    fn is_placeholder_tilde(&self) -> bool {
        matches!(
            self.peek_kind(1),
            TokenKind::Comma | TokenKind::RBracket | TokenKind::RBrace | TokenKind::RParen
        )
    }

    fn parse_at_expr(&mut self) -> Expr {
        let at = self.bump(); // @
        if matches!(self.cur().kind, TokenKind::LParen) {
            self.bump();
            self.paren_depth += 1;
            let mut params = Vec::new();
            loop {
                self.skip_newlines();
                match self.cur_kind() {
                    TokenKind::RParen => {
                        self.bump();
                        break;
                    }
                    TokenKind::Ident(text) => {
                        params.push(text);
                        self.bump();
                    }
                    TokenKind::Op(Op::Not) => {
                        params.push("~".into());
                        self.bump();
                    }
                    TokenKind::Comma => {
                        self.bump();
                    }
                    TokenKind::Eof => {
                        self.error_here(
                            codes::UNCLOSED_DELIMITER,
                            "unclosed '(' in anonymous function parameters",
                        );
                        break;
                    }
                    other => {
                        self.error_here(
                            codes::EXPECTED,
                            format!(
                                "unexpected {} in anonymous function parameters",
                                other.describe()
                            ),
                        );
                        self.bump();
                    }
                }
            }
            self.paren_depth -= 1;
            let body = self.parse_expr();
            let span = at.span.join(body.span);
            let text = self
                .source
                .get(at.span.start..body.span.end)
                .unwrap_or("")
                .trim()
                .to_string();
            Expr::new(
                ExprKind::AnonFunc {
                    params,
                    body: Box::new(body),
                    text,
                },
                span,
            )
        } else {
            let mut name = String::new();
            match self.cur_kind() {
                TokenKind::Ident(text) => {
                    name.push_str(&text);
                    self.bump();
                }
                _ => self.error_here(codes::EXPECTED, "expected function name after '@'"),
            }
            while self.at_op(Op::Dot) {
                self.bump();
                match self.cur_kind() {
                    TokenKind::Ident(text) => {
                        name.push('.');
                        name.push_str(&text);
                        self.bump();
                    }
                    _ => {
                        self.error_here(codes::EXPECTED, "expected name after '.'");
                        break;
                    }
                }
            }
            let span = Span::new(at.span.start, self.prev_end());
            Expr::new(ExprKind::FunctionHandle { name }, span)
        }
    }

    fn parse_index(&mut self, target: Expr, brace: bool) -> Expr {
        self.bump(); // ( or {
        self.paren_depth += 1;
        let mut args = Vec::new();
        self.skip_newlines();
        let empty = if brace {
            matches!(self.cur().kind, TokenKind::RBrace)
        } else {
            matches!(self.cur().kind, TokenKind::RParen)
        };
        if !empty {
            loop {
                self.skip_newlines();
                let start = self.pos;
                let arg = self.parse_index_arg();
                args.push(arg);
                self.skip_newlines();
                if matches!(self.cur().kind, TokenKind::Comma) {
                    self.bump();
                    self.skip_newlines();
                    if self.pos == start {
                        break;
                    }
                    let is_close = if brace {
                        matches!(self.cur().kind, TokenKind::RBrace)
                    } else {
                        matches!(self.cur().kind, TokenKind::RParen)
                    };
                    if is_close {
                        break;
                    }
                    continue;
                }
                break;
            }
        }
        self.paren_depth -= 1;
        let closed = if brace {
            matches!(self.cur().kind, TokenKind::RBrace)
        } else {
            matches!(self.cur().kind, TokenKind::RParen)
        };
        if closed {
            self.bump();
        } else {
            self.error_here(
                codes::UNCLOSED_DELIMITER,
                if brace {
                    "expected '}'"
                } else {
                    "expected ')'"
                },
            );
        }
        let span = Span::new(target.span.start, self.prev_end());
        Expr::new(
            ExprKind::Index {
                target: Box::new(target),
                args,
                brace,
            },
            span,
        )
    }

    fn parse_index_arg(&mut self) -> Expr {
        if self.at_op(Op::Colon)
            && matches!(
                self.peek_kind(1),
                TokenKind::Comma | TokenKind::RParen | TokenKind::RBrace | TokenKind::Newline
            )
        {
            let token = self.bump();
            return Expr::new(ExprKind::Colon, token.span);
        }
        self.parse_expr()
    }

    fn parse_matrix(&mut self, brace: bool) -> Expr {
        let open = self.bump(); // [ or {
        let start = open.span.start;
        self.matrix_stack.push(self.paren_depth);
        let mut rows: Vec<Vec<Expr>> = Vec::new();
        let mut row: Vec<Expr> = Vec::new();
        loop {
            match &self.cur().kind {
                TokenKind::Newline | TokenKind::Semicolon => {
                    self.bump();
                    if !row.is_empty() {
                        rows.push(std::mem::take(&mut row));
                    }
                    continue;
                }
                TokenKind::Comma => {
                    self.bump();
                    continue;
                }
                TokenKind::Eof => {
                    self.error_at(
                        open.span,
                        codes::UNCLOSED_DELIMITER,
                        if brace {
                            "unclosed '{'"
                        } else {
                            "unclosed '['"
                        },
                    );
                    break;
                }
                TokenKind::RBrace if brace => {
                    self.bump();
                    break;
                }
                TokenKind::RBracket if !brace => {
                    self.bump();
                    break;
                }
                _ => {}
            }
            let before = self.pos;
            let element = self.parse_expr();
            row.push(element);
            if self.pos == before {
                let token = self.bump();
                self.error_at(
                    token.span,
                    codes::UNEXPECTED_TOKEN,
                    format!("unexpected {} in matrix literal", token.kind.describe()),
                );
            }
        }
        if !row.is_empty() {
            rows.push(row);
        }
        self.matrix_stack.pop();
        let span = Span::new(start, self.prev_end());
        Expr::new(ExprKind::Matrix { rows, brace }, span)
    }
}

fn binding_power(op: Op) -> Option<(u8, u8)> {
    Some(match op {
        Op::ShortOr => (1, 2),
        Op::ShortAnd => (2, 3),
        Op::Or => (3, 4),
        Op::And => (4, 5),
        Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge => (5, 6),
        Op::Colon => (6, 7),
        Op::Plus | Op::Minus => (7, 8),
        Op::Star | Op::Slash | Op::Backslash | Op::DotStar | Op::DotSlash | Op::DotBackslash => {
            (8, 9)
        }
        // Left-associative in MATLAB/Octave: `2^3^2` is `(2^3)^2 == 64`.
        Op::Caret | Op::DotCaret => (10, 11),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_ok(source: &str) -> Program {
        let result = parse(source);
        assert!(
            result.ast_ok(),
            "unexpected diagnostics for {source:?}: {:?}",
            result.diagnostics
        );
        result.program
    }

    fn parse_err(source: &str) -> Vec<Diagnostic> {
        parse(source).diagnostics
    }

    #[test]
    fn parses_assignment_and_semicolons() {
        let program = parse_ok("x = 1 + 2*3;\ny = x'\nz = y\n");
        assert_eq!(program.body.len(), 3);
        assert!(program.body[0].suppressed);
        assert!(!program.body[1].suppressed);
        assert!(!program.body[2].suppressed);
    }

    #[test]
    fn parses_power_and_unary_precedence() {
        let program = parse_ok("x = -2^2;");
        let StmtKind::Assign { value, .. } = &program.body[0].kind else {
            panic!("expected assignment");
        };
        let ExprKind::Unary { op, expr } = &value.kind else {
            panic!("expected unary, got {:?}", value.kind);
        };
        assert_eq!(*op, Op::Minus);
        assert!(matches!(expr.kind, ExprKind::Binary { op: Op::Caret, .. }));
    }

    #[test]
    fn parses_control_flow() {
        let program = parse_ok(
            "if x > 0\n  y = 1;\nelseif x < 0\n  y = -1;\nelse\n  y = 0;\nend\nfor k = 1:10\n  s = s + k;\nend\nwhile s > 0\n  s = s - 1;\nend\nswitch y\n  case 1\n    z = 1;\n  case {2, 3}\n    z = 2;\n  otherwise\n    z = 0;\nend\n",
        );
        assert_eq!(program.body.len(), 4);
        assert!(matches!(program.body[0].kind, StmtKind::If { .. }));
        assert!(matches!(program.body[1].kind, StmtKind::For { .. }));
        assert!(matches!(program.body[2].kind, StmtKind::While { .. }));
        assert!(matches!(program.body[3].kind, StmtKind::Switch { .. }));
    }

    #[test]
    fn parses_function_with_outputs_and_arguments_block() {
        let program = parse_ok(
            "function [a, b] = f(x, y)\narguments\n  x double\n  y double\nend\na = x + y;\nb = x - y;\nend\n",
        );
        let StmtKind::Function(func) = &program.body[0].kind else {
            panic!("expected function");
        };
        assert_eq!(func.name, "f");
        assert_eq!(func.outputs, vec!["a", "b"]);
        assert_eq!(func.params, vec!["x", "y"]);
        assert!(
            matches!(&func.body[0].kind, StmtKind::ArgumentsBlock(block) if block.entries.len() == 2)
        );
    }

    #[test]
    fn parses_function_without_end_followed_by_local_function() {
        let program = parse_ok("function y = f(x)\ny = x + 1;\nfunction z = g(x)\nz = x * 2;\n");
        assert_eq!(program.body.len(), 2);
        assert!(matches!(program.body[0].kind, StmtKind::Function(_)));
        assert!(matches!(program.body[1].kind, StmtKind::Function(_)));
    }

    #[test]
    fn matrix_whitespace_disambiguation() {
        let program = parse_ok("a = [1 -2];\nb = [1 - 2];\nc = [a' b];");
        let targets: Vec<&Expr> = program
            .body
            .iter()
            .map(|s| match &s.kind {
                StmtKind::Assign { value, .. } => value,
                _ => panic!("expected assignment"),
            })
            .collect();
        let ExprKind::Matrix { rows, .. } = &targets[0].kind else {
            panic!()
        };
        assert_eq!(rows[0].len(), 2);
        let ExprKind::Matrix { rows, .. } = &targets[1].kind else {
            panic!()
        };
        assert_eq!(rows[0].len(), 1);
        let ExprKind::Matrix { rows, .. } = &targets[2].kind else {
            panic!()
        };
        assert_eq!(rows[0].len(), 2);
        assert!(matches!(rows[0][0].kind, ExprKind::Transpose { .. }));
    }

    #[test]
    fn indexing_end_colon_and_cells() {
        let program =
            parse_ok("a = A(1, end);\nb = A(:, 2);\nc = A{1, :};\nd = s.f(2).g;\ne = s.(name);\n");
        assert_eq!(program.body.len(), 5);
    }

    #[test]
    fn three_operand_colon_is_one_node() {
        let program = parse_ok("x = 1:2:9;\ny = 1:5;\n");
        for stmt in &program.body {
            let StmtKind::Assign { value, .. } = &stmt.kind else {
                panic!()
            };
            match &value.kind {
                ExprKind::Colon3 { .. } => {}
                ExprKind::Binary { op: Op::Colon, .. } => {}
                other => panic!("unexpected {other:?}"),
            }
        }
    }

    #[test]
    fn anonymous_and_named_function_handles() {
        let program = parse_ok("f = @(x, y) x + y;\ng = @sin;\nh = @pkg.fn;");
        assert_eq!(program.body.len(), 3);
    }

    #[test]
    fn command_syntax_is_recognised() {
        let program = parse_ok("format long\nhold on\n");
        assert_eq!(program.body.len(), 2);
        let StmtKind::Command { name, args } = &program.body[0].kind else {
            panic!("expected command");
        };
        assert_eq!(name, "format");
        assert_eq!(args, &vec!["long".to_string()]);
    }

    #[test]
    fn multi_assignment_and_placeholder() {
        let program = parse_ok("[a, b] = deal(1, 2);\n[~, idx] = sort(v);");
        assert_eq!(program.body.len(), 2);
        let StmtKind::Assign { targets, .. } = &program.body[1].kind else {
            panic!();
        };
        assert_eq!(targets.len(), 2);
        assert!(matches!(targets[0].kind, ExprKind::Placeholder));
    }

    #[test]
    fn try_catch_variants() {
        parse_ok("try\n  x = 1;\ncatch ME\n  y = 2;\nend\n");
        parse_ok("try, x = 1; catch, y = 2; end\n");
    }

    #[test]
    fn reports_missing_end_and_recovers() {
        let diagnostics = parse_err("if x\n  y = 1;\n");
        assert!(diagnostics.iter().any(|d| d.code == codes::MISSING_END));
    }

    #[test]
    fn reports_multiple_errors_in_one_file() {
        let diagnostics = parse_err("x = ;\ny = +;\nz = 1\n");
        assert!(diagnostics.len() >= 2, "diagnostics: {diagnostics:?}");
    }

    #[test]
    fn rejects_hash_comments() {
        let diagnostics = parse_err("# nope\nx = 1;\n");
        assert!(diagnostics.iter().any(|d| d.code == codes::INVALID_CHAR));
    }

    #[test]
    fn classdef_is_kept_opaque_without_diagnostics() {
        let program = parse_ok(
            "classdef Point\n  properties\n    x\n  end\n  methods\n    function obj = Point(x)\n      obj.x = x;\n    end\n  end\nend\n",
        );
        assert!(matches!(&program.body[0].kind, StmtKind::Classdef(_)));
    }

    #[test]
    fn dotted_keyword_fields_and_catchless_try() {
        let source = "function s = f(x)\n  try\n    s.function = func2str(x);\n  end\nend\n";
        let result = parse(source);
        assert!(result.ast_ok(), "diagnostics: {:?}", result.diagnostics);
        let source = "try\n  x = 1;\nend\n";
        let result = parse(source);
        assert!(result.ast_ok(), "diagnostics: {:?}", result.diagnostics);
    }

    #[test]
    fn robust_against_garbage() {
        let garbage = [
            "))((",
            "end end end",
            "[1, 2",
            "function",
            "if",
            "a = {",
            "@",
            "1 +",
            "%%",
        ];
        for source in garbage {
            let _ = parse(source);
        }
    }
}
