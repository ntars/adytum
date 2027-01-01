//! Bytecode representation: instructions, functions and compiled units.

use adytum_core::Value;

/// Binary numeric / comparison / logical operators evaluated by the VM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    /// Matrix/vector multiply `*` (elementwise when either side is scalar).
    Mul,
    /// Right division `a / b`.
    Div,
    /// Left division `a \ b`.
    Ldiv,
    /// Matrix power `^`.
    Pow,
    /// Elementwise `.*`.
    ElemMul,
    /// Elementwise `./`.
    ElemDiv,
    /// Elementwise `.\`.
    ElemLdiv,
    /// Elementwise `.^`.
    ElemPow,
    /// `+`
    Add,
    /// `-`
    Sub,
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
    /// Elementwise `&`.
    And,
    /// Elementwise `|`.
    Or,
    /// Two-operand colon `a:b`.
    Colon,
}

/// Unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    /// Unary `+`.
    Plus,
    /// Unary `-`.
    Neg,
    /// Logical / elementwise `~`.
    Not,
    /// Conjugate transpose `'`.
    Ctranspose,
    /// Non-conjugating transpose `.'`.
    Transpose,
}

/// One stack-machine instruction.
#[derive(Debug, Clone, PartialEq)]
pub enum Insn {
    /// Push a compile-time constant.
    Const(Value),
    /// Push a variable (local, global or persistent).
    Load(String),
    /// Pop into a variable.
    Store(String),
    /// Push a variable, or an empty `0x0` double when it is not yet defined
    /// (used for lvalue base containers that may grow on assignment).
    LoadOrEmpty(String),
    /// Discard the top value.
    Pop,
    /// Duplicate the top value.
    Dup,
    /// Copy the value `depth` slots from the top to the top (1 = top).
    Pick(usize),
    /// Push the current stack length onto the frame's stack-mark stack
    /// (base marker for cs-list-aware multi-assignment).
    StackMark,
    /// Copy the value at `index` slots above the latest stack mark to the top.
    PickBottom(usize),
    /// Truncate the stack back to the latest stack mark and drop the mark.
    StackUnwind,
    /// Pop two operands, apply a binary operator.
    Bin(BinOp),
    /// Pop stop, step, start and build the three-operand colon vector.
    Colon3,
    /// Pop one operand, apply a unary operator.
    Un(UnOp),
    /// Short-circuit `&&` entry: jump to the fixup target when the top is false.
    ShortAnd(usize),
    /// Short-circuit `&&` join point (converts the remaining operand).
    ShortAndEnd,
    /// Short-circuit `||` entry: jump to the fixup target when the top is true.
    ShortOr(usize),
    /// Short-circuit `||` join point.
    ShortOrEnd,
    /// Push the current index target onto the `end` context stack.
    EndPush,
    /// Push the dimensions of variable `name` (existing value or `0x0`) onto
    /// the `end` context stack without loading a copy of the value.
    EndPushVar(String),
    /// Pop the value, `count` index args and the `end` context; assign into
    /// variable `name` in place when possible (fast path for loops like
    /// `A(i) = A(i) + 1`).
    IndexWriteVar {
        /// Variable name.
        name: String,
        /// `true` for cell `{}` assignment.
        brace: bool,
        /// Number of index arguments.
        count: usize,
    },
    /// Push `end` for dimension `dim` (`usize::MAX` for linear indexing).
    EndVal(usize),
    /// Pop `count` index args and the target; push the indexed value.
    IndexRead {
        /// `true` for cell `{}` indexing.
        brace: bool,
        /// Number of index arguments.
        count: usize,
        /// Expand a cell result into a cs-list (brace indexing with `:`).
        expand: bool,
    },
    /// Like `IndexRead`, but an out-of-range or empty target yields an empty
    /// value. Used only in lvalue chains so `s(2).a = 1` can auto-create a
    /// struct array (MATLAB lvalue semantics).
    IndexReadMaybe {
        /// `true` for cell `{}` indexing.
        brace: bool,
        /// Number of index arguments.
        count: usize,
    },
    /// Pop the value, `count` index args and the target; push the updated target.
    IndexWrite {
        /// `true` for cell `{}` assignment.
        brace: bool,
        /// Number of index arguments.
        count: usize,
    },
    /// Pop a struct and push field `name`.
    FieldRead(String),
    /// Pop a struct and push field `name`, expanding a struct-array field
    /// into a cs-list (used in call arguments and matrix/cell literals).
    FieldReadAll(String),
    /// Pop a struct and a value; push the struct with the field set.
    FieldWrite(String),
    /// Pop a field-name value and a struct; push the dynamic field.
    DynFieldRead,
    /// Pop a value, a field-name value and a struct; push the updated struct.
    DynFieldWrite,
    /// Call a named function (user, builtin) with `nargs` args and `nout` outputs.
    Call {
        /// Function name.
        name: String,
        /// Argument count.
        nargs: usize,
        /// Requested output count.
        nout: usize,
    },
    /// Call-or-index: the target value is on the stack; call it when it is a
    /// function handle, otherwise index it with `nargs` arguments.
    CallOrIndex {
        /// Argument count.
        nargs: usize,
        /// Requested output count.
        nout: usize,
    },
    /// Caller-side argument variable names for `inputname` (metadata only,
    /// no stack effect; ignored by the JIT code generator).
    ArgNames(Vec<String>),
    /// Push a named function handle.
    HandleRef(String),
    /// Build an anonymous handle from function `index`, capturing `captured`.
    AnonFunc {
        /// Function-table index of the compiled body.
        index: usize,
        /// Parameter names.
        params: Vec<String>,
        /// Captured variable names.
        captured: Vec<String>,
        /// Original source text (`func2str`).
        text: String,
    },
    /// Build a matrix/cell literal from `rows.len()` rows with the given widths.
    BuildMatrix {
        /// Width of each row, in order.
        rows: Vec<usize>,
        /// `true` for `{}` cell literals.
        brace: bool,
    },
    /// Expand a cell value into its elements (cs-list).
    CellExpand,
    /// Unconditional jump.
    Jump(usize),
    /// Pop a condition; jump when false (or not logical-true).
    JumpIfFalse(usize),
    /// Start a `for` loop: pop the iterator value and bind the first column.
    LoopInit {
        /// Loop variable name.
        var: String,
        /// Instruction index after the loop (jumped to when there are no
        /// columns to iterate).
        exit: usize,
    },
    /// Pop the innermost loop state and jump (used by `break` in `for`).
    LoopBreak {
        /// Target program counter after leaving the loop.
        target: usize,
    },
    /// Advance the loop; jump back to `target` when a column remains.
    LoopNext {
        /// Loop variable name.
        var: String,
        /// Loop body start (instruction index).
        target: usize,
    },
    /// Install a `try` handler at `handler` for the following region.
    TryPush(usize),
    /// Leave the current `try` region.
    TryPop,
    /// Format the top value for display, record output and assign `ans`.
    Display,
    /// Format the top value as `name = ...`, record output and assign `name`.
    DisplayVar(String),
    /// Remove the top `count` values.
    PopN(usize),
    /// Pop into temporary slot `slot`.
    StoreTemp(usize),
    /// Push temporary slot `slot`.
    LoadTemp(usize),
    /// Push logical `true` when fewer than `index + 1` arguments were
    /// supplied to the current call (arguments-block default guard).
    ParamMissing(usize),
    /// Verify the runtime class of variable `name` against `class`
    /// (`arguments` block validation).
    CheckClass {
        /// Variable name.
        name: String,
        /// Expected class name.
        class: String,
    },
    /// Run a validator function (`mustBePositive`, ...) on variable `name`.
    CheckValidator {
        /// Variable name.
        name: String,
        /// Validator function name.
        validator: String,
    },
    /// Verify the runtime size of variable `name` against `count`
    /// dimension values popped from the stack (`:` is `Value::Colon`).
    CheckSizeDyn {
        /// Variable name.
        name: String,
        /// Number of dimension expressions.
        count: usize,
    },
    /// Verify the runtime size of variable `name` against `dims`
    /// (`arguments` block size validator, literal dimensions only).
    CheckSize {
        /// Variable name.
        name: String,
        /// Expected dimensions (`None` = `:`, any length; trailing dimensions
        /// beyond this list must be 1).
        dims: Vec<Option<usize>>,
    },
    /// Call the superclass constructor with the current object as `self`:
    /// `obj@Parent(args)`. Pops `nargs` arguments and stores the returned
    /// object back into `var`.
    SuperCtor {
        /// Superclass name.
        class: String,
        /// Variable holding the object.
        var: String,
        /// Number of constructor arguments.
        nargs: usize,
    },
    /// Stop execution of the current function.
    Halt,
}

/// Compiled body of one function (or a script's main body).
#[derive(Debug, Clone, PartialEq)]
pub struct FunctionCode {
    /// Function name (`""` for scripts).
    pub name: String,
    /// Declared output names in order.
    pub outputs: Vec<String>,
    /// Declared parameter names in order.
    pub params: Vec<String>,
    /// Minimum number of positional arguments required (parameters before the
    /// first one with a default value from an `arguments` block).
    pub min_args: usize,
    /// Instruction stream.
    pub code: Vec<Insn>,
    /// True when this is a `function` definition (false for script bodies).
    pub is_function: bool,
    /// Names declared `global` in this body.
    pub globals: Vec<String>,
    /// Names declared `persistent` in this body.
    pub persistents: Vec<String>,
    /// True when this function is nested inside another function body
    /// (shares the parent workspace via copy-in/copy-out).
    pub nested: bool,
    /// Name-value argument declarations from an `arguments` block.
    pub name_values: Vec<NameValueInfo>,
    /// Statement start map: `(instruction_index, source_byte_offset)`.
    /// Used by the VM to attach a source location to runtime errors.
    pub spans: Vec<(usize, usize)>,
}

/// One name-value argument declaration (`opts.Scale double = 3`).
#[derive(Debug, Clone, PartialEq)]
pub struct NameValueInfo {
    /// Name of the struct variable receiving the values.
    pub struct_name: String,
    /// Field name inside the struct.
    pub field: String,
    /// Optional default value (literal expressions only at M6).
    pub default: Option<Value>,
    /// True for `arguments (Repeating)` entries (collect multiple values).
    pub repeating: bool,
}

/// Compiled class definition (value-class subset).
#[derive(Debug, Clone, PartialEq)]
pub struct ClassInfo {
    /// Class name.
    pub name: String,
    /// Property names in declaration order.
    pub properties: Vec<String>,
    /// Literal default values for properties (parallel to `properties`).
    pub property_defaults: Vec<Option<Value>>,
    /// Literal size validators for properties (parallel to `properties`).
    pub property_sizes: Vec<Vec<Option<usize>>>,
    /// Optional validated class names for properties (parallel to `properties`).
    pub property_classes: Vec<Option<String>>,
    /// Validator function names for properties (parallel to `properties`).
    pub property_validators: Vec<Vec<String>>,
    /// Method function names in the unit function table (mangled
    /// `ClassName.method`), in declaration order.
    pub methods: Vec<String>,
    /// Name of the constructor function in the function table, if any.
    pub constructor: Option<String>,
    /// True for handle classes.
    pub handle: bool,
    /// Optional superclass name.
    pub superclass: Option<String>,
    /// Property names with `Access = private`.
    pub private_properties: Vec<String>,
    /// Method names with `Access = private`.
    pub private_methods: Vec<String>,
    /// Declared event names.
    pub events: Vec<String>,
    /// Enumeration member names.
    pub enumeration: Vec<String>,
    /// `Access = protected` properties and methods.
    pub protected_properties: Vec<String>,
    /// Protected method names.
    pub protected_methods: Vec<String>,
    /// `Constant` properties.
    pub constant_properties: Vec<String>,
    /// `GetAccess = private` properties.
    pub get_private_properties: Vec<String>,
    /// `SetAccess = private` properties.
    pub set_private_properties: Vec<String>,
    /// `GetAccess = protected` properties.
    pub get_protected_properties: Vec<String>,
    /// `SetAccess = protected` properties.
    pub set_protected_properties: Vec<String>,
    /// `Dependent` properties (value computed by `get.Name`/`set.Name`).
    pub dependent_properties: Vec<String>,
    /// True for `classdef (Sealed)`.
    pub sealed: bool,
    /// True for `classdef (Abstract)`.
    pub abstract_class: bool,
    /// Abstract method names requiring implementation in subclasses.
    pub abstract_methods: Vec<String>,
}

/// File kind of a compiled unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// Script file (statements run in the caller workspace).
    Script,
    /// Function file (primary function plus local functions).
    Function,
}

/// A compiled `.m` unit: one main body plus local / anonymous functions.
#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    /// File stem used for function-file resolution.
    pub name: String,
    /// Script or function file.
    pub kind: FileKind,
    /// Primary body: the script statements or the primary function.
    pub main: FunctionCode,
    /// Local and anonymous functions.
    pub functions: Vec<FunctionCode>,
    /// Class definitions declared in this unit.
    pub classes: Vec<ClassInfo>,
}

/// Rewrites every [`Insn::AnonFunc`] body index in a unit by `offset` and
/// appends `offset` to function-table indices, so a unit compiled separately
/// can be merged into a larger function table (interactive sessions).
pub fn shift_anonymous(unit: &mut Unit, offset: usize) {
    if offset == 0 {
        return;
    }
    let shift_code = |code: &mut Vec<Insn>| {
        for insn in code.iter_mut() {
            if let Insn::AnonFunc { index, .. } = insn {
                *index += offset;
            }
        }
    };
    shift_code(&mut unit.main.code);
    for func in unit.functions.iter_mut() {
        shift_code(&mut func.code);
    }
}
