//! Abstract syntax tree for `.m` source produced by the M1 parser.

use crate::token::{NumberLit, Op, Span};

/// A whole `.m` file: script statements and/or function definitions.
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    /// Top-level items in source order.
    pub body: Vec<Stmt>,
    /// Byte range of the whole source.
    pub span: Span,
}

/// A statement or definition.
#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    /// Statement payload.
    pub kind: StmtKind,
    /// Byte range in the source.
    pub span: Span,
    /// True when the statement was terminated by `;` (output suppressed).
    pub suppressed: bool,
}

impl Stmt {
    /// Creates a statement with output suppression off.
    pub fn new(kind: StmtKind, span: Span) -> Self {
        Self {
            kind,
            span,
            suppressed: false,
        }
    }
}

/// Statement variants.
#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    /// `lhs = rhs` (single target or `[a, b] = rhs`).
    Assign {
        /// Assignment targets, in order. A single-target assignment has one entry.
        targets: Vec<Expr>,
        /// Right-hand side expression.
        value: Expr,
    },
    /// Expression evaluated for its value or side effects (`ans`).
    Expr(Expr),
    /// Command syntax such as `format long` or `hold on`.
    Command {
        /// Command name.
        name: String,
        /// Space-separated argument words.
        args: Vec<String>,
    },
    /// `if` / `elseif` / `else` chain.
    If {
        /// `(condition, body)` pairs; the first is the `if` branch.
        branches: Vec<(Expr, Vec<Stmt>)>,
        /// Optional `else` body.
        else_body: Option<Vec<Stmt>>,
    },
    /// `for` loop (`parfor` sets `parfor`).
    For {
        /// Loop variable name.
        var: String,
        /// Iterated expression.
        iter: Expr,
        /// Loop body.
        body: Vec<Stmt>,
        /// True when written as `parfor`.
        parfor: bool,
    },
    /// `while` loop.
    While {
        /// Condition expression.
        cond: Expr,
        /// Loop body.
        body: Vec<Stmt>,
    },
    /// `switch` statement.
    Switch {
        /// Switched expression.
        expr: Expr,
        /// `(case expression, body)` pairs.
        cases: Vec<(Expr, Vec<Stmt>)>,
        /// Optional `otherwise` body.
        otherwise: Option<Vec<Stmt>>,
    },
    /// `try` / `catch`.
    Try {
        /// Protected body.
        body: Vec<Stmt>,
        /// Optional exception variable name.
        catch_var: Option<String>,
        /// Catch handler body.
        catch_body: Vec<Stmt>,
    },
    /// `break`.
    Break,
    /// `continue`.
    Continue,
    /// `return`.
    Return,
    /// `global a b c`.
    Global {
        /// Declared global names.
        names: Vec<String>,
    },
    /// `persistent a b c`.
    Persistent {
        /// Declared persistent names.
        names: Vec<String>,
    },
    /// Function definition.
    Function(FunctionDef),
    /// `arguments` block: positional parameter defaults and class checks.
    ArgumentsBlock(ArgumentsBlock),
    /// `classdef` block (value class subset, M6).
    Classdef(Box<ClassDef>),
}

/// One property declaration in a classdef `properties` block.
#[derive(Debug, Clone, PartialEq)]
pub struct ClassProperty {
    /// Property name.
    pub name: String,
    /// Optional default-value expression.
    pub default: Option<Expr>,
    /// Optional size specification expressions `(m, n)`.
    pub size: Vec<Expr>,
    /// Optional class name (e.g. `double`).
    pub class: Option<String>,
    /// Validator function names from `{mustBePositive, ...}`.
    pub validators: Vec<String>,
}

/// A parsed `classdef` definition (value class subset).
#[derive(Debug, Clone, PartialEq)]
pub struct ClassDef {
    /// Class name.
    pub name: String,
    /// Property declarations in order.
    pub properties: Vec<ClassProperty>,
    /// Methods (constructors and ordinary methods).
    pub methods: Vec<FunctionDef>,
    /// True for handle classes (`< handle`).
    pub handle: bool,
    /// Names of methods declared inside `methods (Static)` blocks.
    pub static_methods: Vec<String>,
    /// Event names declared in `events` blocks.
    pub events: Vec<String>,
    /// Enumeration member names declared in `enumeration` blocks.
    pub enumeration: Vec<String>,
    /// Property names declared in `properties (Access = private)` blocks.
    pub private_properties: Vec<String>,
    /// Method names declared in `methods (Access = private)` blocks.
    pub private_methods: Vec<String>,
    /// Property names declared in `properties (Access = protected)` blocks.
    pub protected_properties: Vec<String>,
    /// Method names declared in `methods (Access = protected)` blocks.
    pub protected_methods: Vec<String>,
    /// Property names declared in `properties (Constant)` blocks.
    pub constant_properties: Vec<String>,
    /// `Dependent` properties (accessors `get.Name` / `set.Name`).
    pub dependent_properties: Vec<String>,
    /// Properties with `GetAccess = private` / `SetAccess = private`.
    /// Properties with `GetAccess = private`.
    pub get_private_properties: Vec<String>,
    /// Properties with `SetAccess = private`.
    pub set_private_properties: Vec<String>,
    /// Properties with `GetAccess = protected`.
    pub get_protected_properties: Vec<String>,
    /// Properties with `SetAccess = protected`.
    pub set_protected_properties: Vec<String>,
    /// Optional superclass name (single inheritance).
    pub superclass: Option<String>,
    /// True when declared `classdef (Sealed) ...`.
    pub sealed: bool,
    /// True when declared `classdef (Abstract) ...`.
    pub abstract_class: bool,
    /// Method names declared `methods (Abstract)` (unimplemented).
    pub abstract_methods: Vec<String>,
}

/// One entry of an `arguments` block.
#[derive(Debug, Clone, PartialEq)]
pub struct ArgEntry {
    /// Parameter name.
    pub name: String,
    /// Optional default-value expression.
    pub default: Option<Expr>,
    /// Optional class name (`double`, `char`, `numeric`, ...).
    pub class: Option<String>,
    /// For name-value entries: `opts.Name` maps to a struct field.
    pub field: Option<String>,
    /// Optional size validator expressions from `name (expr, ...)`.
    pub size: Vec<Expr>,
    /// Validator function names from `{mustBePositive, mustBeInteger}`.
    pub validators: Vec<String>,
    /// True in an `arguments (Repeating)` block.
    pub repeating: bool,
}

/// Parsed `arguments` block (positional parameters; name-value structs are
/// recognised and skipped for now).
#[derive(Debug, Clone, PartialEq)]
pub struct ArgumentsBlock {
    /// Entries in declaration order.
    pub entries: Vec<ArgEntry>,
}

/// Function definition (`function ... end`, or implicit end at EOF / next `function`).
#[derive(Debug, Clone, PartialEq)]
pub struct FunctionDef {
    /// Function name (may include a `pkg.` prefix).
    pub name: String,
    /// Output names; `~` placeholders appear as `~`.
    pub outputs: Vec<String>,
    /// Parameter names; `~` placeholders appear as `~`.
    pub params: Vec<String>,
    /// Optional default-value expressions for parameters (Octave `f(x=1)`).
    pub param_defaults: Vec<Option<Expr>>,
    /// Function body statements.
    pub body: Vec<Stmt>,
}

/// An expression with its source span.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    /// Expression payload.
    pub kind: ExprKind,
    /// Byte range in the source.
    pub span: Span,
}

/// Expression variants.
#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    /// Numeric literal.
    Number(NumberLit),
    /// Character literal (decoded contents).
    String(String),
    /// Double-quoted string literal (decoded contents).
    DqString(String),
    /// Identifier reference.
    Ident(String),
    /// `end` used inside an index expression.
    End,
    /// Bare `:` index placeholder.
    Colon,
    /// Three-operand colon `a:b:c`.
    Colon3 {
        /// Start value.
        start: Box<Expr>,
        /// Step value.
        step: Box<Expr>,
        /// Stop value.
        stop: Box<Expr>,
    },
    /// `~` placeholder in an assignment target list.
    Placeholder,
    /// Binary operator application.
    Binary {
        /// Operator.
        op: Op,
        /// Left operand.
        lhs: Box<Expr>,
        /// Right operand.
        rhs: Box<Expr>,
    },
    /// Prefix unary operator.
    Unary {
        /// Operator (`-`, `+`, `~`).
        op: Op,
        /// Operand.
        expr: Box<Expr>,
    },
    /// Postfix transpose.
    Transpose {
        /// `true` for `.'`, `false` for `'`.
        non_conjugating: bool,
        /// Operand.
        expr: Box<Expr>,
    },
    /// Indexing with `(...)` or `{...}`.
    Index {
        /// Indexed expression.
        target: Box<Expr>,
        /// Index arguments.
        args: Vec<Expr>,
        /// `true` for `{...}` cell indexing.
        brace: bool,
    },
    /// Named field access `x.name`.
    Field {
        /// Base expression.
        target: Box<Expr>,
        /// Field name.
        name: String,
    },
    /// Dynamic field access `x.(expr)`.
    DynField {
        /// Base expression.
        target: Box<Expr>,
        /// Field-name expression.
        name: Box<Expr>,
    },
    /// Matrix (`[...]`) or cell (`{...}`) literal.
    Matrix {
        /// Rows of elements.
        rows: Vec<Vec<Expr>>,
        /// `true` for a cell literal.
        brace: bool,
    },
    /// Anonymous function `@(args) expr`.
    AnonFunc {
        /// Parameter names.
        params: Vec<String>,
        /// Body expression.
        body: Box<Expr>,
        /// Original source text of the anonymous function (`func2str` uses
        /// it; whitespace is preserved as written).
        text: String,
    },
    /// Superclass constructor call `obj@Parent(args)`.
    SuperCall {
        /// Variable holding the object (the name before `@`).
        var: String,
        /// Superclass name.
        class: String,
        /// Constructor arguments.
        args: Vec<Expr>,
    },
    /// Named function handle `@name` or `@pkg.name`.
    FunctionHandle {
        /// Referenced function name.
        name: String,
    },
    /// Error placeholder produced during recovery.
    Error,
}

impl Expr {
    /// Creates an expression node.
    pub fn new(kind: ExprKind, span: Span) -> Self {
        Self { kind, span }
    }

    /// True when the expression can stand on the left of `=`.
    pub fn is_lvalue(&self) -> bool {
        match &self.kind {
            ExprKind::Ident(_) | ExprKind::Placeholder => true,
            ExprKind::Index { target, .. } => target.is_lvalue(),
            ExprKind::Field { target, .. } | ExprKind::DynField { target, .. } => {
                target.is_lvalue()
            }
            _ => false,
        }
    }
}
