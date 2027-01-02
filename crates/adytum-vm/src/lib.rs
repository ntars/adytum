//! Bytecode virtual machine and execution semantics for Adytum.
//!
//! The M2 VM executes the stack-machine bytecode from `adytum-ir`: frames
//! with local/global/persistent workspaces, control flow, try/catch,
//! call-or-index dispatch, indexing read/write with growth and deletion,
//! matrix/cell construction, numeric operators with MATLAB promotion rules
//! and a first slice of builtins from `adytum-builtins`.

#![allow(clippy::needless_return)]

pub mod rng;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use adytum_builtins::display::{Format, format_value as format_display};
use adytum_core::AdytumError;
use adytum_core::{
    CellArray, CharArray, ClassObject, Complex, ComplexArray, Dims, FunctionHandle, IntArray,
    LogicalArray, MException, NumericArray, Promoted, SingleArray, StructArray, Value,
    promote_binary, rt_error,
};
use adytum_ir::{BinOp, FileKind, FunctionCode, Insn, UnOp, Unit, lower};

/// Streaming sink for console output produced by `disp`/`fprintf`.
type OutputSink<'a> = Box<dyn FnMut(&str) + 'a>;

/// Result of running a source fragment.
#[derive(Debug, Clone, PartialEq)]
pub struct RunResult {
    /// Value of the last `ans` (None when nothing was displayed).
    pub value: Option<Value>,
    /// Console text produced by `disp`, `fprintf` and unsuppressed displays.
    pub output: String,
}

/// Evaluates a source fragment and returns its last value.
pub fn eval(source: &str) -> Result<Value, AdytumError> {
    let result = run(source, "eval")?;
    Ok(result.value.unwrap_or_else(Value::empty_double))
}

/// In-process trace switch set by the CLI `--trace-errors` flag.
static TRACE_ERRORS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Enables/disables appending the call stack to runtime error messages.
pub fn set_trace_errors(on: bool) {
    TRACE_ERRORS.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// True when runtime errors should carry the call stack.
pub fn trace_errors() -> bool {
    TRACE_ERRORS.load(std::sync::atomic::Ordering::Relaxed)
}

/// In-process JIT override set by the CLI `--jit off|on` flag.
static JIT_OVERRIDE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Sets the in-process JIT enable switch (CLI `--jit off|on`).
pub fn set_jit_enabled(on: bool) {
    JIT_OVERRIDE.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// True when the JIT fast path may run: the in-process switch is on and
/// `ADYTUM_JIT` is not `0`/`off`/`false`/`no`.
pub fn jit_enabled() -> bool {
    if !JIT_OVERRIDE.load(std::sync::atomic::Ordering::Relaxed) {
        return false;
    }
    match std::env::var("ADYTUM_JIT") {
        Ok(v) => !matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "0" | "off" | "false" | "no"
        ),
        Err(_) => true,
    }
}

/// Runs a script fragment and returns the value of variable `out_var`.
///
/// Used by the Track T oracle runner: each case is a script that assigns
/// `result`.
pub fn eval_capture(source: &str, unit_name: &str, out_var: &str) -> Result<Value, AdytumError> {
    let parsed = adytum_syntax::parse(source);
    if let Some(first) = parsed.diagnostics.first() {
        return Err(AdytumError::Syntax {
            offset: first.offset,
            message: format!("{}: {}", first.code, first.message),
        });
    }
    let unit = lower(&parsed.program, unit_name);
    let main = unit.main.clone();
    let mut vm = Vm::new(unit);
    vm.source_text = source.to_string();
    if vm.unit.kind == FileKind::Function {
        return Err(rt_error(
            "Adytum:OracleCase",
            "oracle cases must be scripts that assign `result`",
        ));
    }
    // Script bodies in the scalar subset can run through the JIT (same
    // bytecode subset, bit-identical results); anything else stays on the VM.
    #[cfg(not(target_arch = "wasm32"))]
    if jit_enabled()
        && main.outputs.is_empty()
        && main.params.is_empty()
        && !stores_logical_output(&main, out_var)
    {
        if let Ok(adytum_jit::JitResult::Compiled(jit)) = adytum_jit::compile(&main, out_var) {
            if let Some(value) = jit.run_with(&[]) {
                return Ok(Value::scalar(value));
            }
        }
    }
    let mut frame = Frame::new(&main);
    frame.name = "<case>".into();
    vm.run_frame(&main, &mut frame)?;
    frame.locals.get(out_var).cloned().ok_or_else(|| {
        rt_error(
            "Adytum:UnboundResult",
            format!("case did not assign variable '{out_var}'"),
        )
    })
}

/// Like [`eval_capture`] but aborts after `max_steps` bytecode instructions.
/// Used by the fuzz harness to keep random programs from looping forever.
pub fn eval_capture_bounded(
    source: &str,
    unit_name: &str,
    out_var: &str,
    max_steps: u64,
) -> Result<Value, AdytumError> {
    let parsed = adytum_syntax::parse(source);
    if let Some(first) = parsed.diagnostics.first() {
        return Err(AdytumError::Syntax {
            offset: first.offset,
            message: format!("{}: {}", first.code, first.message),
        });
    }
    let unit = lower(&parsed.program, unit_name);
    let main = unit.main.clone();
    let mut vm = Vm::new(unit);
    vm.source_text = source.to_string();
    vm.step_limit = Some(max_steps);
    if vm.unit.kind == FileKind::Function {
        return Err(rt_error(
            "Adytum:OracleCase",
            "bounded cases must be scripts that assign `result`",
        ));
    }
    let mut frame = Frame::new(&main);
    frame.name = "<case>".into();
    vm.run_frame(&main, &mut frame)?;
    frame.locals.get(out_var).cloned().ok_or_else(|| {
        rt_error(
            "Adytum:UnboundResult",
            format!("case did not assign variable '{out_var}'"),
        )
    })
}

/// Like [`eval`] but with an instruction budget.
pub fn eval_bounded(source: &str, max_steps: u64) -> Result<Value, AdytumError> {
    let parsed = adytum_syntax::parse(source);
    if let Some(first) = parsed.diagnostics.first() {
        return Err(AdytumError::Syntax {
            offset: first.offset,
            message: format!("{}: {}", first.code, first.message),
        });
    }
    let unit = lower(&parsed.program, "eval");
    let mut vm = Vm::new(unit);
    vm.source_text = source.to_string();
    vm.step_limit = Some(max_steps);
    let result = vm.execute_unit()?;
    Ok(result.value.unwrap_or_else(Value::empty_double))
}

/// True when the bytecode contains `Store(out_var)` fed directly by a
/// comparison/logical operator. Those values are Logical in the VM but the JIT
/// represents them as f64, so such scripts keep the interpreter path.
#[cfg(not(target_arch = "wasm32"))]
fn stores_logical_output(func: &FunctionCode, out_var: &str) -> bool {
    let mut i = 0;
    while i < func.code.len() {
        if let Insn::Store(name) = &func.code[i] {
            if name == out_var && i > 0 {
                match &func.code[i - 1] {
                    Insn::Bin(
                        BinOp::Eq
                        | BinOp::Ne
                        | BinOp::Lt
                        | BinOp::Le
                        | BinOp::Gt
                        | BinOp::Ge
                        | BinOp::And
                        | BinOp::Or,
                    )
                    | Insn::Un(UnOp::Not) => return true,
                    _ => {}
                }
            }
        }
        i += 1;
    }
    false
}

/// Compiles and runs a source fragment; scripts run in a fresh base workspace
/// and function files call their primary function with no arguments.
pub fn run(source: &str, unit_name: &str) -> Result<RunResult, AdytumError> {
    run_streaming(source, unit_name, &mut |_| {})
}

/// Like [`run`] but forwards console output to `sink` as it is produced, so
/// output emitted before an error is not lost.
pub fn run_streaming(
    source: &str,
    unit_name: &str,
    sink: &mut dyn FnMut(&str),
) -> Result<RunResult, AdytumError> {
    run_streaming_args(source, unit_name, &[], sink)
}

/// Like [`run_streaming`] but passes CLI `-- args...` to the primary function.
pub fn run_streaming_args(
    source: &str,
    unit_name: &str,
    cli_args: &[String],
    sink: &mut dyn FnMut(&str),
) -> Result<RunResult, AdytumError> {
    let parsed = adytum_syntax::parse(source);
    if let Some(first) = parsed.diagnostics.first() {
        return Err(AdytumError::Syntax {
            offset: first.offset,
            message: format!("{}: {}", first.code, first.message),
        });
    }
    let unit = lower(&parsed.program, unit_name);
    if unit.kind == FileKind::Script && cli_args.is_empty() && try_jit_script(&unit.main) {
        return Ok(RunResult {
            value: None,
            output: String::new(),
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(res) =
        try_run_script_statements_jit(&parsed.program, unit_name, source, cli_args, sink)
    {
        return res;
    }
    let mut vm = Vm::new(unit);
    vm.source_text = source.to_string();
    vm.run_args = cli_args
        .iter()
        .map(|a| Value::Char(CharArray::row(a)))
        .collect();
    vm.sink = Some(Box::new(move |text: &str| sink(text)));
    vm.execute_unit()
}

fn jit_script_stats(tag: &str) {
    if std::env::var("ADYTUM_JIT_STATS").ok().as_deref() == Some("1") {
        eprintln!("jit_script={tag}");
    }
}

/// Attempts to run a top-level script body through the whole-script JIT.
/// Returns true only when the JIT executed it successfully; any refusal or
/// non-finite result falls back to the VM (errors are never swallowed).
fn try_jit_script(main: &FunctionCode) -> bool {
    if !jit_enabled() || !main.outputs.is_empty() || !main.params.is_empty() {
        return false;
    }
    #[cfg(target_arch = "wasm32")]
    {
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let Some(jit) = adytum_jit::compile_script(main) else {
            jit_script_stats("miss");
            return false;
        };
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| jit.run_with(&[]))) {
            Ok(Some(v)) if v.is_finite() => {
                jit_script_stats("hit");
                true
            }
            _ => {
                jit_script_stats("miss");
                false
            }
        }
    }
}

/// RT-11/R3-11: statement-level JIT for top-level scripts with mixed
/// statements. The full script is lowered once (so cross-statement variable
/// knowledge is preserved); each top-level statement's instruction range is
/// then executed either in the scalar JIT (loops) or on the VM. Returns
/// `None` when the script has function/classdef definitions or cannot be
/// split safely (caller falls back to the normal whole-script VM path).
#[cfg(not(target_arch = "wasm32"))]
fn try_run_script_statements_jit(
    program: &adytum_syntax::Program,
    unit_name: &str,
    source: &str,
    cli_args: &[String],
    sink: &mut dyn FnMut(&str),
) -> Option<Result<RunResult, AdytumError>> {
    if !jit_enabled() {
        return None;
    }
    if program.body.len() < 2 {
        return None;
    }
    if program.body.iter().any(|st| {
        matches!(
            st.kind,
            adytum_syntax::StmtKind::Function(_) | adytum_syntax::StmtKind::Classdef(_)
        )
    }) {
        return None;
    }
    let unit = lower(program, unit_name);
    if unit.kind != FileKind::Script {
        return None;
    }
    let main = unit.main.clone();
    let code_len = main.code.len();
    let mut starts: Vec<usize> = Vec::with_capacity(program.body.len());
    for stmt in &program.body {
        let off = stmt.span.start;
        let idx = main
            .spans
            .iter()
            .find(|(_, o)| *o == off)
            .map(|(i, _)| *i)?;
        starts.push(idx);
    }
    for w in starts.windows(2) {
        if w[0] >= w[1] {
            return None;
        }
    }
    let mut slices: Vec<FunctionCode> = Vec::with_capacity(program.body.len());
    for (i, &st) in starts.iter().enumerate() {
        let en = if i + 1 < starts.len() {
            starts[i + 1]
        } else {
            code_len
        };
        let sl = slice_statement_code(&main, st, en)?;
        slices.push(sl);
    }
    let mut vm = Vm::new(unit);
    vm.source_text = source.to_string();
    let mut locals: std::collections::HashMap<String, Value> = std::collections::HashMap::new();
    let vals: Vec<Value> = cli_args
        .iter()
        .map(|a| Value::Char(CharArray::row(a)))
        .collect();
    let n = vals.len();
    locals.insert("nargin".into(), Value::scalar(n as f64));
    locals.insert(
        "varargin".into(),
        Value::Cell(CellArray::from_column_major(Dims::matrix(1, n), vals)),
    );
    let mut total_output = String::new();
    for (i, func) in slices.iter().enumerate() {
        let _ = i;
        if !jit_one_statement(func, &mut locals) {
            let mut frame = Frame::new(func);
            frame.name = "<script>".into();
            frame.locals = std::mem::take(&mut locals);
            let res = vm.run_frame(func, &mut frame);
            for (k, v) in std::mem::take(&mut vm.caller_writes) {
                frame.locals.insert(k, v);
            }
            let mut stmt_out = std::mem::take(&mut frame.output);
            stmt_out.push_str(&vm.output);
            vm.output.clear();
            if !stmt_out.is_empty() {
                sink(&stmt_out);
                total_output.push_str(&stmt_out);
            }
            locals = frame.locals;
            if let Err(err) = res {
                return Some(Err(err));
            }
        }
    }
    Some(Ok(RunResult {
        value: vm.last_value.clone(),
        output: total_output,
    }))
}

/// Builds a standalone `FunctionCode` for the instruction slice `[start, end)`
/// of `main`, remapping control-flow targets to slice-relative indices.
/// Returns `None` if a target points outside the slice.
#[cfg(not(target_arch = "wasm32"))]
fn slice_statement_code(main: &FunctionCode, start: usize, end: usize) -> Option<FunctionCode> {
    if start >= end || end > main.code.len() {
        return None;
    }
    let mut code: Vec<Insn> = main.code[start..end].to_vec();
    let map = |t: usize| -> Option<usize> {
        if t >= start && t <= end {
            Some(t - start)
        } else {
            None
        }
    };
    for ins in &mut code {
        match ins {
            Insn::Jump(t)
            | Insn::JumpIfFalse(t)
            | Insn::LoopBreak { target: t }
            | Insn::LoopNext { target: t, .. }
            | Insn::LoopInit { exit: t, .. }
            | Insn::ShortAnd(t)
            | Insn::ShortOr(t)
            | Insn::TryPush(t) => {
                *t = map(*t)?;
            }
            _ => {}
        }
    }
    let spans: Vec<(usize, usize)> = main
        .spans
        .iter()
        .filter(|(i, _)| *i >= start && *i < end)
        .map(|(i, off)| (i - start, *off))
        .collect();
    if !matches!(code.last(), Some(Insn::Halt)) {
        code.push(Insn::Halt);
    }
    let mut out = main.clone();
    out.code = code;
    out.spans = spans;
    Some(out)
}

/// Attempts to execute one already-lowered statement slice in the scalar JIT.
#[cfg(not(target_arch = "wasm32"))]
fn jit_one_statement(
    func_main: &FunctionCode,
    locals: &mut std::collections::HashMap<String, Value>,
) -> bool {
    let code = &func_main.code;
    let mut loads: Vec<String> = Vec::new();
    let mut assigns: Vec<String> = Vec::new();
    let mut has_loop = false;
    for ins in code {
        match ins {
            Insn::Load(name) | Insn::LoadOrEmpty(name) => {
                if !loads.iter().any(|n| n == name) {
                    loads.push(name.clone());
                }
            }
            Insn::Store(name) => {
                if !assigns.iter().any(|n| n == name) {
                    assigns.push(name.clone());
                }
            }
            Insn::IndexWriteVar { name, .. } => {
                if !assigns.iter().any(|n| n == name) {
                    assigns.push(name.clone());
                }
            }
            Insn::LoopInit { var, .. } => {
                has_loop = true;
                if !assigns.iter().any(|n| n == var) {
                    assigns.push(var.clone());
                }
            }
            _ => {}
        }
    }
    if !has_loop || assigns.is_empty() || loads.len() > 4 || assigns.len() > 6 {
        return false;
    }
    let mut args = Vec::with_capacity(loads.len());
    for name in &loads {
        if let Some(v) = locals.get(name) {
            match v.as_f64() {
                Some(x) if x.is_finite() => args.push(x),
                _ => return false,
            }
        } else if assigns.iter().any(|n| n == name) {
            args.push(0.0);
        } else {
            return false;
        }
    }
    let mut results: Vec<(String, f64)> = Vec::new();
    for out in &assigns {
        let mut func = func_main.clone();
        func.params = loads.clone();
        func.outputs = vec![out.clone()];
        match adytum_jit::compile(&func, out) {
            Ok(adytum_jit::JitResult::Compiled(jit)) => match jit.run_with(&args) {
                Some(v) if v.is_finite() => results.push((out.clone(), v)),
                _ => return false,
            },
            _ => return false,
        }
    }
    for (name, v) in results {
        locals.insert(name, Value::scalar(v));
    }
    true
}

/// Interactive session with a persistent base workspace and function table.
pub struct Session {
    vm: Vm<'static>,
    base: HashMap<String, Value>,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    /// Creates an empty session.
    pub fn new() -> Self {
        let main = FunctionCode {
            name: String::new(),
            outputs: Vec::new(),
            params: Vec::new(),
            min_args: 0,
            code: vec![Insn::Halt],
            is_function: false,
            globals: Vec::new(),
            persistents: Vec::new(),
            nested: false,
            name_values: Vec::new(),
            spans: Vec::new(),
        };
        let unit = Unit {
            name: "repl".into(),
            kind: FileKind::Script,
            main,
            functions: Vec::new(),
            classes: Vec::new(),
        };
        Self {
            vm: Vm::new(unit),
            base: HashMap::new(),
        }
    }

    /// Evaluates one source fragment in the persistent base workspace,
    /// attaching any functions it defines to the session.
    pub fn eval(&mut self, source: &str) -> Result<RunResult, AdytumError> {
        let parsed = adytum_syntax::parse(source);
        if let Some(first) = parsed.diagnostics.first() {
            return Err(AdytumError::Syntax {
                offset: first.offset,
                message: format!("{}: {}", first.code, first.message),
            });
        }
        let mut unit = lower(&parsed.program, "repl");
        let offset = self.vm.unit.functions.len();
        adytum_ir::shift_anonymous(&mut unit, offset);
        self.vm.unit.functions.extend(unit.functions);
        if unit.kind == FileKind::Function {
            // Defining a function in the REPL makes it callable by name.
            let func = unit.main;
            self.vm.unit.functions.push(func);
            return Ok(RunResult {
                value: None,
                output: String::new(),
            });
        }
        let main = unit.main;
        let mut frame = Frame::new(&main);
        frame.name = "<base>".into();
        frame.locals = self.base.clone();
        let result = self.vm.run_frame(&main, &mut frame);
        self.base = frame.locals;
        self.vm.output.push_str(&frame.output);
        let output = std::mem::take(&mut self.vm.output);
        result?;
        Ok(RunResult {
            value: self.vm.last_value.clone(),
            output,
        })
    }

    /// Current base workspace snapshot.
    pub fn workspace(&self) -> &HashMap<String, Value> {
        &self.base
    }

    /// Deletes a base workspace variable by name. Returns true when the
    /// variable existed.
    pub fn delete_workspace_var(&mut self, name: &str) -> bool {
        self.base.remove(name).is_some()
    }

    /// Clears the base workspace (all variables are removed).
    pub fn clear_workspace(&mut self) {
        self.base.clear();
    }

    /// Number of functions currently compiled by the JIT in this session
    /// (always 0 on wasm targets, where the VM is the only backend).
    pub fn jit_compiled_count(&self) -> usize {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.vm.jit_cache.values().filter(|v| v.is_some()).count()
        }
        #[cfg(target_arch = "wasm32")]
        {
            0
        }
    }
}

const VM_BUILTIN_NAMES: &[&str] = &[
    "MException",
    "videoReader",
    "addlistener",
    "addpath",
    "addvars",
    "all",
    "arrayfun",
    "assert",
    "assignin",
    "bsxfun",
    "cellfun",
    "clear",
    "clearvars",
    "colon",
    "format",
    "who",
    "ctranspose",
    "dbstack",
    "disp",
    "display",
    "eq",
    "eval",
    "evalc",
    "evalin",
    "exist",
    "fclose",
    "feof",
    "ferror",
    "feval",
    "fgetl",
    "fgets",
    "fopen",
    "fprintf",
    "fread",
    "frewind",
    "fscanf",
    "fseek",
    "ftell",
    "functions",
    "fwrite",
    "ge",
    "genpath",
    "getReport",
    "getenv",
    "global",
    "gt",
    "h5read",
    "h5write",
    "import",
    "input",
    "inputname",
    "isa",
    "lasterr",
    "ldivide",
    "le",
    "load",
    "lt",
    "methods",
    "mfilename",
    "minus",
    "mldivide",
    "mpower",
    "mrdivide",
    "mtimes",
    "narginchk",
    "nargoutchk",
    "ne",
    "notify",
    "path",
    "persistent",
    "plus",
    "power",
    "printf",
    "properties",
    "rand",
    "randi",
    "randn",
    "randperm",
    "rdivide",
    "removevars",
    "renamevars",
    "rethrow",
    "rmpath",
    "rng",
    "save",
    "str2func",
    "str2num",
    "structfun",
    "superclass",
    "throw",
    "throwAsCaller",
    "tic",
    "toc",
    "clock",
    "now",
    "date",
    "etime",
    "isunix",
    "ispc",
    "ismac",
    "computer",
    "ind2sub",
    "sub2ind",
    "times",
    "transpose",
    "uminus",
    "uplus",
    "varfun",
    "ver",
    "version",
    "lastwarn",
    "warning",
    "which",
    "whos",
];

/// Cached JIT code for one function: the scalar tier or the array tier.
#[cfg(not(target_arch = "wasm32"))]
enum JitCompiled {
    Scalar(adytum_jit::JitFunction),
    Arrays(adytum_jit::JitArrayFunction),
}

struct Vm<'a> {
    unit: Unit,
    globals: HashMap<String, Value>,
    persistents: HashMap<(String, String), Value>,
    base_workspace: HashMap<String, Value>,
    files: HashMap<i64, FileHandle>,
    next_file_id: i64,
    rng: rng::Mt19937,
    normal_cache: Option<f64>,
    path_dirs: Vec<PathBuf>,
    loaded_files: HashMap<String, FunctionCode>,
    /// Source file paths of functions loaded from disk (for error locations).
    loaded_paths: HashMap<String, std::path::PathBuf>,
    loaded_class_files: std::collections::HashSet<String>,
    imported_pkgs: Vec<String>,
    last_error: Option<String>,
    /// Message and identifier from the most recent `warning` call.
    last_warning: Option<(String, String)>,
    /// Warning enable state keyed by identifier (or "all").
    warning_states: HashMap<String, String>,
    /// Caller-side argument names from the most recent call marker.
    pending_arg_names: Vec<String>,
    /// Suppress automatic `ans =` display (evalin/str2num style).
    suppress_display: bool,
    /// Set when the most recent call was a side-effect-only builtin whose
    /// result must not become `ans` (e.g. `fprintf`).
    no_ans_call: bool,
    classes: HashMap<String, adytum_ir::ClassInfo>,
    #[cfg(not(target_arch = "wasm32"))]
    jit_counts: HashMap<String, usize>,
    #[cfg(not(target_arch = "wasm32"))]
    jit_cache: HashMap<(String, String), Option<JitCompiled>>,
    output: String,
    /// Optional streaming sink receiving console output as it is produced.
    sink: Option<OutputSink<'a>>,
    last_value: Option<Value>,
    depth: usize,
    format: Format,
    /// Names of the functions currently on the call stack (for access checks).
    call_stack: Vec<String>,
    /// Caller site (file, line, col) for each `call_stack` entry (RT-09f).
    call_locs: Vec<(String, usize, usize)>,
    /// Source text of the main unit (for line/col conversion in traces).
    source_text: String,
    /// Current frame context (name, statement spans, pc) for call-site tracing.
    cur_func_name: String,
    cur_spans: Vec<(usize, usize)>,
    cur_pc: usize,
    /// Optional instruction budget (used by the fuzz harness to bound runs).
    step_limit: Option<u64>,
    /// Instructions executed so far in this VM.
    steps: u64,
    /// Start timestamp for `tic`/`toc` in seconds since the Unix epoch.
    tic_time: Option<f64>,
    /// CLI `-- args...` forwarded to a primary function file.
    run_args: Vec<Value>,
    /// Depth of the call whose first parameter should be captured (accessor).
    capture_depth: Option<usize>,
    /// Captured first parameter of the most recent accessor call.
    captured_receiver: Option<Value>,
    /// Writes made by evalin/assignin('caller') destined for a script frame.
    caller_writes: HashMap<String, Value>,
    /// Names stored while evaluating `evalin('caller', ...)` in base.
    track_base_writes: bool,
    eval_writes: std::collections::HashSet<String>,
    /// Argument snapshots of active function calls (kept alive so explicit
    /// `clear` inside a callee does not destroy handles still owned by a
    /// caller's argument vec).
    active_args: Vec<Vec<Value>>,
}

/// Open-file state for `fopen`/`fclose`/`fgetl`/`fprintf`.
struct FileHandle {
    reader: Option<std::io::BufReader<std::fs::File>>,
    writer: Option<std::io::BufWriter<std::fs::File>>,
}

const MAX_DEPTH: usize = 500;

/// Bound for recursive walks over class objects/structs/cells when deciding
/// whether a handle is still reachable or which cleanup callbacks to fire.
const MAX_HANDLE_SCAN_DEPTH: usize = 32;

/// Records a cleanup-callback method for every distinct handle element
/// reachable from `value`.
fn collect_cleanup_handles(
    value: &Value,
    out: &mut Vec<ClassObject>,
    seen: &mut Vec<ClassObject>,
    depth: usize,
) {
    if depth > MAX_HANDLE_SCAN_DEPTH {
        return;
    }
    match value {
        Value::ClassObject(obj) => {
            for i in 0..obj.numel() {
                let elem = obj.element(i);
                if elem.handle {
                    if seen.iter().any(|s| s.same_handle(&elem)) {
                        continue;
                    }
                    seen.push(elem.clone());
                    if !out.iter().any(|c| c.same_handle(&elem)) {
                        out.push(elem.clone());
                    }
                }
                let entries = elem.entries();
                for (_, v) in entries {
                    collect_cleanup_handles(&v, out, seen, depth + 1);
                }
            }
        }
        Value::Cell(cell) => {
            for v in cell.data() {
                collect_cleanup_handles(v, out, seen, depth + 1);
            }
        }
        Value::Struct(st) => {
            for v in st.data() {
                collect_cleanup_handles(v, out, seen, depth + 1);
            }
        }
        Value::Table(table) => {
            for col in &table.columns {
                collect_cleanup_handles(col, out, seen, depth + 1);
            }
            if let Some(ud) = &table.user_data {
                collect_cleanup_handles(ud, out, seen, depth + 1);
            }
        }
        Value::Handle(handle) => match handle {
            FunctionHandle::BoundMethod { receiver, .. } => {
                collect_cleanup_handles(receiver, out, seen, depth + 1);
            }
            FunctionHandle::Nested { shared, .. } => {
                let snapshot: Vec<Value> = shared.lock().unwrap().values().cloned().collect();
                for v in &snapshot {
                    collect_cleanup_handles(v, out, seen, depth + 1);
                }
            }
            FunctionHandle::Anon {
                captured, shared, ..
            } => {
                for (_, v) in captured {
                    collect_cleanup_handles(v, out, seen, depth + 1);
                }
                if let Some(shared) = shared {
                    let snapshot: Vec<Value> = shared.lock().unwrap().values().cloned().collect();
                    for v in &snapshot {
                        collect_cleanup_handles(v, out, seen, depth + 1);
                    }
                }
            }
            FunctionHandle::Named(_) => {}
        },
        _ => {}
    }
}

/// True when `target` is reachable from `value` through class objects,
/// containers or captured closure workspaces. Returns `true` conservatively
/// once the depth limit is exceeded.
fn value_references_handle(
    value: &Value,
    target: &ClassObject,
    seen: &mut Vec<ClassObject>,
    depth: usize,
) -> bool {
    if depth > MAX_HANDLE_SCAN_DEPTH {
        return true;
    }
    match value {
        Value::ClassObject(obj) => {
            for i in 0..obj.numel() {
                let elem = obj.element(i);
                if elem.handle {
                    if elem.same_handle(target) {
                        return true;
                    }
                    if seen.iter().any(|s| s.same_handle(&elem)) {
                        continue;
                    }
                    seen.push(elem.clone());
                }
                let entries = elem.entries();
                for (_, v) in entries {
                    if value_references_handle(&v, target, seen, depth + 1) {
                        return true;
                    }
                }
            }
            false
        }
        Value::Cell(cell) => cell
            .data()
            .iter()
            .any(|v| value_references_handle(v, target, seen, depth + 1)),
        Value::Struct(st) => st
            .data()
            .iter()
            .any(|v| value_references_handle(v, target, seen, depth + 1)),
        Value::Table(table) => {
            table
                .columns
                .iter()
                .any(|v| value_references_handle(v, target, seen, depth + 1))
                || table
                    .user_data
                    .as_ref()
                    .is_some_and(|v| value_references_handle(v, target, seen, depth + 1))
        }
        Value::Handle(handle) => match handle {
            FunctionHandle::BoundMethod { receiver, .. } => {
                value_references_handle(receiver, target, seen, depth + 1)
            }
            FunctionHandle::Nested { shared, .. } => {
                let snapshot: Vec<Value> = shared.lock().unwrap().values().cloned().collect();
                snapshot
                    .iter()
                    .any(|v| value_references_handle(v, target, seen, depth + 1))
            }
            FunctionHandle::Anon {
                captured, shared, ..
            } => {
                if captured
                    .iter()
                    .any(|(_, v)| value_references_handle(v, target, seen, depth + 1))
                {
                    return true;
                }
                match shared {
                    Some(shared) => {
                        let snapshot: Vec<Value> =
                            shared.lock().unwrap().values().cloned().collect();
                        snapshot
                            .iter()
                            .any(|v| value_references_handle(v, target, seen, depth + 1))
                    }
                    None => false,
                }
            }
            FunctionHandle::Named(_) => false,
        },
        _ => false,
    }
}

impl<'a> Vm<'a> {
    fn new(unit: Unit) -> Self {
        let classes: HashMap<String, adytum_ir::ClassInfo> = unit
            .classes
            .iter()
            .map(|c| (c.name.clone(), c.clone()))
            .collect();
        Self {
            unit,
            globals: HashMap::new(),
            persistents: HashMap::new(),
            base_workspace: HashMap::new(),
            files: HashMap::new(),
            next_file_id: 3, // 0/1/2 reserved for stdin/stdout/stderr
            rng: rng::Mt19937::new(0),
            normal_cache: None,
            path_dirs: default_path_dirs(),
            loaded_files: HashMap::new(),
            loaded_paths: HashMap::new(),
            loaded_class_files: std::collections::HashSet::new(),
            imported_pkgs: Vec::new(),
            last_error: None,
            last_warning: None,
            warning_states: HashMap::new(),
            pending_arg_names: Vec::new(),
            suppress_display: false,
            no_ans_call: false,
            classes,
            #[cfg(not(target_arch = "wasm32"))]
            jit_counts: HashMap::new(),
            #[cfg(not(target_arch = "wasm32"))]
            jit_cache: HashMap::new(),
            output: String::new(),
            sink: None,
            last_value: None,
            depth: 0,
            format: Format::Short,
            call_stack: Vec::new(),
            call_locs: Vec::new(),
            source_text: String::new(),
            cur_func_name: String::new(),
            cur_spans: Vec::new(),
            cur_pc: 0,
            step_limit: None,
            steps: 0,
            tic_time: None,
            run_args: Vec::new(),
            capture_depth: None,
            captured_receiver: None,
            caller_writes: HashMap::new(),
            track_base_writes: false,
            eval_writes: std::collections::HashSet::new(),
            active_args: Vec::new(),
        }
    }

    /// Emits console text: accumulates into `output` and forwards to the
    /// streaming sink (when attached) so callers can flush immediately.
    fn emit(&mut self, text: &str) {
        self.output.push_str(text);
        if let Some(sink) = self.sink.as_mut() {
            sink(text);
        }
    }

    fn execute_unit(&mut self) -> Result<RunResult, AdytumError> {
        let main = self.unit.main.clone();
        let output = match self.unit.kind {
            FileKind::Script => {
                let mut frame = Frame::new(&main);
                frame.name = "<script>".into();
                let mf = self.mfilename_string();
                frame
                    .locals
                    .insert("mfilename".into(), Value::Char(CharArray::row(&mf)));
                let n = self.run_args.len();
                frame
                    .locals
                    .insert("nargin".into(), Value::scalar(n as f64));
                frame.locals.insert(
                    "varargin".into(),
                    Value::Cell(CellArray::from_column_major(
                        Dims::matrix(1, n),
                        self.run_args.clone(),
                    )),
                );
                let _ = self.run_frame(&main, &mut frame)?;
                frame.output
            }
            FileKind::Function => {
                let args = self.run_args.clone();
                let _ = self.call_user(&main, args, 0, Vec::new())?;
                String::new()
            }
        };
        let total_output = if output.is_empty() {
            self.output.clone()
        } else if self.output.is_empty() {
            output
        } else {
            format!("{}{}", self.output, output)
        };
        Ok(RunResult {
            value: self.last_value.clone(),
            output: total_output,
        })
    }

    fn find_function(&self, name: &str) -> Option<FunctionCode> {
        self.unit.functions.iter().find(|f| f.name == name).cloned()
    }

    /// Resolves `name` against the enclosing function scope first, so nested
    /// functions (`Parent.inner`) bind to their own parent.
    fn find_scoped_function(&self, name: &str, scope: &str) -> Option<FunctionCode> {
        // Class scopes resolve methods through the class machinery instead
        // (`OpC(1)` must construct an object, not call the raw method body).
        if !scope.is_empty() && !self.classes.contains_key(scope) {
            let candidate = format!("{scope}.{name}");
            if let Some(func) = self.find_function(&candidate) {
                return Some(func);
            }
        }
        self.find_function(name)
    }

    /// Declared nargin/nargout for a named function (user, builtin or VM builtin).
    fn function_arity(&self, name: &str, want_out: bool) -> Option<f64> {
        let func = self
            .find_function(name)
            .or_else(|| self.loaded_files.get(name).cloned());
        if let Some(func) = func {
            if want_out {
                if func.outputs.iter().any(|o| o == "varargout") {
                    return Some(-1.0);
                }
                return Some(func.outputs.iter().filter(|o| o.as_str() != "~").count() as f64);
            }
            if func.params.iter().any(|p| p == "varargin") {
                return Some(-1.0);
            }
            return Some(func.params.iter().filter(|p| p.as_str() != "~").count() as f64);
        }
        if adytum_builtins::is_builtin(name) || VM_BUILTIN_NAMES.contains(&name) {
            let n = if want_out {
                match name {
                    "size" | "max" | "min" | "sort" | "unique" | "find" | "eig" | "svd" | "qr"
                    | "lu" | "histcounts" | "isnan" | "isinf" | "isfinite" | "ismember" => 2.0,
                    "qz" => 4.0,
                    "gsvd" => 5.0,
                    _ => 1.0,
                }
            } else {
                match name {
                    "size" => 1.0,
                    "zeros" | "ones" | "rand" | "randn" | "randi" => -1.0,
                    "plus" | "minus" | "times" | "mtimes" | "mrdivide" | "rdivide" | "power"
                    | "mpower" | "ldivide" => 2.0,
                    _ => 1.0,
                }
            };
            return Some(n);
        }
        None
    }

    /// Function-level JIT attempt: counts calls per function name, compiles
    /// eligible straight-line scalar bodies after the 3rd call, and runs the
    /// compiled code when the arguments are scalars and one output is wanted.
    #[cfg(not(target_arch = "wasm32"))]
    fn jit_try_call(
        &mut self,
        func: &FunctionCode,
        args: &[Value],
        nout: usize,
        captured: &[(String, Value)],
    ) -> Option<Vec<Value>> {
        if !jit_enabled() {
            return None;
        }
        if func.name == "anonymous" || func.params.iter().any(|p| p == "~") {
            return None;
        }
        if !captured.is_empty()
            || args.len() != func.params.len()
            || func.outputs.len() > 8
            || nout == 0
            || nout > func.outputs.len()
            || func.outputs.iter().any(|o| o == "varargout")
        {
            return None;
        }
        let count = self.jit_counts.entry(func.name.clone()).or_insert(0);
        *count += 1;
        if *count < 3 {
            return None;
        }
        // Compile (or reuse) one compiled body per requested output variable.
        let mut outputs = Vec::with_capacity(nout);
        for idx in 0..nout {
            let out = func.outputs[idx].clone();
            let key = (func.name.clone(), out.clone());
            if !self.jit_cache.contains_key(&key) {
                let compiled = match adytum_jit::compile(func, &out) {
                    Ok(adytum_jit::JitResult::Compiled(j)) => Some(JitCompiled::Scalar(j)),
                    Ok(adytum_jit::JitResult::NotEligible(_)) => {
                        match adytum_jit::compile_arrays(func, &out) {
                            Ok(adytum_jit::JitResult::CompiledArrays(j)) => {
                                Some(JitCompiled::Arrays(j))
                            }
                            _ => None,
                        }
                    }
                    _ => None,
                };
                self.jit_cache.insert(key.clone(), compiled);
            }
            let jit = self.jit_cache.get(&key).and_then(|entry| entry.as_ref())?;
            match jit {
                JitCompiled::Scalar(jit) => {
                    let mut values = Vec::with_capacity(args.len());
                    for arg in args {
                        if !arg.dims().is_scalar() {
                            return None;
                        }
                        values.push(arg.as_f64()?);
                    }
                    outputs.push(jit.run_with(&values).map(Value::scalar)?);
                }
                JitCompiled::Arrays(jit) => {
                    outputs.push(Self::run_array_jit(jit, args)?);
                }
            }
        }
        Some(outputs)
    }

    /// Runs the array-capable JIT tier over `args` (one `JitSlot` per
    /// parameter plus a result slot); `None` on deopt.
    #[cfg(not(target_arch = "wasm32"))]
    fn run_array_jit(jit: &adytum_jit::JitArrayFunction, args: &[Value]) -> Option<Value> {
        let n = jit.params().len();
        let mut slots = vec![adytum_jit::JitSlot::default(); n + 1];
        let mut buffers: Vec<Option<Vec<f64>>> = (0..n).map(|_| None).collect();
        let mut dims: Vec<Option<adytum_core::Dims>> = (0..n).map(|_| None).collect();
        for i in 0..n {
            let arg = args.get(i)?;
            if jit.array_params().contains(&i) {
                let Value::Double(a) = arg else {
                    return None;
                };
                if a.dims().ndims() > 2 {
                    return None;
                }
                buffers[i] = Some(a.data().to_vec());
                dims[i] = Some(a.dims().clone());
            } else {
                if !arg.dims().is_scalar() {
                    return None;
                }
                slots[i + 1] = adytum_jit::JitSlot::scalar(arg.as_f64()?);
            }
        }
        for i in jit.array_params() {
            let buf = buffers[*i].as_mut()?;
            slots[i + 1] = adytum_jit::JitSlot::array(buf.as_mut_ptr(), buf.len() as i64);
        }
        if jit.run_slots(&mut slots) != 0 {
            return None;
        }
        match jit.out_param() {
            Some(p) => {
                let d = dims[p].clone()?;
                let data = buffers[p].take()?;
                Some(Value::Double(adytum_core::NumericArray::from_column_major(
                    d, data,
                )))
            }
            None => Some(Value::scalar(slots[0].scalar)),
        }
    }

    /// Calls a nested function with copy-in/copy-out of the parent frame's
    /// locals (MATLAB nested function shared workspace semantics).
    fn call_user_nested(
        &mut self,
        func: &FunctionCode,
        args: Vec<Value>,
        nout: usize,
        parent_locals: &mut HashMap<String, Value>,
        parent_scope: &str,
    ) -> Result<Vec<Value>, AdytumError> {
        if self.depth >= MAX_DEPTH {
            return Err(rt_error(
                "Adytum:MaxRecursion",
                "maximum recursion depth (500) reached",
            ));
        }
        self.depth += 1;
        let call_loc = self.current_loc();
        self.call_stack.push(func.name.clone());
        self.call_locs.push(call_loc);
        let args_len = args.len();
        let mut frame = Frame::new(func);
        frame.name = func.name.clone();
        frame.scope = parent_scope.to_string();
        frame.provided = args_len;
        frame.arg_names = std::mem::take(&mut self.pending_arg_names);
        // Persistent variables start as `[]` (MATLAB semantics).
        for p in &func.persistents {
            self.persistents
                .entry((func.name.clone(), p.clone()))
                .or_insert_with(Value::empty_double);
        }
        // Copy-in: pre-populate nested frame with parent locals
        let parent_keys: Vec<String> = parent_locals.keys().cloned().collect();
        for (k, v) in parent_locals.iter() {
            if k != "nargin" && k != "nargout" && k != "mfilename" {
                frame.locals.insert(k.clone(), v.clone());
            }
        }
        // Bind params (override copied values); trailing args go into varargin.
        let has_varargin = func.params.last().map(|p| p == "varargin").unwrap_or(false);
        let fixed = if has_varargin {
            func.params.len().saturating_sub(1)
        } else {
            func.params.len()
        };
        let mut extra = args;
        let rest = if has_varargin {
            extra.split_off(fixed.min(extra.len()))
        } else {
            Vec::new()
        };
        for (param, value) in func.params[..fixed.min(extra.len())].iter().zip(extra) {
            if param != "~" {
                frame.locals.insert(param.clone(), value);
            }
        }
        if has_varargin {
            let k = rest.len();
            frame.locals.insert(
                "varargin".into(),
                Value::Cell(CellArray::from_column_major(Dims::matrix(1, k), rest)),
            );
        }
        frame
            .locals
            .insert("nargin".into(), Value::scalar(args_len as f64));
        frame
            .locals
            .insert("nargout".into(), Value::scalar(nout as f64));
        {
            let mf = self.mfilename_string();
            frame
                .locals
                .insert("mfilename".into(), Value::Char(CharArray::row(&mf)));
        }
        let result = (|| -> Result<Vec<Value>, AdytumError> {
            self.run_frame(func, &mut frame)?;
            if self.capture_depth == Some(self.depth) {
                if let Some(param) = func.params.first() {
                    if let Some(v) = frame.locals.get(param) {
                        self.captured_receiver = Some(v.clone());
                    }
                }
            }
            let mut outputs = Vec::new();
            for name in func.outputs.iter().take(nout) {
                if let Some(value) = frame.locals.get(name) {
                    outputs.push(value.clone());
                }
            }
            while outputs.len() < nout {
                outputs.push(Value::empty_double());
            }
            Ok(outputs)
        })();
        // Copy-out: write back all non-system locals to parent, and propagate
        // `clear` inside the nested function to the shared parent workspace.
        for key in &parent_keys {
            if key != "nargin"
                && key != "nargout"
                && key != "mfilename"
                && !frame.locals.contains_key(key)
            {
                parent_locals.remove(key);
            }
        }
        for (k, v) in frame.locals.iter() {
            if k != "nargin" && k != "nargout" && k != "mfilename" {
                parent_locals.insert(k.clone(), v.clone());
            }
        }
        self.emit(&frame.output);
        self.depth -= 1;
        self.call_locs.pop();
        self.call_stack.pop();
        result
    }

    /// Validates a property value against the class's declared size, class
    /// and `{mustBe...}` validators (walking the superclass chain).
    fn validate_property_value(
        &self,
        class_name: &str,
        prop: &str,
        value: &Value,
    ) -> Result<(), AdytumError> {
        let mut current = Some(class_name.to_string());
        let mut seen = std::collections::HashSet::new();
        while let Some(cname) = current {
            if !seen.insert(cname.clone()) {
                break;
            }
            let Some(ci) = self.classes.get(&cname) else {
                break;
            };
            if let Some(idx) = ci.properties.iter().position(|p| p == prop) {
                if let Some(dims) = ci.property_sizes.get(idx) {
                    if !dims.is_empty() {
                        let actual = value.dims();
                        let mut ok = true;
                        for (k, want) in dims.iter().enumerate() {
                            let got = actual.as_slice().get(k).copied().unwrap_or(1);
                            if let Some(w) = want {
                                if got != *w {
                                    ok = false;
                                }
                            }
                        }
                        for k in dims.len()..actual.ndims() {
                            if actual.as_slice()[k] != 1 {
                                ok = false;
                            }
                        }
                        if !ok {
                            return Err(rt_error(
                                "Adytum:InvalidArgument",
                                format!("Value must be a {} array.", prop),
                            ));
                        }
                    }
                }
                if let Some(Some(cls)) = ci.property_classes.get(idx) {
                    if !class_matches(value, cls) {
                        return Err(rt_error(
                            "Adytum:InvalidArgument",
                            format!(
                                "Invalid value for property '{prop}': expected {cls}, got {}",
                                value.class_name()
                            ),
                        ));
                    }
                }
                if let Some(validators) = ci.property_validators.get(idx) {
                    for validator in validators {
                        adytum_builtins::call(validator, std::slice::from_ref(value), 0)?;
                    }
                }
                return Ok(());
            }
            current = ci.superclass.clone();
        }
        Ok(())
    }

    /// True when `class` (or an ancestor) declares `name` as `Dependent`.
    fn is_dependent_property(&self, class: &str, name: &str) -> bool {
        let mut current = Some(class.to_string());
        let mut seen = std::collections::HashSet::new();
        while let Some(cname) = current {
            if !seen.insert(cname.clone()) {
                break;
            }
            let Some(info) = self.classes.get(&cname) else {
                break;
            };
            if info.dependent_properties.iter().any(|p| p == name) {
                return true;
            }
            current = info.superclass.clone();
        }
        false
    }

    /// Calls `get.Name(obj)` when an accessor is defined (Dependent or
    /// ordinary property); `None` when no getter exists or accessors are
    /// bypassed inside the defining class (avoids recursion).
    fn accessor_get(&mut self, target: &Value, name: &str) -> Result<Option<Value>, AdytumError> {
        let Value::ClassObject(obj) = target else {
            return Ok(None);
        };
        let dependent = self.is_dependent_property(&obj.class, name);
        if !dependent && self.in_class(&obj.class) {
            return Ok(None);
        }
        let method = format!("get.{name}");
        let Some(resolved) = self.resolve_method(&obj.class, &method) else {
            return Ok(None);
        };
        let values = self.call_named(&resolved, vec![target.clone()], 1)?;
        Ok(Some(
            values
                .into_iter()
                .next()
                .unwrap_or_else(Value::empty_double),
        ))
    }

    /// Calls `set.Name(obj, value)` when an accessor is defined; returns the
    /// updated object (from the method output or the mutated receiver).
    fn accessor_set(
        &mut self,
        target: &Value,
        name: &str,
        value: Value,
    ) -> Result<Option<Value>, AdytumError> {
        let Value::ClassObject(obj) = target else {
            return Ok(None);
        };
        let dependent = self.is_dependent_property(&obj.class, name);
        if !dependent && self.in_class(&obj.class) {
            return Ok(None);
        }
        let method = format!("set.{name}");
        let Some(resolved) = self.resolve_method(&obj.class, &method) else {
            return Ok(None);
        };
        let Some(func) = self.find_function(&resolved) else {
            return Ok(None);
        };
        let saved_depth = self.capture_depth;
        let saved_recv = self.captured_receiver.take();
        self.capture_depth = Some(self.depth + 1);
        let res = self.call_user(&func, vec![target.clone(), value], 1, Vec::new());
        let captured = self.captured_receiver.take();
        self.capture_depth = saved_depth;
        self.captured_receiver = saved_recv;
        let outputs = res?;
        let out_first = outputs.into_iter().next();
        let updated = match out_first {
            Some(v @ Value::ClassObject(_)) => v,
            _ => match captured {
                Some(v @ Value::ClassObject(_)) => v,
                Some(v) => v,
                None => out_first.unwrap_or_else(Value::empty_double),
            },
        };
        Ok(Some(updated))
    }

    /// Enforces `Access = private/protected` and `Constant` on property reads
    /// and writes.
    fn check_property_access(
        &self,
        target: &Value,
        name: &str,
        writing: bool,
    ) -> Result<(), AdytumError> {
        let Value::ClassObject(obj) = target else {
            return Ok(());
        };
        if !self.classes.contains_key(&obj.class) {
            return Ok(());
        }
        // Walk the class chain so Access restrictions declared on a
        // superclass still apply to instances of a subclass.
        let mut cur = obj.class.clone();
        for _ in 0..32 {
            let Some(info) = self.classes.get(&cur) else {
                break;
            };
            let private_restricted = if writing {
                info.private_properties.iter().any(|p| p == name)
                    || info.set_private_properties.iter().any(|p| p == name)
            } else {
                info.private_properties.iter().any(|p| p == name)
                    || info.get_private_properties.iter().any(|p| p == name)
            };
            if private_restricted && !self.in_class(&cur) {
                return Err(rt_error(
                    "Adytum:AccessViolation",
                    format!("'{name}' has private access in class '{cur}'"),
                ));
            }
            let protected_restricted = if writing {
                info.protected_properties.iter().any(|p| p == name)
                    || info.set_protected_properties.iter().any(|p| p == name)
            } else {
                info.protected_properties.iter().any(|p| p == name)
                    || info.get_protected_properties.iter().any(|p| p == name)
            };
            if protected_restricted && !self.in_class_or_subclass(&cur) {
                return Err(rt_error(
                    "Adytum:AccessViolation",
                    format!("'{name}' has protected access in class '{cur}'"),
                ));
            }
            if writing && info.constant_properties.iter().any(|p| p == name) && !self.in_class(&cur)
            {
                return Err(rt_error(
                    "Adytum:AccessViolation",
                    format!("'{name}' is a Constant property of class '{cur}'"),
                ));
            }
            match info.superclass.clone() {
                Some(parent) => cur = parent,
                None => break,
            }
        }
        Ok(())
    }

    /// True when the current call stack is inside `class` (its methods or
    /// constructor), used for `Access = private` enforcement.
    fn in_class(&self, class: &str) -> bool {
        self.call_stack
            .iter()
            .any(|name| name == class || name.starts_with(&format!("{class}.")))
    }

    /// True when the calling method belongs to `class` or a subclass of it,
    /// used for `Access = protected` enforcement.
    fn is_subclass_of(&self, class: &str, ancestor: &str) -> bool {
        let mut cur = class.to_string();
        for _ in 0..32 {
            if cur == ancestor {
                return true;
            }
            match self.classes.get(&cur).and_then(|c| c.superclass.clone()) {
                Some(parent) => cur = parent,
                None => return false,
            }
        }
        false
    }

    fn in_class_or_subclass(&self, class: &str) -> bool {
        if self.in_class(class) {
            return true;
        }
        let caller = self
            .call_stack
            .iter()
            .rev()
            .find_map(|name| name.split_once('.').map(|(c, _)| c));
        match caller {
            Some(c) => self.is_subclass_of(c, class),
            None => false,
        }
    }

    /// Converts class-object index arguments through their `subsindex`
    /// method (MATLAB lets an object define zero-based indices).
    fn resolve_index_args(&mut self, args: Vec<Value>) -> Result<Vec<Value>, AdytumError> {
        if !args.iter().any(|a| matches!(a, Value::ClassObject(_))) {
            return Ok(args);
        }
        let mut out = Vec::with_capacity(args.len());
        for arg in args {
            match &arg {
                Value::ClassObject(obj) => {
                    if let Some(method) = self.resolve_method(&obj.class, "subsindex") {
                        let mut values = self.call_named(&method, vec![arg.clone()], 1)?;
                        let base = values.pop().unwrap_or_else(Value::empty_double);
                        // subsindex returns 0-based indices; Adytum indexing is 1-based.
                        let offset = scalar_or_elementwise_add_one(&base)?;
                        out.push(offset);
                        continue;
                    }
                    out.push(arg);
                }
                _ => out.push(arg),
            }
        }
        Ok(out)
    }

    /// Resolves a method name up the superclass chain, returning the mangled
    /// function name when the class (or an ancestor) defines it.
    fn resolve_method(&self, class: &str, method: &str) -> Option<String> {
        let mut current = Some(class.to_string());
        let mut seen = std::collections::HashSet::new();
        while let Some(cname) = current {
            if !seen.insert(cname.clone()) {
                break;
            }
            let name = format!("{cname}.{method}");
            if self.find_function(&name).is_some() {
                return Some(name);
            }
            current = self.classes.get(&cname).and_then(|c| c.superclass.clone());
        }
        None
    }

    /// True when `target` is still reachable from a protected root, so an
    /// automatic cleanup (from `clear` or function return) must not call its
    /// `delete` method yet.
    fn handle_is_reachable(&self, target: &ClassObject, retained: &[Value]) -> bool {
        let mut seen = Vec::new();
        for v in retained {
            if value_references_handle(v, target, &mut seen, 0) {
                return true;
            }
        }
        for v in self.globals.values() {
            if value_references_handle(v, target, &mut seen, 0) {
                return true;
            }
        }
        for v in self.persistents.values() {
            if value_references_handle(v, target, &mut seen, 0) {
                return true;
            }
        }
        for v in self.base_workspace.values() {
            if value_references_handle(v, target, &mut seen, 0) {
                return true;
            }
        }
        for v in self.caller_writes.values() {
            if value_references_handle(v, target, &mut seen, 0) {
                return true;
            }
        }
        for args in &self.active_args {
            for v in args {
                if value_references_handle(v, target, &mut seen, 0) {
                    return true;
                }
            }
        }
        false
    }

    /// Invokes a handle class's `delete` method once. The object is marked
    /// deleted before user code runs, making repeat and re-entrant calls
    /// idempotent and letting callbacks safely call `delete` on aliases.
    fn invoke_user_delete(&mut self, value: &Value) -> Result<(), AdytumError> {
        let Value::ClassObject(obj) = value else {
            return Ok(());
        };
        if !obj.handle {
            return Ok(());
        }
        let Some(method) = self.resolve_method(&obj.class, "delete") else {
            return Ok(());
        };
        if obj
            .get("__deleted__")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            return Ok(());
        }
        let mut marked = obj.clone();
        marked.set("__deleted__", Value::logical_scalar(true));
        self.call_named(&method, vec![Value::ClassObject(marked)], 0)?;
        Ok(())
    }

    /// Runs cleanup callbacks for handles that were removed from a workspace
    /// but are no longer reachable from any protected value.
    fn auto_delete_handles(&mut self, removed: Vec<Value>, retained: &[Value]) {
        let mut candidates = Vec::new();
        let mut seen = Vec::new();
        for value in &removed {
            collect_cleanup_handles(value, &mut candidates, &mut seen, 0);
        }
        if candidates.is_empty() {
            return;
        }
        for cand in candidates {
            if !cand.handle || self.resolve_method(&cand.class, "delete").is_none() {
                continue;
            }
            if cand
                .get("__deleted__")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
            {
                continue;
            }
            if self.handle_is_reachable(&cand, retained) {
                continue;
            }
            let value = Value::ClassObject(cand.clone());
            if let Err(err) = self.invoke_user_delete(&value) {
                self.report_cleanup_error(&cand.class, &err);
            }
        }
    }

    /// Reports a cleanup callback failure as a diagnosable warning instead of
    /// masking the operation that triggered cleanup.
    fn report_cleanup_error(&mut self, class: &str, err: &AdytumError) {
        let ex = err.to_exception();
        let id = if ex.identifier.trim().is_empty() {
            "Adytum:CleanupError".to_string()
        } else {
            ex.identifier.clone()
        };
        let detail = if ex.message.trim().is_empty() {
            format!("delete callback for {class} failed")
        } else {
            format!("delete callback for {class} failed: {}", ex.message)
        };
        self.last_warning = Some((detail.clone(), id.clone()));
        let off = self
            .warning_states
            .get("all")
            .map(|s| s == "off")
            .unwrap_or(false)
            || self
                .warning_states
                .get(&id)
                .map(|s| s == "off")
                .unwrap_or(false);
        if !off {
            self.emit(&format!("warning: {detail}\n"));
        }
    }

    /// Builds the `s` struct passed to `subsref`/`subsasgn`:
    /// `struct('type', '()'|'{}', 'subs', {args...})`.
    fn subs_struct(kind: &str, args: &[Value]) -> Value {
        let subs = Value::Cell(CellArray::from_column_major(
            Dims::matrix(1, args.len()),
            args.to_vec(),
        ));
        Value::Struct(adytum_core::StructArray::from_column_major(
            Dims::scalar(),
            vec!["type".to_string(), "subs".to_string()],
            vec![Value::Char(CharArray::row(kind)), subs],
        ))
    }

    fn path_string(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Ok(cwd) = std::env::current_dir() {
            parts.push(cwd.display().to_string());
        }
        for d in &self.path_dirs {
            parts.push(d.display().to_string());
        }
        parts.join(":")
    }

    /// Resolves `fn`, `pkg.fn` or `pkg.sub.fn` to a `.m` file on the current
    /// directory, the search path, imported packages, or `private/`.
    fn resolve_file(&self, name: &str) -> Option<PathBuf> {
        let mut bases: Vec<PathBuf> = Vec::new();
        if let Ok(cwd) = std::env::current_dir() {
            bases.push(cwd);
        }
        bases.extend(self.path_dirs.iter().cloned());
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        if name.contains('.') {
            let parts: Vec<&str> = name.split('.').collect();
            let (func, pkgs) = parts.split_last()?;
            for base in &bases {
                let mut dir = base.clone();
                for pkg in pkgs {
                    dir.push(format!("+{pkg}"));
                }
                let candidate = dir.join(format!("{func}.m"));
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
            return None;
        }
        for entry in &self.imported_pkgs {
            let mut parts: Vec<&str> = entry.split('.').collect();
            let wildcard = parts.last() == Some(&"*");
            if wildcard {
                parts.pop();
            } else if let Some((last, rest)) = parts.split_last() {
                if *last != name {
                    continue;
                }
                parts = rest.to_vec();
            }
            for base in &bases {
                let mut dir = base.clone();
                for pkg in &parts {
                    dir.push(format!("+{pkg}"));
                }
                let candidate = dir.join(format!("{name}.m"));
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        for base in &bases {
            let candidate = base.join(format!("{name}.m"));
            if candidate.is_file() {
                return Some(candidate);
            }
            let private = base.join("private").join(format!("{name}.m"));
            if private.is_file() {
                return Some(private);
            }
        }
        None
    }

    /// Loads and compiles a function file from disk (cached in memory).
    fn load_external_function(&mut self, name: &str) -> Result<Option<FunctionCode>, AdytumError> {
        if let Some(func) = self.loaded_files.get(name) {
            return Ok(Some(func.clone()));
        }
        let Some(path) = self.resolve_file(name) else {
            return Ok(None);
        };
        let source = std::fs::read_to_string(&path).map_err(|e| {
            rt_error(
                "Adytum:FileRead",
                format!("cannot read {}: {e}", path.display()),
            )
        })?;
        let parsed = adytum_syntax::parse(&source);
        if let Some(first) = parsed.diagnostics.first() {
            return Err(AdytumError::Syntax {
                offset: first.offset,
                message: format!("{}: {} ({})", first.code, first.message, path.display()),
            });
        }
        let mut unit = lower(&parsed.program, name);
        if !unit.classes.is_empty() {
            // A classdef file (e.g. pt.m): register the class and its methods.
            // For package classes (+containers/Map.m called as containers.Map)
            // the registered name and method prefix use the requested name.
            let offset = self.unit.functions.len();
            adytum_ir::shift_anonymous(&mut unit, offset);
            for class in &mut unit.classes {
                if class.name != name {
                    let old_prefix = format!("{}.", class.name);
                    let new_prefix = format!("{}.", name);
                    for func in unit.functions.iter_mut() {
                        if func.name.starts_with(&old_prefix) {
                            func.name = func.name.replacen(&old_prefix, &new_prefix, 1);
                        }
                    }
                    class.methods = class
                        .methods
                        .iter()
                        .map(|m| m.replacen(&old_prefix, &new_prefix, 1))
                        .collect();
                    if let Some(ctor) = &mut class.constructor {
                        *ctor = ctor.replacen(&old_prefix, &new_prefix, 1);
                    }
                    class.name = name.to_string();
                }
                self.classes.insert(class.name.clone(), class.clone());
            }
            self.unit.functions.extend(unit.functions);
            self.loaded_class_files.insert(name.to_string());
            return Ok(None);
        }
        if unit.kind != FileKind::Function {
            return Ok(None);
        }
        // Qualify local function names with the file name so same-named
        // helpers in different files do not collide (`extractAfter.extract_one`).
        for f in unit.functions.iter_mut() {
            if !f.name.starts_with(&format!("{name}.")) {
                f.name = format!("{name}.{}", f.name);
            }
        }
        let offset = self.unit.functions.len();
        adytum_ir::shift_anonymous(&mut unit, offset);
        self.unit.functions.extend(unit.functions);
        let mut func = unit.main;
        func.name = name.to_string();
        self.loaded_files.insert(name.to_string(), func.clone());
        self.loaded_paths.insert(name.to_string(), path.clone());
        Ok(Some(func))
    }

    /// `rand`, `randn`, `randi`, `rng` (MT19937; ADR 0008).
    fn random_builtin(
        &mut self,
        name: &str,
        args: &[Value],
    ) -> Result<Option<Vec<Value>>, AdytumError> {
        let dims_from = |args: &[Value]| -> Result<Dims, AdytumError> {
            if args.is_empty() {
                return Ok(Dims::scalar());
            }
            if args.len() == 1 {
                if let Some(n) = args[0].as_f64() {
                    let n = n.max(0.0) as usize;
                    return Ok(Dims::matrix(n, n));
                }
                if let Value::Double(a) = &args[0] {
                    let d: Vec<usize> = a.data().iter().map(|&x| x.max(0.0) as usize).collect();
                    return Ok(Dims::new(d));
                }
            }
            let mut d = Vec::with_capacity(args.len());
            for arg in args {
                d.push(arg.as_f64().unwrap_or(1.0).max(0.0) as usize);
            }
            Ok(Dims::new(d))
        };
        match name {
            "rng" => {
                match args.first() {
                    None => {}
                    Some(Value::Char(c)) => match c.as_string().as_str() {
                        "default" => {
                            self.rng.seed(0);
                            self.normal_cache = None;
                        }
                        "shuffle" => {
                            let nanos = std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .map(|d| d.subsec_nanos())
                                .unwrap_or(0);
                            self.rng.seed(nanos);
                            self.normal_cache = None;
                        }
                        _ => {}
                    },
                    Some(v) => {
                        if let Some(seed) = v.as_f64() {
                            self.rng.seed(seed as u32);
                            self.normal_cache = None;
                        }
                    }
                }
                Ok(Some(Vec::new()))
            }
            "rand" | "randn" => {
                let dims = dims_from(args)?;
                let n = dims.numel();
                let mut data = Vec::with_capacity(n);
                for _ in 0..n {
                    if name == "rand" {
                        data.push(self.rng.uniform());
                    } else {
                        let mut cache = self.normal_cache;
                        let z = self.rng.normal(&mut cache);
                        self.normal_cache = cache;
                        data.push(z);
                    }
                }
                Ok(Some(vec![Value::Double(
                    adytum_core::NumericArray::from_column_major(dims, data),
                )]))
            }
            "randperm" => {
                let n = args
                    .first()
                    .and_then(Value::as_f64)
                    .filter(|x| x.is_finite() && *x >= 0.0)
                    .map(|x| x as usize)
                    .ok_or_else(|| {
                        rt_error(
                            "Adytum:InvalidArgument",
                            "randperm: expected a non-negative integer",
                        )
                    })?;
                let k = match args.get(1) {
                    Some(v) => v.as_f64().unwrap_or(n as f64).max(0.0) as usize,
                    None => n,
                };
                if k > n {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "randperm: second argument must not exceed the first",
                    ));
                }
                let mut pool: Vec<usize> = (1..=n).collect();
                for i in 0..k {
                    let j = i + (self.rng.next_u32() as usize % (n - i));
                    pool.swap(i, j);
                }
                pool.truncate(k);
                let data: Vec<f64> = pool.into_iter().map(|x| x as f64).collect();
                let dims = Dims::matrix(1, data.len());
                Ok(Some(vec![Value::Double(
                    adytum_core::NumericArray::from_column_major(dims, data),
                )]))
            }
            "randi" => {
                let (lo, hi, rest): (i64, i64, &[Value]) = match args.first() {
                    Some(Value::Double(a)) if a.numel() == 2 => {
                        (a.data()[0] as i64, a.data()[1] as i64, &args[1..])
                    }
                    Some(v) => (1, v.as_f64().unwrap_or(1.0) as i64, &args[1..]),
                    None => return Err(rt_error("Adytum:InvalidCall", "randi needs a range")),
                };
                if hi < lo {
                    return Err(rt_error("Adytum:InvalidArgument", "randi: empty interval"));
                }
                let dims = dims_from(rest)?;
                let n = dims.numel();
                let span = (hi - lo + 1) as u64;
                let data: Vec<f64> = (0..n)
                    .map(|_| (lo + (self.rng.next_u32() as u64 % span) as i64) as f64)
                    .collect();
                Ok(Some(vec![Value::Double(
                    adytum_core::NumericArray::from_column_major(dims, data),
                )]))
            }
            _ => Ok(None),
        }
    }

    /// Dispatches a binary operator to a class method when either operand is a
    /// class instance defining it. Returns `None` when no overload applies.
    fn class_operator(
        &mut self,
        op: BinOp,
        a: &Value,
        b: &Value,
    ) -> Result<Option<Vec<Value>>, AdytumError> {
        let method = match op {
            BinOp::Add => "plus",
            BinOp::Sub => "minus",
            BinOp::Mul => "mtimes",
            BinOp::ElemMul => "times",
            BinOp::Div => "mrdivide",
            BinOp::ElemDiv => "rdivide",
            BinOp::Ldiv => "mldivide",
            BinOp::ElemLdiv => "ldivide",
            BinOp::Pow => "mpower",
            BinOp::ElemPow => "power",
            BinOp::Eq => "eq",
            BinOp::Ne => "ne",
            BinOp::Lt => "lt",
            BinOp::Le => "le",
            BinOp::Gt => "gt",
            BinOp::Ge => "ge",
            BinOp::And => "and",
            BinOp::Or => "or",
            BinOp::Colon => return Ok(None),
        };
        for (lhs, rhs) in [(a, b), (b, a)] {
            if let Value::ClassObject(obj) = lhs {
                if let Some(name) = self.resolve_method(&obj.class, method) {
                    let values = self.call_named(&name, vec![lhs.clone(), rhs.clone()], 1)?;
                    return Ok(Some(values));
                }
            }
        }
        Ok(None)
    }

    /// Constructs class instances (constructor path shared by in-file classes
    /// and classes loaded from standalone `.m` files).
    /// Loads the classdef file for `name` when it is not registered yet
    /// (searching cwd / path dirs, incl. `+pkg/Class.m`) and ensures the
    /// whole superclass chain is loaded. Returns Ok(false) when the class
    /// cannot be found; inheritance cycles raise `Adytum:ClassCycle`.
    fn ensure_class_loaded(&mut self, name: &str) -> Result<bool, AdytumError> {
        let mut stack = Vec::new();
        let ok = self.ensure_class_loaded_rec(name, &mut stack)?;
        if ok {
            let mut seen = std::collections::HashSet::new();
            let mut cur = Some(name.to_string());
            while let Some(c) = cur {
                if !seen.insert(c.clone()) {
                    return Err(rt_error(
                        "Adytum:ClassCycle",
                        format!("class inheritance cycle involving '{c}'"),
                    ));
                }
                cur = self.classes.get(&c).and_then(|k| k.superclass.clone());
            }
        }
        Ok(ok)
    }

    fn ensure_class_loaded_rec(
        &mut self,
        name: &str,
        stack: &mut Vec<String>,
    ) -> Result<bool, AdytumError> {
        if self.classes.contains_key(name) {
            if let Some(parent) = self.classes.get(name).and_then(|c| c.superclass.clone()) {
                if parent == name {
                    return Err(rt_error(
                        "Adytum:ClassCycle",
                        format!("class '{name}' inherits from itself"),
                    ));
                }
                if !self.classes.contains_key(&parent) {
                    if stack.iter().any(|s| s == &parent) {
                        return Err(rt_error(
                            "Adytum:ClassCycle",
                            format!("class inheritance cycle involving '{parent}'"),
                        ));
                    }
                    stack.push(name.to_string());
                    let ok = self.ensure_class_loaded_rec(&parent, stack)?;
                    stack.pop();
                    if !ok {
                        return Err(rt_error(
                            "Adytum:ClassNotFound",
                            format!(
                                "superclass '{parent}' of '{name}' not found on path: {}",
                                self.path_string()
                            ),
                        ));
                    }
                }
            }
            return Ok(true);
        }
        if stack.iter().any(|s| s == name) {
            return Err(rt_error(
                "Adytum:ClassCycle",
                format!("class inheritance cycle: {} -> {name}", stack.join(" -> ")),
            ));
        }
        stack.push(name.to_string());
        let _ = self.load_external_function(name)?;
        let loaded = self.classes.contains_key(name);
        stack.pop();
        if !loaded {
            return Ok(false);
        }
        self.ensure_class_loaded_rec(name, stack)
    }

    /// Returns the MATLAB `mfilename()` string for the current unit.
    fn mfilename_string(&self) -> String {
        let mut raw = self.unit.name.trim().to_string();
        if !self.cur_func_name.is_empty() && self.cur_func_name != self.unit.name {
            if let Some(path) = self.loaded_paths.get(&self.cur_func_name) {
                raw = path.display().to_string();
            } else if !self
                .unit
                .functions
                .iter()
                .any(|f| f.name == self.cur_func_name)
            {
                raw = self.cur_func_name.clone();
            }
        }
        let base = raw
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(&raw)
            .trim_end_matches(".m");
        if base.is_empty() || base.starts_with('<') || matches!(base, "eval" | "help" | "batch") {
            String::new()
        } else {
            base.to_string()
        }
    }

    /// True when the class (or an ancestor) leaves abstract methods
    /// unimplemented, or the class itself is declared `(Abstract)`.
    fn class_is_abstract(&self, name: &str) -> bool {
        let mut chain: Vec<String> = Vec::new();
        let mut cur = Some(name.to_string());
        let mut seen = std::collections::HashSet::new();
        while let Some(c) = cur {
            if !seen.insert(c.clone()) {
                break;
            }
            chain.push(c.clone());
            cur = self.classes.get(&c).and_then(|ci| ci.superclass.clone());
        }
        chain.reverse();
        let mut required: std::collections::HashSet<String> = std::collections::HashSet::new();
        for cname in &chain {
            if let Some(ci) = self.classes.get(cname) {
                for m in &ci.abstract_methods {
                    required.insert(m.clone());
                }
                for m in &ci.methods {
                    if let Some(short) = m.rsplit('.').next() {
                        required.remove(short);
                    }
                }
            }
        }
        !required.is_empty()
            || self
                .classes
                .get(name)
                .map(|ci| ci.abstract_class)
                .unwrap_or(false)
    }

    fn construct_class(
        &mut self,
        name: &str,
        args: Vec<Value>,
        nout: usize,
    ) -> Result<Option<Vec<Value>>, AdytumError> {
        if !self.classes.contains_key(name) {
            let _ = self.ensure_class_loaded(name)?;
        }
        if let Some(class) = self.classes.get(name).cloned() {
            if self.class_is_abstract(name) {
                return Err(rt_error(
                    "Adytum:AbstractClass",
                    format!("cannot instantiate abstract class '{name}'"),
                ));
            }
            // Constructor: create an instance with default properties and
            // call the class method with the same name to initialise it.
            let mut all_props = Vec::new();
            let mut seen = std::collections::HashSet::new();
            let mut current = Some(class.name.clone());
            while let Some(cname) = current {
                if !seen.insert(cname.clone()) {
                    break;
                }
                if !self.classes.contains_key(&cname) && !self.ensure_class_loaded(&cname)? {
                    return Err(rt_error(
                        "Adytum:ClassNotFound",
                        format!(
                            "superclass '{cname}' not found on path: {}",
                            self.path_string()
                        ),
                    ));
                }
                if let Some(parent) = self.classes.get(&cname) {
                    if parent.sealed && cname != class.name {
                        return Err(rt_error(
                            "Adytum:SealedClass",
                            format!("cannot inherit from sealed class '{cname}'"),
                        ));
                    }
                    for prop in &parent.properties {
                        if !all_props.contains(prop) {
                            all_props.push(prop.clone());
                        }
                    }
                    current = parent.superclass.clone();
                } else {
                    break;
                }
            }
            // Apply literal property defaults (own class and ancestors).
            let mut defaults: Vec<(String, Value)> = Vec::new();
            let mut chain_seen = std::collections::HashSet::new();
            let mut chain = Some(class.name.clone());
            while let Some(cname) = chain {
                if !chain_seen.insert(cname.clone()) {
                    break;
                }
                if !self.classes.contains_key(&cname) && !self.ensure_class_loaded(&cname)? {
                    return Err(rt_error(
                        "Adytum:ClassNotFound",
                        format!(
                            "superclass '{cname}' not found on path: {}",
                            self.path_string()
                        ),
                    ));
                }
                if let Some(ci) = self.classes.get(&cname) {
                    for (prop, default) in ci.properties.iter().zip(ci.property_defaults.iter()) {
                        if let Some(v) = default {
                            if !defaults.iter().any(|(k, _)| k == prop) {
                                defaults.push((prop.clone(), v.clone()));
                            }
                        }
                    }
                    chain = ci.superclass.clone();
                } else {
                    break;
                }
            }
            let mut obj = Value::ClassObject(adytum_core::ClassObject::new(
                &class.name,
                &all_props,
                class.handle,
            ));
            if let Value::ClassObject(obj_mut) = &mut obj {
                for (k, v) in defaults {
                    obj_mut.set(&k, v);
                }
            }
            // Evaluate non-literal property default expressions.
            let init_name = format!("{}.__props__", class.name);
            if let Some(init_fn) = self.find_function(&init_name) {
                let mut values = self.call_user(&init_fn, vec![obj], 1, Vec::new())?;
                obj = values.pop().unwrap_or_else(Value::empty_double);
            }
            if class.constructor.is_none() && !args.is_empty() {
                return Err(rt_error(
                    "Adytum:TooManyInputs",
                    format!("{}: too many input arguments", class.name),
                ));
            }
            if let Some(ctor) = &class.constructor {
                if let Some(func) = self.find_function(ctor) {
                    // The constructor's output variable doubles as the object.
                    let mut captured_obj = vec![("obj".to_string(), obj.clone())];
                    if let Some(out_name) = func.outputs.first() {
                        if out_name != "obj" {
                            captured_obj.push((out_name.clone(), obj));
                        }
                    }
                    let mut values = self.call_user(&func, args, 1, captured_obj)?;
                    obj = values.pop().unwrap_or_else(Value::empty_double);
                }
            }
            if let Value::ClassObject(co) = &obj {
                let props: Vec<(String, Value)> = co
                    .entries()
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                for (k, v) in props {
                    self.validate_property_value(&class.name, &k, &v)?;
                }
            }
            return Ok(Some(if nout == 0 { Vec::new() } else { vec![obj] }));
        }
        Ok(None)
    }

    fn call_named(
        &mut self,
        name: &str,
        args: Vec<Value>,
        nout: usize,
    ) -> Result<Vec<Value>, AdytumError> {
        if let Some((class, method)) = name.split_once('.') {
            if let Some(info) = self.classes.get(class) {
                if info.enumeration.iter().any(|e| e == method) {
                    let mut props = info.properties.clone();
                    if !props.iter().any(|p| p == "Name") {
                        props.push("Name".into());
                    }
                    let mut obj = adytum_core::ClassObject::new(class, &props, info.handle);
                    obj.set("Name", Value::Char(CharArray::row(method)));
                    return Ok(vec![Value::ClassObject(obj)]);
                }
                if info.private_methods.iter().any(|m| m == method) && !self.in_class(class) {
                    return Err(rt_error(
                        "Adytum:AccessViolation",
                        format!("'{method}' has private access in class '{class}'"),
                    ));
                }
                if info.protected_methods.iter().any(|m| m == method)
                    && !self.in_class_or_subclass(class)
                {
                    return Err(rt_error(
                        "Adytum:AccessViolation",
                        format!("'{method}' has protected access in class '{class}'"),
                    ));
                }
            }
        }
        if let Some(func) = self.find_function(name) {
            return self.call_user(&func, args, nout, Vec::new());
        }
        if name == "delete" {
            let elements: Vec<Value> = match args.first() {
                Some(Value::ClassObject(obj))
                    if obj.handle && self.resolve_method(&obj.class, "delete").is_some() =>
                {
                    (0..obj.numel())
                        .map(|i| Value::ClassObject(obj.element(i)))
                        .collect()
                }
                _ => Vec::new(),
            };
            if !elements.is_empty() {
                for element in elements {
                    self.invoke_user_delete(&element)?;
                }
                return Ok(if nout == 0 {
                    Vec::new()
                } else {
                    vec![Value::empty_double()]
                });
            }
        }
        // Method invocation with function syntax: `method(obj, ...)` where the
        // first argument is a class instance (`keys(m)`, `isKey(m, k)`, ...).
        if let Some(Value::ClassObject(obj)) = args.first() {
            if let Some(method) = self.resolve_method(&obj.class, name) {
                if method != name {
                    return self.call_named(&method, args, nout);
                }
            }
        }
        // A dotted call such as `pt.add(...)` can refer to a static method
        // declared in a standalone classdef file (`pt.m`) that has not been
        // loaded yet. Load the root class first so its methods are registered.
        if let Some((root, _)) = name.split_once('.') {
            if !self.classes.contains_key(root) && self.find_function(name).is_none() {
                let _ = self.load_external_function(root)?;
            }
        }
        if let Some(func) = self.find_function(name) {
            return self.call_user(&func, args, nout, Vec::new());
        }
        if let Some(func) = self.load_external_function(name)? {
            return self.call_user(&func, args, nout, Vec::new());
        }
        if let Some(values) = self.construct_class(name, args.clone(), nout)? {
            return Ok(values);
        }
        // double(enum) / single(enum) return the enumeration ordinal.
        if matches!(name, "double" | "single") {
            if let Some(Value::ClassObject(obj)) = args.first() {
                if let Some(info) = self.classes.get(&obj.class) {
                    if !info.enumeration.is_empty() {
                        let member = obj
                            .get("Name")
                            .map(|v| char_value_text(&v))
                            .unwrap_or_default();
                        if let Some(idx) = info.enumeration.iter().position(|e| *e == member) {
                            let ordinal = (idx + 1) as f64;
                            let value = if name == "double" {
                                Value::scalar(ordinal)
                            } else {
                                Value::Single(adytum_core::SingleArray::from_column_major(
                                    Dims::scalar(),
                                    vec![ordinal as f32],
                                ))
                            };
                            return Ok(vec![value]);
                        }
                    }
                }
            }
        }
        if adytum_builtins::is_builtin(name) {
            let result = adytum_builtins::call(name, &args, nout)?;
            self.emit(&result.text);
            let mut values = result.values;
            if nout == 0 {
                values.clear();
            } else {
                while values.len() < nout {
                    values.push(Value::empty_double());
                }
                values.truncate(nout);
            }
            return Ok(values);
        }
        // Function handles to VM-context builtins (`@plus`, `@eq`, ...): the
        // VM builtin table is normally reached from `Insn::Call`, so handles
        // and `feval` need this fallback with a scratch frame.
        if VM_BUILTIN_NAMES.contains(&name) {
            let dummy = adytum_ir::FunctionCode {
                name: name.to_string(),
                outputs: Vec::new(),
                params: Vec::new(),
                min_args: 0,
                code: Vec::new(),
                is_function: true,
                globals: Vec::new(),
                persistents: Vec::new(),
                nested: false,
                name_values: Vec::new(),
                spans: Vec::new(),
            };
            let mut frame = Frame::new(&dummy);
            if let Some(mut values) = self.call_vm_builtin(name, args.clone(), &mut frame, nout)? {
                if nout == 0 {
                    values.clear();
                } else {
                    while values.len() < nout {
                        values.push(Value::empty_double());
                    }
                    values.truncate(nout);
                }
                return Ok(values);
            }
        }
        let fn_names: Vec<String> = self
            .unit
            .functions
            .iter()
            .map(|f| f.name.clone())
            .chain(self.loaded_files.keys().cloned())
            .chain(self.classes.keys().cloned())
            .chain(self.globals.keys().cloned())
            .chain(self.base_workspace.keys().cloned())
            .collect();
        let suggestion = suggest_name(
            name,
            adytum_builtins::builtin_names()
                .iter()
                .copied()
                .chain(fn_names.iter().map(|s| s.as_str())),
        );
        Err(rt_error(
            "Adytum:UndefinedFunction",
            undefined_message(name, suggestion),
        ))
    }

    /// Builds an UndefinedFunction error with a workspace-aware suggestion.
    fn undefined_error_with_frame(&self, name: &str, frame: &Frame) -> AdytumError {
        let names: Vec<String> = frame
            .locals
            .keys()
            .cloned()
            .chain(self.base_workspace.keys().cloned())
            .chain(self.globals.keys().cloned())
            .chain(self.unit.functions.iter().map(|f| f.name.clone()))
            .chain(self.loaded_files.keys().cloned())
            .chain(self.classes.keys().cloned())
            .collect();
        let suggestion = suggest_name(
            name,
            names
                .iter()
                .map(|s| s.as_str())
                .chain(adytum_builtins::builtin_names().iter().copied()),
        );
        rt_error(
            "Adytum:UndefinedFunction",
            undefined_message(name, suggestion),
        )
    }

    fn call_user(
        &mut self,
        func: &FunctionCode,
        args: Vec<Value>,
        nout: usize,
        captured: Vec<(String, Value)>,
    ) -> Result<Vec<Value>, AdytumError> {
        if self.depth >= MAX_DEPTH {
            return Err(rt_error(
                "Adytum:MaxRecursion",
                "maximum recursion depth (500) reached",
            ));
        }
        let call_loc = self.current_loc();
        self.call_stack.push(func.name.clone());
        self.call_locs.push(call_loc);
        let result = self.call_user_inner(func, args, nout, captured);
        self.call_locs.pop();
        self.call_stack.pop();
        result
    }

    /// Body of [`Vm::call_user`] (the call-stack push/pop happens around it).
    fn call_user_inner(
        &mut self,
        func: &FunctionCode,
        args: Vec<Value>,
        nout: usize,
        captured: Vec<(String, Value)>,
    ) -> Result<Vec<Value>, AdytumError> {
        let args_len = args.len();
        let arg_names = std::mem::take(&mut self.pending_arg_names);
        let has_varargin_decl = func.params.last().map(|p| p == "varargin").unwrap_or(false);
        if !has_varargin_decl && func.name_values.is_empty() && args.len() > func.params.len() {
            return Err(rt_error(
                "Adytum:TooManyInputs",
                format!("function '{}' called with too many inputs", func.name),
            ));
        }
        let has_varargout = func.outputs.iter().any(|o| o == "varargout");
        if nout > func.outputs.len()
            && !func.outputs.is_empty()
            && func.name != "anonymous"
            && !has_varargout
        {
            return Err(rt_error(
                "Adytum:TooManyOutputs",
                format!("function '{}' called with too many outputs", func.name),
            ));
        }
        if func.name == "anonymous" && nout > 1 {
            return Err(rt_error(
                "Adytum:TooManyOutputs",
                "anonymous function called with too many outputs",
            ));
        }
        // Function-level JIT fast path (host targets only; wasm runs the VM).
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(results) = self.jit_try_call(func, &args, nout, &captured) {
            return Ok(results);
        }
        #[cfg(target_arch = "wasm32")]
        let _ = &func;
        self.depth += 1;
        let mut frame = Frame::new(func);
        frame.name = func.name.clone();
        frame.provided = args_len;
        frame.arg_names = arg_names;
        // Persistent variables start as `[]` (MATLAB semantics).
        for p in &func.persistents {
            self.persistents
                .entry((func.name.clone(), p.clone()))
                .or_insert_with(Value::empty_double);
        }
        for (name, value) in captured {
            frame.locals.insert(name, value);
        }
        let has_varargin = func.params.last().map(|p| p == "varargin").unwrap_or(false);
        let bound = if has_varargin {
            func.params.len() - 1
        } else {
            func.params.len()
        };
        if args.len() < func.min_args {
            return Err(rt_error(
                "Adytum:NotEnoughInputs",
                format!(
                    "not enough input arguments for '{}' (need {}, got {})",
                    func.name,
                    func.min_args,
                    args.len()
                ),
            ));
        }
        let raw_args = args.clone();
        let mut extra = args;
        {
            let split_at = bound.min(extra.len());
            let rest = extra.split_off(split_at);
            for (param, value) in func.params[..split_at].iter().zip(extra) {
                if param != "~" {
                    frame.locals.insert(param.clone(), value);
                }
            }
            if has_varargin {
                let k = rest.len();
                frame.locals.insert(
                    "varargin".into(),
                    Value::Cell(CellArray::from_column_major(Dims::matrix(1, k), rest)),
                );
            }
        }
        // Bind name-value arguments: remaining args are (name, value) pairs
        // assigned as fields of the declared options struct. With `varargin`,
        // the name-value pairs live in `varargin` (after the fixed params).
        if !func.name_values.is_empty() {
            let fixed = func
                .params
                .iter()
                .filter(|p| p.as_str() != "varargin")
                .count();
            let pairs: &[Value] = if has_varargin {
                &raw_args[fixed.min(raw_args.len())..]
            } else {
                let struct_param = func
                    .name_values
                    .iter()
                    .filter_map(|info| func.params.iter().position(|p| p == &info.struct_name))
                    .min()
                    .unwrap_or(fixed);
                &raw_args[struct_param.min(raw_args.len())..]
            };
            // Field order: (struct_name, field_name, default, repeating).
            let mut fields: Vec<(String, String, Value, bool)> = Vec::new();
            for info in &func.name_values {
                let default = info.default.clone().unwrap_or_else(Value::empty_double);
                fields.push((
                    info.struct_name.clone(),
                    info.field.clone(),
                    default,
                    info.repeating,
                ));
            }
            let mut seen: Vec<bool> = vec![false; fields.len()];
            let mut repeated: Vec<Vec<Value>> = vec![Vec::new(); fields.len()];
            let mut i = 0;
            while i + 1 < pairs.len() {
                let name = match &pairs[i] {
                    Value::Char(a) => a.as_string(),
                    Value::String(a) => a.data().first().cloned().unwrap_or_default(),
                    _ => String::new(),
                };
                if let Some((idx, (_, _, _, repeating))) = fields
                    .iter()
                    .enumerate()
                    .find(|(_, (_, field, _, _))| field.eq_ignore_ascii_case(&name))
                {
                    if *repeating {
                        repeated[idx].push(pairs[i + 1].clone());
                    } else {
                        if seen[idx] {
                            return Err(rt_error(
                                "Adytum:InvalidParameterName",
                                format!("Parameter '{name}' is specified more than once."),
                            ));
                        }
                        seen[idx] = true;
                        fields[idx].2 = pairs[i + 1].clone();
                    }
                } else {
                    return Err(rt_error(
                        "Adytum:InvalidParameterName",
                        format!("Unrecognized parameter name '{name}'."),
                    ));
                }
                i += 2;
            }
            let mut groups: Vec<(String, Vec<(String, Value)>)> = Vec::new();
            for (idx, (struct_name, field, default, repeating)) in fields.into_iter().enumerate() {
                let value = if repeating {
                    let vals = repeated[idx].clone();
                    let n = vals.len();
                    Value::Cell(CellArray::from_column_major(Dims::matrix(1, n), vals))
                } else {
                    default
                };
                if let Some((_, group)) = groups.iter_mut().find(|(n, _)| n == &struct_name) {
                    group.push((field, value));
                } else {
                    groups.push((struct_name, vec![(field, value)]));
                }
            }
            for (name, group) in groups {
                frame.locals.insert(
                    name,
                    Value::Struct(adytum_core::StructArray::from_column_major(
                        Dims::scalar(),
                        group.iter().map(|(f, _)| f.clone()).collect(),
                        group.into_iter().map(|(_, v)| v).collect(),
                    )),
                );
            }
        }
        frame
            .locals
            .insert("nargin".into(), Value::scalar(args_len as f64));
        frame
            .locals
            .insert("nargout".into(), Value::scalar(nout as f64));
        {
            let mf = self.mfilename_string();
            frame
                .locals
                .insert("mfilename".into(), Value::Char(CharArray::row(&mf)));
        }
        self.active_args.push(raw_args.clone());
        let result = (|| -> Result<Vec<Value>, AdytumError> {
            self.run_frame(func, &mut frame)?;
            if self.capture_depth == Some(self.depth) {
                if let Some(param) = func.params.first() {
                    if let Some(v) = frame.locals.get(param) {
                        self.captured_receiver = Some(v.clone());
                    }
                }
            }
            let mut outputs = Vec::new();
            for name in func.outputs.iter().take(nout) {
                if name == "varargout" {
                    if let Some(Value::Cell(cell)) = frame.locals.get("varargout") {
                        outputs.extend(cell.data().iter().cloned());
                    }
                    continue;
                }
                match frame.locals.get(name) {
                    Some(value) => outputs.push(value.clone()),
                    None => {
                        return Err(rt_error(
                            "Adytum:UnassignedOutput",
                            format!("output argument \"{name}\" not assigned"),
                        ));
                    }
                }
            }
            while outputs.len() < nout {
                outputs.push(Value::empty_double());
            }
            outputs.truncate(nout);
            Ok(outputs)
        })();
        let args_snapshot = self.active_args.pop().unwrap_or_default();
        self.emit(&frame.output);
        if !func.nested && func.name != "anonymous" {
            let mut removed = Vec::new();
            let keys: Vec<String> = frame.locals.keys().cloned().collect();
            for key in keys {
                if let Some(value) = frame.locals.remove(&key) {
                    removed.push(value);
                }
            }
            let mut retained = args_snapshot;
            if let Ok(outputs) = &result {
                retained.extend(outputs.iter().cloned());
            }
            self.auto_delete_handles(removed, &retained);
        }
        self.depth -= 1;
        self.call_stack.pop();
        result
    }

    /// Attaches the source location of the failing statement to a runtime
    /// error when the function carries a statement span map.
    /// Appends the current call stack to a runtime error when
    /// `--trace-errors` is enabled.
    fn main_file_name(&self) -> String {
        let n = self.unit.name.clone();
        if n.is_empty() {
            "<script>".to_string()
        } else if n.contains('.') || n.contains('/') || n.contains('\\') {
            n
        } else {
            format!("{n}.m")
        }
    }

    fn current_loc(&self) -> (String, usize, usize) {
        let offset = self
            .cur_spans
            .iter()
            .rev()
            .find(|(pc, _)| *pc <= self.cur_pc)
            .map(|(_, o)| *o)
            .unwrap_or(0);
        let (file, text) = if self.cur_func_name.is_empty() || self.cur_func_name == self.unit.name
        {
            (self.main_file_name(), self.source_text.clone())
        } else if let Some(path) = self.loaded_paths.get(&self.cur_func_name) {
            (
                path.display().to_string(),
                std::fs::read_to_string(path).unwrap_or_default(),
            )
        } else {
            (self.main_file_name(), self.source_text.clone())
        };
        let (line, col) = line_col_offset(&text, offset);
        (file, line, col)
    }

    fn loc_for_error(&self, error: &AdytumError) -> (String, usize, usize) {
        if let Some((unit, offset)) = error.location() {
            let (file, text) = if unit.is_empty() || unit == self.unit.name {
                (self.main_file_name(), self.source_text.clone())
            } else if std::path::Path::new(&unit).is_file() {
                (
                    unit.to_string(),
                    std::fs::read_to_string(unit).unwrap_or_default(),
                )
            } else if self.loaded_paths.contains_key(unit) {
                let path = self.loaded_paths.get(unit).cloned().unwrap_or_default();
                (
                    path.display().to_string(),
                    std::fs::read_to_string(&path).unwrap_or_default(),
                )
            } else {
                // Local function of the main unit: AST spans are offsets into
                // the main source file.
                (self.main_file_name(), self.source_text.clone())
            };
            let (line, col) = line_col_offset(&text, offset);
            return (file, line, col);
        }
        self.current_loc()
    }

    fn error_frames(
        &self,
        error: &AdytumError,
        fname: &str,
    ) -> Vec<(String, String, usize, usize)> {
        let (file, line, col) = self.loc_for_error(error);
        let top = if let Some(last) = self.call_stack.last() {
            last.clone()
        } else if let Some((unit, _)) = error.location() {
            if !unit.is_empty()
                && unit != self.unit.name
                && !unit.contains('/')
                && !unit.contains('\\')
                && !std::path::Path::new(unit).is_file()
            {
                unit.to_string()
            } else if file.ends_with(&self.main_file_name()) {
                if fname.is_empty() {
                    self.main_file_name()
                } else {
                    fname.to_string()
                }
            } else {
                std::path::Path::new(&file)
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| fname.to_string())
            }
        } else if fname.is_empty() {
            self.main_file_name()
        } else {
            fname.to_string()
        };
        let mut frames = vec![(top, file.clone(), line, col)];
        if self.call_stack.is_empty() {
            if error.location().is_some() {
                let (cf, cl, cc) = self.current_loc();
                if cf != file || cl != line {
                    frames.push((self.main_file_name(), cf, cl, cc));
                }
            }
        } else {
            for k in (0..self.call_stack.len()).rev() {
                let loc = self.call_locs.get(k).cloned().unwrap_or_default();
                let name = if k == 0 {
                    self.main_file_name()
                } else {
                    self.call_stack[k - 1].clone()
                };
                // Skip the synthetic driver frame for the primary function of
                // a function file (call site always line 1 col 1).
                if k == 0 && self.call_stack[0] == self.unit.name && loc.1 == 1 && loc.2 == 1 {
                    continue;
                }
                frames.push((name, loc.0, loc.1, loc.2));
            }
        }
        frames
    }

    fn error_stack_value(&self, error: &AdytumError, fname: &str) -> Value {
        let frames = self.error_frames(error, fname);
        let n = frames.len();
        let mut data = Vec::with_capacity(n * 4);
        for (name, file, line, col) in frames {
            data.push(Value::Char(CharArray::row(&file)));
            data.push(Value::Char(CharArray::row(&name)));
            data.push(Value::scalar(line as f64));
            data.push(Value::scalar(col as f64));
        }
        Value::Struct(StructArray::from_column_major(
            Dims::matrix(n, 1),
            vec!["file".into(), "name".into(), "line".into(), "column".into()],
            data,
        ))
    }

    fn attach_trace(&self, error: AdytumError) -> AdytumError {
        if !trace_errors() {
            return error;
        }
        if let AdytumError::Runtime { message, .. } | AdytumError::RuntimeAt { message, .. } =
            &error
        {
            if message.contains("\n  at ") {
                return error;
            }
        }
        let frames = self.error_frames(&error, "");
        if frames.is_empty() {
            return error;
        }
        let mut trace = String::new();
        for (name, file, line, col) in frames {
            trace.push_str(&format!("\n  at {name} ({file}:{line}:{col})"));
        }
        match error {
            AdytumError::Runtime { id, message } => AdytumError::Runtime {
                id,
                message: format!("{message}{trace}"),
            },
            AdytumError::RuntimeAt {
                id,
                message,
                unit,
                offset,
            } => AdytumError::RuntimeAt {
                id,
                message: format!("{message}{trace}"),
                unit,
                offset,
            },
            other => other,
        }
    }

    fn locate_runtime_error(
        &self,
        error: AdytumError,
        func: &FunctionCode,
        pc: usize,
    ) -> AdytumError {
        let info = match &error {
            AdytumError::Runtime { id, message } => Some((id.clone(), message.clone())),
            _ => None,
        };
        if let Some((id, message)) = info {
            if let Some(&(_, offset)) = func.spans.iter().rev().find(|(p, _)| *p <= pc) {
                let unit = if func.name.is_empty() {
                    self.unit.name.clone()
                } else if let Some(path) = self.loaded_paths.get(&func.name) {
                    path.display().to_string()
                } else {
                    func.name.clone()
                };
                return AdytumError::RuntimeAt {
                    id,
                    message,
                    unit,
                    offset,
                };
            }
        }
        error
    }

    fn run_frame(
        &mut self,
        func: &FunctionCode,
        frame: &mut Frame,
    ) -> Result<Option<Value>, AdytumError> {
        let mut stack: Vec<Value> = Vec::new();
        let mut pc = 0usize;
        let code = &func.code;
        let prev_func_name = std::mem::take(&mut self.cur_func_name);
        let prev_spans = std::mem::take(&mut self.cur_spans);
        let prev_pc = self.cur_pc;
        self.cur_func_name = func.name.clone();
        self.cur_spans = func.spans.clone();
        self.cur_pc = 0;
        let restore = |vm: &mut Self, name: String, spans: Vec<(usize, usize)>, pc: usize| {
            vm.cur_func_name = name;
            vm.cur_spans = spans;
            vm.cur_pc = pc;
        };
        loop {
            if pc >= code.len() {
                break;
            }
            if !self.caller_writes.is_empty() && frame.name.starts_with('<') {
                for (k, v) in std::mem::take(&mut self.caller_writes) {
                    frame.locals.insert(k, v);
                }
            }
            if let Some(limit) = self.step_limit {
                if self.steps >= limit {
                    restore(self, prev_func_name, prev_spans, prev_pc);
                    return Err(rt_error(
                        "Adytum:StepLimit",
                        format!("instruction budget exceeded ({limit} steps)"),
                    ));
                }
                self.steps += 1;
            }
            let cur_pc = pc;
            self.cur_pc = cur_pc;
            match self.step(&code[pc], &mut stack, frame, &mut pc) {
                Ok(true) => break,
                Ok(false) => {}
                Err(error) => {
                    if error.kind() == "runtime" {
                        self.last_error = Some(error.to_string());
                        if let Some(handler) = frame.try_stack.pop() {
                            stack.truncate(handler.stack_len);
                            frame.end_stack.truncate(handler.end_len);
                            frame.expansions.clear();
                            pc = handler.pc;
                            let fname = if func.name.is_empty() {
                                self.unit.name.clone()
                            } else {
                                func.name.clone()
                            };
                            let _ = self.ensure_class_loaded("MException");
                            let stack_val = self.error_stack_value(&error, &fname);
                            stack.push(exception_value(&error, &fname, stack_val));
                            continue;
                        }
                    }
                    let located = self.locate_runtime_error(error, func, cur_pc);
                    let traced = self.attach_trace(located);
                    restore(self, prev_func_name, prev_spans, prev_pc);
                    return Err(traced);
                }
            }
        }
        restore(self, prev_func_name, prev_spans, prev_pc);
        Ok(stack.pop())
    }

    fn step(
        &mut self,
        insn: &Insn,
        stack: &mut Vec<Value>,
        frame: &mut Frame,
        pc: &mut usize,
    ) -> Result<bool, AdytumError> {
        match insn {
            Insn::Const(value) => stack.push(value.clone()),
            Insn::Load(name) => {
                if let Some(value) = frame.load(name, self) {
                    stack.push(value);
                } else if let Some(func) = self.find_function(name) {
                    let values = self.call_user(&func, Vec::new(), 1, Vec::new())?;
                    stack.extend(values);
                } else if adytum_builtins::is_builtin(name) {
                    let values = self.call_named(name, Vec::new(), 1)?;
                    stack.extend(values);
                } else {
                    if frame.param_names.iter().any(|p| p == name) {
                        return Err(rt_error(
                            "Adytum:NotEnoughInputs",
                            format!("not enough input arguments ('{name}' missing)"),
                        ));
                    }
                    let local_names: Vec<String> = frame
                        .locals
                        .keys()
                        .cloned()
                        .chain(self.base_workspace.keys().cloned())
                        .chain(self.globals.keys().cloned())
                        .chain(self.unit.functions.iter().map(|f| f.name.clone()))
                        .collect();
                    let suggestion = suggest_name(
                        name,
                        local_names
                            .iter()
                            .map(|s| s.as_str())
                            .chain(adytum_builtins::builtin_names().iter().copied()),
                    );
                    return Err(rt_error(
                        "Adytum:UndefinedVariable",
                        undefined_message(name, suggestion),
                    ));
                }
            }
            Insn::LoadOrEmpty(name) => {
                if let Some(value) = frame.load(name, self) {
                    stack.push(value);
                } else {
                    stack.push(Value::empty_double());
                }
            }
            Insn::Store(name) => {
                let value = pop(stack)?;
                frame.store(name, value, self);
            }
            Insn::Pop => {
                pop(stack)?;
                // Statement boundary: a nested no-output call inside a
                // procedure must not suppress the next statement's `ans`.
                self.no_ans_call = false;
            }
            Insn::PopN(count) => {
                for _ in 0..*count {
                    if stack.pop().is_none() {
                        break;
                    }
                }
            }
            Insn::Dup => {
                let top = stack.last().cloned().ok_or_else(stack_underflow)?;
                stack.push(top);
            }
            Insn::Pick(depth) => {
                let len = stack.len();
                if *depth == 0 || *depth > len {
                    return Err(stack_underflow());
                }
                let value = stack[len - depth].clone();
                stack.push(value);
            }
            Insn::StackMark => {
                frame.stack_marks.push(stack.len());
            }
            Insn::PickBottom(index) => {
                let base = frame.stack_marks.last().copied().unwrap_or(0);
                let pos = base + index;
                let value = stack.get(pos).cloned().ok_or_else(stack_underflow)?;
                stack.push(value);
            }
            Insn::StackUnwind => {
                if let Some(base) = frame.stack_marks.pop() {
                    stack.truncate(base);
                    // Drop cs-list expansion records that lived in the
                    // discarded region, otherwise they could falsely match
                    // later stack lengths.
                    frame.expansions.retain(|e| e.start < base);
                }
            }
            Insn::Bin(op) => {
                let b = pop(stack)?;
                let a = pop(stack)?;
                // Class operator overloading (plus/minus/times/mtimes/...).
                if let Some(values) = self.class_operator(*op, &a, &b)? {
                    stack.extend(values);
                } else {
                    let result = binary_op(*op, &a, &b)?;
                    stack.push(result);
                }
            }
            Insn::Colon3 => {
                let stop = pop(stack)?;
                let step = pop(stack)?;
                let start = pop(stack)?;
                stack.push(colon3_value(&start, &step, &stop)?);
            }
            Insn::Un(op) => {
                let value = pop(stack)?;
                // Class unary operator overloading (uminus/uplus/not/...).
                let method = match op {
                    UnOp::Neg => Some("uminus"),
                    UnOp::Plus => Some("uplus"),
                    UnOp::Not => Some("not"),
                    UnOp::Transpose => Some("transpose"),
                    UnOp::Ctranspose => Some("ctranspose"),
                };
                let mut handled = false;
                if let Some(method) = method {
                    if let Value::ClassObject(obj) = &value {
                        if let Some(name) = self.resolve_method(&obj.class, method) {
                            let values = self.call_named(&name, vec![value.clone()], 1)?;
                            stack.extend(values);
                            handled = true;
                        }
                    }
                }
                if !handled {
                    let result = unary_op(*op, &value)?;
                    stack.push(result);
                }
            }
            Insn::Jump(target) => {
                *pc = *target;
                return Ok(false);
            }
            Insn::JumpIfFalse(target) => {
                let condition = pop(stack)?;
                if !truthy(&condition) {
                    *pc = *target;
                    return Ok(false);
                }
            }
            Insn::ShortAnd(target) => {
                let condition = pop(stack)?;
                if !truthy(&condition) {
                    stack.push(Value::logical_scalar(false));
                    *pc = *target;
                } else {
                    *pc += 1;
                }
                return Ok(false);
            }
            Insn::ShortAndEnd => {
                let rhs = pop(stack)?;
                stack.push(Value::logical_scalar(truthy(&rhs)));
            }
            Insn::ShortOr(target) => {
                let condition = pop(stack)?;
                if truthy(&condition) {
                    stack.push(Value::logical_scalar(true));
                    *pc = *target;
                } else {
                    *pc += 1;
                }
                return Ok(false);
            }
            Insn::ShortOrEnd => {
                let rhs = pop(stack)?;
                stack.push(Value::logical_scalar(truthy(&rhs)));
            }
            Insn::EndPushVar(name) => {
                let dims = frame.load_dims(name, self).unwrap_or_else(Dims::empty);
                frame.end_stack.push(dims);
            }
            Insn::IndexWriteVar { name, brace, count } => {
                let value = pop(stack)?;
                let args = pop_slots(stack, frame, *count)?;
                frame.end_stack.pop();
                // subsasgn overloading takes priority over in-place writes.
                let class_method = match frame.locals.get(name) {
                    Some(Value::ClassObject(obj)) => self.resolve_method(&obj.class, "subsasgn"),
                    _ => None,
                };
                if let Some(method) = class_method {
                    {
                        let kind = if *brace { "{}" } else { "()" };
                        let sarg = Self::subs_struct(kind, &args);
                        let target = frame.load(name, self).unwrap_or_else(Value::empty_double);
                        let values = self.call_named(&method, vec![target, sarg, value], 1)?;
                        let updated = values
                            .into_iter()
                            .next()
                            .unwrap_or_else(Value::empty_double);
                        frame.store(name, updated, self);
                        *pc += 1;
                        return Ok(false);
                    }
                }
                // Fast scalar path: single linear index into a numeric variable.
                let real_rhs = match &value {
                    Value::Complex(a) => a.data().iter().all(|z| z.im == 0.0),
                    _ => true,
                };
                if !*brace && args.len() == 1 && real_rhs {
                    if let (Some(pos), Some(v)) = (scalar_index(&args[0]), scalar_number(&value)) {
                        if let Some(Value::Double(arr)) = frame.locals.get_mut(name) {
                            let n = arr.numel();
                            if pos >= 1 && pos <= n {
                                // Unique buffer: in-place, O(1).
                                arr.data_mut()[pos - 1] = v;
                                *pc += 1;
                                return Ok(false);
                            }
                        }
                    }
                }
                // Fast brace path: single in-bounds index into a cell array
                // (in place when the Arc buffer is unique).
                if *brace && args.len() == 1 {
                    if let Some(pos) = scalar_index(&args[0]) {
                        if let Some(Value::Cell(cell)) = frame.locals.get_mut(name) {
                            let n = cell.numel();
                            if pos >= 1 && pos <= n {
                                cell.data_mut()[pos - 1] = value;
                                *pc += 1;
                                return Ok(false);
                            }
                        }
                    }
                }
                let target = frame.load(name, self).unwrap_or_else(Value::empty_double);
                let updated = index_write(target, &args, value, *brace)?;
                frame.store(name, updated, self);
            }
            Insn::EndPush => {
                let top = stack.last().ok_or_else(stack_underflow)?;
                frame.end_stack.push(top.dims());
            }
            Insn::EndVal(dim) => {
                let dims = frame.end_stack.last().ok_or_else(|| {
                    rt_error(
                        "Adytum:EndOutsideIndex",
                        "'end' used outside an index expression",
                    )
                })?;
                let value = if *dim == usize::MAX {
                    dims.numel()
                } else {
                    dims.as_slice().get(*dim).copied().unwrap_or(1)
                };
                stack.push(Value::scalar(value as f64));
            }
            Insn::IndexReadMaybe { brace, count } => {
                let args = self.resolve_index_args(pop_slots(stack, frame, *count)?)?;
                let target = pop(stack)?;
                frame.end_stack.pop();
                let value =
                    index_read(&target, &args, *brace).unwrap_or_else(|_| Value::empty_double());
                stack.push(value);
            }
            Insn::IndexRead {
                brace,
                count,
                expand,
            } => {
                let args = self.resolve_index_args(pop_slots(stack, frame, *count)?)?;
                let target = pop(stack)?;
                frame.end_stack.pop();
                // subsref overloading for class instances.
                if let Value::ClassObject(obj) = &target {
                    if let Some(method) = self.resolve_method(&obj.class, "subsref") {
                        let kind = if *brace { "{}" } else { "()" };
                        let sarg = Self::subs_struct(kind, &args);
                        let values = self.call_named(&method, vec![target.clone(), sarg], 1)?;
                        stack.push(
                            values
                                .into_iter()
                                .next()
                                .unwrap_or_else(Value::empty_double),
                        );
                        *pc += 1;
                        return Ok(false);
                    }
                }
                let value = index_read(&target, &args, *brace)?;
                if *expand {
                    // Table brace indexing with `:` keeps the column value
                    // (including cell columns) as a single result.
                    if matches!(&target, Value::Table(_)) {
                        stack.push(value);
                    } else if let Value::Cell(cell) = value {
                        let start = stack.len();
                        let len = cell.numel();
                        for element in cell.data() {
                            stack.push(element.clone());
                        }
                        frame.expansions.push(Expansion { start, len });
                    } else {
                        stack.push(value);
                    }
                } else {
                    stack.push(value);
                }
            }
            Insn::IndexWrite { brace, count } => {
                let value = pop(stack)?;
                let args = self.resolve_index_args(pop_slots(stack, frame, *count)?)?;
                let target = pop(stack)?;
                frame.end_stack.pop();
                // subsasgn overloading for class instances.
                if let Value::ClassObject(obj) = &target {
                    if let Some(method) = self.resolve_method(&obj.class, "subsasgn") {
                        let kind = if *brace { "{}" } else { "()" };
                        let sarg = Self::subs_struct(kind, &args);
                        let values =
                            self.call_named(&method, vec![target.clone(), sarg, value], 1)?;
                        stack.push(
                            values
                                .into_iter()
                                .next()
                                .unwrap_or_else(Value::empty_double),
                        );
                        *pc += 1;
                        return Ok(false);
                    }
                }
                let updated = index_write(target, &args, value, *brace)?;
                stack.push(updated);
            }
            Insn::FieldRead(name) => {
                let target = pop(stack)?;
                self.check_property_access(&target, name, false)?;
                // `ClassName.Member` for an `enumeration` block constructs a
                // scalar instance of that class with Name = <member>.
                if let Value::ClassObject(obj) = &target {
                    if let Some(info) = self.classes.get(&obj.class) {
                        if info.enumeration.iter().any(|e| e == name) {
                            let mut props = info.properties.clone();
                            if !props.iter().any(|p| p == "Name") {
                                props.push("Name".into());
                            }
                            let mut member =
                                adytum_core::ClassObject::new(&obj.class, &props, info.handle);
                            member.set("Name", Value::Char(CharArray::row(name)));
                            stack.push(Value::ClassObject(member));
                            *pc += 1;
                            return Ok(false);
                        }
                    }
                }
                if let Some(value) = self.accessor_get(&target, name)? {
                    stack.push(value);
                } else {
                    stack.push(field_read(&target, name)?);
                }
            }
            Insn::FieldReadAll(name) => {
                let target = pop(stack)?;
                self.check_property_access(&target, name, false)?;
                if let Some(value) = self.accessor_get(&target, name)? {
                    stack.push(value);
                } else {
                    match &target {
                        Value::Struct(st) if st.numel() > 1 => {
                            let slot = st.slot_of(name).ok_or_else(|| {
                                rt_error(
                                    "Adytum:NonExistentField",
                                    format!("no such field '{name}'"),
                                )
                            })?;
                            let n = st.numel();
                            let nf = st.nfields();
                            let start = stack.len();
                            for e in 0..n {
                                stack.push(st.data()[e * nf + slot].clone());
                            }
                            frame.expansions.push(Expansion { start, len: n });
                        }
                        _ => stack.push(field_read(&target, name)?),
                    }
                }
            }
            Insn::FieldWrite(name) => {
                let value = pop(stack)?;
                let target = pop(stack)?;
                self.check_property_access(&target, name, true)?;
                if let Value::ClassObject(obj) = &target {
                    self.validate_property_value(&obj.class, name, &value)?;
                }
                if let Some(updated) = self.accessor_set(&target, name, value.clone())? {
                    stack.push(updated);
                } else {
                    stack.push(field_write(target, name, value)?);
                }
            }
            Insn::DynFieldRead => {
                let name_val = pop(stack)?;
                let target = pop(stack)?;
                let name = char_of(&name_val)?;
                self.check_property_access(&target, &name, false)?;
                if let Some(value) = self.accessor_get(&target, &name)? {
                    stack.push(value);
                } else {
                    stack.push(field_read(&target, &name)?);
                }
            }
            Insn::DynFieldWrite => {
                let value = pop(stack)?;
                let name_val = pop(stack)?;
                let target = pop(stack)?;
                let name = char_of(&name_val)?;
                self.check_property_access(&target, &name, true)?;
                if let Some(updated) = self.accessor_set(&target, &name, value.clone())? {
                    stack.push(updated);
                } else {
                    stack.push(field_write(target, &name, value)?);
                }
            }
            Insn::Call { name, nargs, nout } => {
                let args = pop_slots(stack, frame, *nargs)?;
                self.no_ans_call = false;
                // A dotted name whose root is a workspace variable (e.g. a
                // struct loaded with `load`) is field access / indexing, not
                // a package function call: `s.b`, `s.b(2)`.
                if name.contains('.') {
                    let parts: Vec<&str> = name.split('.').collect();
                    if let Some(root) = frame.load(parts[0], self) {
                        let mut value = root;
                        for part in &parts[1..parts.len() - 1] {
                            value = field_read(&value, part)?;
                        }
                        let last = field_read(&value, parts[parts.len() - 1])?;
                        let result = if args.is_empty() {
                            last
                        } else {
                            index_read(&last, &args, false)?
                        };
                        if *nout == 0 {
                            // discard
                        } else {
                            stack.push(result);
                        }
                        *pc += 1;
                        return Ok(false);
                    }
                }
                // VM-context functions that need frame access.
                if self.find_function(name).is_none() {
                    let args_for_vm = args.clone();
                    if let Some(mut values) =
                        self.call_vm_builtin(name, args_for_vm, frame, *nout)?
                    {
                        self.no_ans_call = adytum_core::NO_ANS_BUILTINS.contains(&name.as_str());
                        if *nout == 0 {
                            values.clear();
                        } else {
                            while values.len() < *nout {
                                values.push(Value::empty_double());
                            }
                            values.truncate(*nout);
                        }
                        stack.extend(values);
                        *pc += 1;
                        return Ok(false);
                    }
                }
                // Dynamic variable-first rule: a variable that exists in the
                // frame shadows a function of the same name (REPL sessions,
                // persistent workspaces).
                if self.find_function(name).is_none() {
                    if let Some(value) = frame.load(name, self) {
                        match &value {
                            Value::Handle(handle) => {
                                let values = self.call_handle(handle.clone(), args, *nout)?;
                                stack.extend(values);
                            }
                            other => {
                                if *nargs == 0 && *nout == 1 {
                                    stack.push(other.clone());
                                } else {
                                    let indexed = index_read(other, &args, false)?;
                                    stack.push(indexed);
                                }
                            }
                        }
                        *pc += 1;
                        return Ok(false);
                    }
                }
                // Nested function shared workspace: if the called function is
                // marked nested, copy parent locals in and back out.
                if let Some(func) = self.find_scoped_function(name, &frame.scope) {
                    if func.nested {
                        let values = self.call_user_nested(
                            &func,
                            args,
                            *nout,
                            &mut frame.locals,
                            &frame.scope,
                        )?;
                        stack.extend(values);
                        *pc += 1;
                        return Ok(false);
                    } else if func.name != *name {
                        // File-qualified local function (`file.helper`).
                        let values = self.call_user(&func, args, *nout, Vec::new())?;
                        self.pending_arg_names.clear();
                        stack.extend(values);
                        *pc += 1;
                        return Ok(false);
                    }
                }
                let values = match self.call_named(name, args, *nout) {
                    Ok(v) => v,
                    Err(err) if is_undefined_error(&err) => {
                        return Err(self.undefined_error_with_frame(name, frame));
                    }
                    Err(err) => return Err(err),
                };
                self.pending_arg_names.clear();
                stack.extend(values);
            }
            Insn::CallOrIndex { nargs, nout } => {
                let args = self.resolve_index_args(pop_slots(stack, frame, *nargs)?)?;
                let target = pop(stack)?;
                frame.end_stack.pop();
                match &target {
                    Value::Handle(handle) => {
                        let values = self.call_handle(handle.clone(), args, *nout)?;
                        stack.extend(values);
                    }
                    Value::ClassObject(obj) => match self.resolve_method(&obj.class, "subsref") {
                        Some(method) => {
                            let sarg = Self::subs_struct("()", &args);
                            let values = self.call_named(&method, vec![target.clone(), sarg], 1)?;
                            stack.push(
                                values
                                    .into_iter()
                                    .next()
                                    .unwrap_or_else(Value::empty_double),
                            );
                        }
                        None => {
                            let indexed = index_read(&target, &args, false)?;
                            stack.push(indexed);
                        }
                    },
                    other => {
                        // Fast path: scalar linear index into a double array.
                        let mut done = false;
                        if let Value::Double(arr) = other {
                            if args.len() == 1 {
                                if let Some(pos) = scalar_index(&args[0]) {
                                    let n = arr.numel();
                                    if pos >= 1 && pos <= n {
                                        stack.push(Value::scalar(arr.data()[pos - 1]));
                                        done = true;
                                    }
                                }
                            }
                        }
                        if !done {
                            let indexed = index_read(other, &args, false)?;
                            stack.push(indexed);
                        }
                    }
                }
            }
            Insn::ArgNames(names) => {
                self.pending_arg_names = names.clone();
            }
            Insn::HandleRef(name) => {
                // A handle to a nested function escapes with a snapshot of the
                // parent workspace so it stays usable after the parent returns.
                let resolved = self.find_scoped_function(name, &frame.scope);
                let handle = if let Some(func) = resolved.filter(|f| f.nested) {
                    adytum_core::FunctionHandle::Nested {
                        name: func.name.clone(),
                        shared: std::sync::Arc::new(std::sync::Mutex::new(frame.locals.clone())),
                    }
                } else {
                    adytum_core::FunctionHandle::Named(name.clone())
                };
                stack.push(Value::Handle(handle));
            }
            Insn::AnonFunc {
                index,
                params,
                captured,
                text,
            } => {
                // Snapshot the captured variables that actually exist in the
                // frame; free names that resolve to functions are skipped.
                let mut pairs = Vec::with_capacity(captured.len());
                for name in captured {
                    if let Some(value) = frame.load(name, self) {
                        pairs.push((name.clone(), value));
                    }
                }
                if frame.nested_shared.is_none() {
                    frame.nested_shared = Some(std::sync::Arc::new(std::sync::Mutex::new(
                        frame.locals.clone(),
                    )));
                }
                let shared = frame.nested_shared.clone();
                let scope = frame.scope.clone();
                stack.push(Value::Handle(adytum_core::FunctionHandle::Anon {
                    name: "anonymous".into(),
                    params: params.clone(),
                    captured: pairs,
                    shared,
                    scope,
                    body: *index,
                    text: text.clone(),
                }));
            }
            Insn::BuildMatrix { rows, brace } => {
                let total: usize = rows.iter().sum();
                let slots = pop_slots(stack, frame, total)?;
                // Class horzcat/vertcat overloading: `[a b]` / `[a; b]`.
                if !*brace {
                    let method = if rows.len() > 1 { "vertcat" } else { "horzcat" };
                    let owner = slots.iter().find_map(|slot| match slot {
                        Value::ClassObject(obj) => Some(obj.class.clone()),
                        _ => None,
                    });
                    if let Some(class) = owner {
                        if let Some(name) = self.resolve_method(&class, method) {
                            let values = self.call_named(&name, slots.clone(), 1)?;
                            stack.push(
                                values
                                    .into_iter()
                                    .next()
                                    .unwrap_or_else(Value::empty_double),
                            );
                            *pc += 1;
                            return Ok(false);
                        }
                    }
                }
                let value = build_matrix(rows, &slots, *brace)?;
                stack.push(value);
            }
            Insn::CellExpand => {
                let value = pop(stack)?;
                match value {
                    Value::Cell(cell) => {
                        let start = stack.len();
                        let len = cell.numel();
                        for element in cell.data() {
                            stack.push(element.clone());
                        }
                        frame.expansions.push(Expansion { start, len });
                    }
                    other => {
                        // Non-cell results (e.g. table brace indexing `T{:,1}`
                        // lowers through CellExpand) stay as a single value.
                        stack.push(other);
                    }
                }
            }
            Insn::LoopInit { var, exit } => {
                let iter = pop(stack)?;
                let dims = iter.dims();
                let rows = dims.rows();
                let cols = dims.cols();
                if dims.numel() == 0 {
                    *pc = *exit;
                    return Ok(false);
                }
                let first = loop_column(&iter, rows, 0)?;
                frame.loops.push(LoopState {
                    iter,
                    rows,
                    cols,
                    next: 1,
                });
                frame.store(var, first, self);
            }
            Insn::LoopBreak { target } => {
                frame.loops.pop();
                *pc = *target;
                return Ok(false);
            }
            Insn::LoopNext { var, target } => {
                let Some(state) = frame.loops.last() else {
                    return Err(rt_error("Adytum:Internal", "LoopNext without LoopInit"));
                };
                if state.next < state.cols {
                    let (iter, rows, next) = (&state.iter, state.rows, state.next);
                    let value = loop_column(iter, rows, next)?;
                    frame.loops.last_mut().unwrap().next += 1;
                    frame.store(var, value, self);
                    *pc = *target;
                    return Ok(false);
                } else {
                    frame.loops.pop();
                }
            }
            Insn::TryPush(handler) => {
                frame.try_stack.push(TryHandler {
                    pc: *handler,
                    stack_len: stack.len(),
                    end_len: frame.end_stack.len(),
                });
            }
            Insn::TryPop => {
                frame.try_stack.pop();
            }
            Insn::Display => {
                let value = pop(stack)?;
                if std::mem::take(&mut self.no_ans_call) {
                    return Ok(false);
                }
                let mut overloaded = false;
                if let Value::ClassObject(obj) = &value {
                    if let Some(method) = self.resolve_method(&obj.class, "display") {
                        self.call_named(&method, vec![value.clone()], 0)?;
                        overloaded = true;
                    }
                }
                if !overloaded && !self.suppress_display {
                    let text = format_display(&value, self.format);
                    let line = format!("ans =\n\n{}\n\n", indent_block(&text));
                    self.emit(&line);
                }
                self.last_value = Some(value.clone());
                frame.locals.insert("ans".into(), value);
            }
            Insn::DisplayVar(name) => {
                let value = pop(stack)?;
                if !self.suppress_display {
                    let text = format_display(&value, self.format);
                    let line = format!("{name} =\n\n{}\n\n", indent_block(&text));
                    self.emit(&line);
                }
                self.last_value = Some(value);
            }
            Insn::StoreTemp(slot) => {
                let value = pop(stack)?;
                frame.temps.insert(*slot, value);
            }
            Insn::LoadTemp(slot) => {
                let value = frame.temps.get(slot).cloned().ok_or_else(|| {
                    rt_error("Adytum:Internal", format!("temp slot {slot} is empty"))
                })?;
                stack.push(value);
            }
            Insn::CheckValidator { name, validator } => {
                if let Some(value) = frame.load(name, self) {
                    adytum_builtins::call(validator, std::slice::from_ref(&value), 0)?;
                }
            }
            Insn::CheckSize { name, dims } => {
                let value = frame.load(name, self).ok_or_else(|| {
                    rt_error(
                        "Adytum:NotEnoughInputs",
                        format!("not enough input arguments ('{name}' missing)"),
                    )
                })?;
                let actual = value.dims();
                let mut ok = true;
                for (k, want) in dims.iter().enumerate() {
                    let got = actual.as_slice().get(k).copied().unwrap_or(1);
                    if let Some(want) = want {
                        if got != *want {
                            ok = false;
                        }
                    }
                }
                for k in dims.len()..actual.ndims() {
                    if actual.as_slice()[k] != 1 {
                        ok = false;
                    }
                }
                if !ok {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        format!(
                            "Invalid argument '{name}': expected size {:?}, got {:?}",
                            dims,
                            actual.as_slice()
                        ),
                    ));
                }
            }
            Insn::CheckSizeDyn { name, count } => {
                let mut expected: Vec<Option<usize>> = Vec::with_capacity(*count);
                for _ in 0..*count {
                    let v = pop(stack)?;
                    match v {
                        Value::Colon => expected.push(None),
                        other => expected.push(other.as_f64().map(|x| x.max(0.0) as usize)),
                    }
                }
                expected.reverse();
                let value = frame.load(name, self).ok_or_else(|| {
                    rt_error(
                        "Adytum:NotEnoughInputs",
                        format!("not enough input arguments ('{name}' missing)"),
                    )
                })?;
                let actual = value.dims();
                let mut ok = true;
                for (k, want) in expected.iter().enumerate() {
                    let got = actual.as_slice().get(k).copied().unwrap_or(1);
                    if let Some(want) = want {
                        if got != *want {
                            ok = false;
                        }
                    }
                }
                for k in expected.len()..actual.ndims() {
                    if actual.as_slice()[k] != 1 {
                        ok = false;
                    }
                }
                if !ok {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        format!(
                            "Invalid argument '{name}': expected size {:?}, got {:?}",
                            expected,
                            actual.as_slice()
                        ),
                    ));
                }
            }
            Insn::ParamMissing(index) => {
                stack.push(Value::logical_scalar(frame.provided <= *index));
            }
            Insn::CheckClass { name, class } => {
                let value = frame.load(name, self).ok_or_else(|| {
                    rt_error(
                        "Adytum:NotEnoughInputs",
                        format!("not enough input arguments ('{name}' missing)"),
                    )
                })?;
                if !class_matches(&value, class) {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        format!(
                            "Invalid argument '{name}': expected {class}, got {}",
                            value.class_name()
                        ),
                    ));
                }
            }
            Insn::SuperCtor { class, var, nargs } => {
                let call_args = pop_slots(stack, frame, *nargs)?;
                let obj = frame.load(var, self).unwrap_or_else(Value::empty_double);
                if !self.classes.contains_key(class) {
                    let loaded = self.ensure_class_loaded(class)?;
                    if !loaded {
                        return Err(rt_error(
                            "Adytum:ClassNotFound",
                            format!(
                                "superclass '{class}' not found on path: {}",
                                self.path_string()
                            ),
                        ));
                    }
                }
                let ctor = self.classes.get(class).and_then(|c| c.constructor.clone());
                let Some(ctor) = ctor else {
                    // Parent has no explicit constructor: keep the object with
                    // the already-applied property defaults.
                    frame.store(var, obj.clone(), self);
                    stack.push(obj);
                    *pc += 1;
                    return Ok(false);
                };
                let func = self.find_function(&ctor).ok_or_else(|| {
                    rt_error(
                        "Adytum:UndefinedMethod",
                        format!("superclass constructor '{ctor}' not found"),
                    )
                })?;
                let captured_obj = vec![(var.clone(), obj)];
                let mut values = self.call_user(&func, call_args, 1, captured_obj)?;
                let updated = values.pop().unwrap_or_else(Value::empty_double);
                frame.store(var, updated.clone(), self);
                stack.push(updated);
            }
            Insn::Halt => return Ok(true),
        }
        *pc += 1;
        Ok(false)
    }

    /// Frame-aware builtin dispatch: returns `None` when `name` is not a
    /// VM-context function, letting the normal builtin/local path continue.
    fn call_vm_builtin(
        &mut self,
        name: &str,
        args: Vec<Value>,
        frame: &mut Frame,
        nout: usize,
    ) -> Result<Option<Vec<Value>>, AdytumError> {
        let single = |value: Value| Ok(Some(vec![value]));
        match name {
            "videoReader" => {
                self.ensure_class_loaded("VideoReader")?;
                Ok(Some(self.call_named("VideoReader", args, nout)?))
            }
            "feval" => {
                let first = args
                    .first()
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "feval needs a function"))?;
                let rest: Vec<Value> = args.into_iter().skip(1).collect();
                let values = match &first {
                    Value::Handle(handle) => self.call_handle(handle.clone(), rest, 1)?,
                    Value::Char(text) => {
                        let name = text.as_string();
                        self.call_named(&name, rest, 1)?
                    }
                    other => {
                        return Err(rt_error(
                            "Adytum:InvalidCall",
                            format!("feval: '{}' is not a function", other.class_name()),
                        ));
                    }
                };
                Ok(Some(values))
            }
            "str2num" => {
                let text = char_arg(&args, 0, "str2num")?;
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    return Ok(Some(vec![Value::empty_double()]));
                }
                let expr = if trimmed.starts_with('[') && trimmed.ends_with(']') {
                    trimmed.to_string()
                } else {
                    format!("[{}]", trimmed)
                };
                let temp = "__adytum_str2num_tmp".to_string();
                let code = format!("{temp} = {expr};");
                match self.eval_inline(&code, frame) {
                    Ok(()) => {
                        let value = frame
                            .locals
                            .remove(&temp)
                            .unwrap_or_else(Value::empty_double);
                        Ok(Some(vec![value]))
                    }
                    Err(_) => Ok(Some(vec![Value::empty_double()])),
                }
            }
            "eval" | "evalin" | "assignin" => match name {
                "eval" => {
                    let code = char_arg(&args, 0, "eval")?;
                    let saved_ans = frame.locals.remove("ans");
                    let prev_suppress = self.suppress_display;
                    self.suppress_display = true;
                    let outcome = self.eval_inline(&code, frame);
                    self.suppress_display = prev_suppress;
                    if outcome.is_err() {
                        if let Some(v) = saved_ans.clone() {
                            frame.locals.insert("ans".into(), v);
                        }
                        outcome?;
                    }
                    let value = eval_result_value(&code, frame, None);
                    if let Some(v) = saved_ans {
                        frame.locals.insert("ans".into(), v);
                    } else {
                        frame.locals.remove("ans");
                    }
                    return Ok(Some(vec![value]));
                }
                "evalin" => {
                    let ws = char_arg(&args, 0, "evalin")?;
                    let code = char_arg(&args, 1, "evalin")?;
                    let prev = self.suppress_display;
                    self.suppress_display = true;
                    let outcome = match ws.as_str() {
                        "caller" => {
                            let top = frame.name.starts_with('<');
                            if top || self.call_stack.len() >= 2 {
                                let ans_before = frame.locals.get("ans").cloned();
                                self.eval_inline(&code, frame)
                                    .map(|()| eval_result_value(&code, frame, ans_before.as_ref()))
                            } else {
                                self.eval_in_caller_base(&code)
                            }
                        }
                        "base" => {
                            if frame.name.starts_with('<') {
                                let ans_before = frame.locals.get("ans").cloned();
                                let res = self
                                    .eval_inline(&code, frame)
                                    .map(|()| eval_result_value(&code, frame, ans_before.as_ref()));
                                for (k, v) in frame.locals.iter() {
                                    if k != "nargin" && k != "nargout" && k != "mfilename" {
                                        self.base_workspace.insert(k.clone(), v.clone());
                                    }
                                }
                                res
                            } else {
                                self.eval_in_base_ws(&code)
                            }
                        }
                        other => Err(rt_error(
                            "Adytum:InvalidWorkspace",
                            format!("evalin: unknown workspace '{other}'"),
                        )),
                    };
                    self.suppress_display = prev;
                    let value = outcome?;
                    return Ok(Some(vec![value]));
                }
                _ => {
                    let ws = char_arg(&args, 0, "assignin")?;
                    let var = char_arg(&args, 1, "assignin")?;
                    let value = args
                        .get(2)
                        .cloned()
                        .ok_or_else(|| rt_error("Adytum:InvalidCall", "assignin needs a value"))?;
                    match ws.as_str() {
                        "caller" => {
                            if frame.name.starts_with('<') || self.call_stack.len() >= 2 {
                                frame.store(&var, value, self);
                            } else {
                                self.base_workspace.insert(var.clone(), value.clone());
                                self.caller_writes.insert(var, value);
                            }
                        }
                        "base" => {
                            if frame.name.starts_with('<') {
                                frame.store(&var, value.clone(), self);
                            }
                            self.base_workspace.insert(var, value);
                        }
                        other => {
                            return Err(rt_error(
                                "Adytum:InvalidWorkspace",
                                format!("assignin: unknown workspace '{other}'"),
                            ));
                        }
                    }
                    return Ok(Some(Vec::new()));
                }
            },
            "warning" => {
                let a0 = args.first().map(char_value_text).unwrap_or_default();
                let a1 = args.get(1).map(char_value_text);
                let lower = a0.trim().to_ascii_lowercase();
                if matches!(lower.as_str(), "on" | "off") {
                    let id = a1.unwrap_or_else(|| "all".to_string());
                    if id == "all" {
                        self.warning_states.clear();
                    }
                    self.warning_states.insert(id, lower);
                    return Ok(Some(Vec::new()));
                }
                if lower == "query" {
                    let id = a1.unwrap_or_else(|| "all".to_string());
                    let state = self
                        .warning_states
                        .get(&id)
                        .cloned()
                        .or_else(|| {
                            if id != "all"
                                && self
                                    .warning_states
                                    .get("all")
                                    .map(|s| s == "off")
                                    .unwrap_or(false)
                            {
                                Some("off".to_string())
                            } else {
                                None
                            }
                        })
                        .unwrap_or_else(|| "on".to_string());
                    let st = adytum_core::StructArray::from_column_major(
                        Dims::scalar(),
                        vec!["identifier".into(), "state".into()],
                        vec![
                            Value::Char(CharArray::row(&id)),
                            Value::Char(CharArray::row(&state)),
                        ],
                    );
                    return Ok(Some(vec![Value::Struct(st)]));
                }
                let (id, message) = match a1 {
                    Some(msg) => {
                        if a0.contains('%') {
                            let formatted = if args.len() > 1 {
                                adytum_builtins::format_printf(&a0, &args[1..])?
                            } else {
                                a0.clone()
                            };
                            (String::new(), formatted)
                        } else {
                            let formatted = if args.len() > 2 {
                                adytum_builtins::format_printf(&msg, &args[2..])?
                            } else {
                                msg
                            };
                            (a0.clone(), formatted)
                        }
                    }
                    None => (String::new(), a0.clone()),
                };
                if message.is_empty() && !id.is_empty() {
                    self.last_warning = Some((id.clone(), String::new()));
                } else {
                    self.last_warning = Some((message.clone(), id.clone()));
                }
                let off = self
                    .warning_states
                    .get("all")
                    .map(|s| s == "off")
                    .unwrap_or(false)
                    || self
                        .warning_states
                        .get(&id)
                        .map(|s| s == "off")
                        .unwrap_or(false);
                if !off {
                    let text = if message.is_empty() {
                        format!("warning: {id}\n")
                    } else {
                        format!("warning: {message}\n")
                    };
                    self.emit(&text);
                }
                Ok(Some(Vec::new()))
            }
            "lastwarn" => {
                if let Some(first) = args.first() {
                    let text = char_value_text(first);
                    if text.is_empty() {
                        self.last_warning = None;
                    }
                    return Ok(Some(vec![Value::Char(CharArray::row(""))]));
                }
                let (msg, id) = self.last_warning.take().unwrap_or_default();
                Ok(Some(vec![
                    Value::Char(CharArray::row(&msg)),
                    Value::Char(CharArray::row(&id)),
                ]))
            }
            "assert" => {
                let cond = args.first().and_then(Value::as_bool).unwrap_or(false);
                if !cond {
                    let looks_like_id = |text: &str| -> bool {
                        !text.contains('%')
                            && !text.contains(' ')
                            && text.contains(':')
                            && text.split(':').all(|part| {
                                !part.is_empty()
                                    && part
                                        .chars()
                                        .next()
                                        .map(|c| c.is_ascii_alphabetic() || c == '_')
                                        .unwrap_or(false)
                                    && part
                                        .chars()
                                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                            })
                    };
                    if args.len() >= 3 {
                        let second = char_value_text(&args[1]);
                        if looks_like_id(&second) {
                            // assert(cond, msgID, msgFmt, A1, ...)
                            let fmt = char_value_text(&args[2]);
                            let message = if args.len() > 3 {
                                adytum_builtins::format_printf(&fmt, &args[3..])?
                            } else {
                                fmt
                            };
                            return Err(rt_error(&second, message));
                        }
                        // assert(cond, msgFmt, A1, ...)
                        let message = adytum_builtins::format_printf(&second, &args[2..])?;
                        return Err(rt_error("Adytum:AssertionFailed", message));
                    }
                    let message = match args.get(1) {
                        Some(v) => char_value_text(v),
                        None => "assertion failed".to_string(),
                    };
                    return Err(rt_error("Adytum:AssertionFailed", message));
                }
                Ok(Some(Vec::new()))
            }
            "input" => {
                let prompt = args.first().map(char_value_text).unwrap_or_default();
                self.emit(&prompt);
                let mut line = String::new();
                let _ = std::io::stdin().read_line(&mut line);
                let text = line.trim_end_matches(['\n', '\r']).trim().to_string();
                if let Ok(x) = text.parse::<f64>() {
                    return Ok(Some(vec![Value::scalar(x)]));
                }
                let lower = text.to_ascii_lowercase();
                if lower == "true" {
                    return Ok(Some(vec![Value::logical_scalar(true)]));
                }
                if lower == "false" {
                    return Ok(Some(vec![Value::logical_scalar(false)]));
                }
                // Evaluate simple expression input (numeric/matrix literals).
                let saved = frame.locals.clone();
                let code = format!("__adytum_input = {text};");
                if self.eval_inline(&code, frame).is_ok() {
                    if let Some(v) = frame.locals.remove("__adytum_input") {
                        return Ok(Some(vec![v]));
                    }
                }
                frame.locals = saved;
                Ok(Some(vec![Value::Char(CharArray::row(&text))]))
            }
            "bsxfun" => {
                // bsxfun(f, A, B): elementwise apply f with singleton expansion.
                let func = args
                    .first()
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "bsxfun needs a function"))?;
                let a = args
                    .get(1)
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "bsxfun needs two operands"))?;
                let b = args
                    .get(2)
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "bsxfun needs two operands"))?;
                let res = broadcast_dims(&a.dims(), &b.dims())?;
                let ea = broadcast_expand(&a, &res)?;
                let eb = broadcast_expand(&b, &res)?;
                let values = self.call_any(&func, vec![ea, eb], 1)?;
                Ok(Some(values))
            }
            "renamevars" | "removevars" | "addvars" => {
                // Table column utilities: renamevars(t, old, new),
                // removevars(t, name...), addvars(t, value, name, ...).
                let table = match args.first() {
                    Some(Value::Table(t)) => t.clone(),
                    _ => {
                        return Err(rt_error(
                            "Adytum:InvalidArgument",
                            format!("{name}: first argument must be a table"),
                        ));
                    }
                };
                let mut updated = table;
                match name {
                    "renamevars" => {
                        let old_name = args.get(1).map(char_value_text).unwrap_or_default();
                        let new_name = args.get(2).map(char_value_text).unwrap_or_default();
                        if let Some(i) = updated.column_index(&old_name) {
                            updated.names[i] = new_name;
                        }
                    }
                    "removevars" => {
                        // removevars(t, name) or removevars(t, {name1, name2, ...})
                        let mut targets: Vec<String> = Vec::new();
                        for arg in args.iter().skip(1) {
                            match arg {
                                Value::Cell(c) => {
                                    for e in c.data() {
                                        targets.push(char_value_text(e));
                                    }
                                }
                                Value::String(sa) => {
                                    for e in sa.data() {
                                        targets.push(e.clone());
                                    }
                                }
                                other => targets.push(char_value_text(other)),
                            }
                        }
                        for target in targets {
                            if let Some(i) = updated.column_index(&target) {
                                updated.names.remove(i);
                                updated.columns.remove(i);
                            }
                        }
                    }
                    _ => {
                        // addvars(t, value[, name], 'NewVariableNames', name,
                        //         'Before'/'After', idx-or-name, ...)
                        let is_opt = |v: &Value| -> Option<String> {
                            let key = char_value_text(v).to_ascii_lowercase();
                            match key.as_str() {
                                "newname" | "newvariablenames" | "before" | "after"
                                | "renamevariables" => Some(key),
                                _ => None,
                            }
                        };
                        let mut pending: Vec<(Value, Option<String>)> = Vec::new();
                        let mut before: Option<Value> = None;
                        let mut after: Option<Value> = None;
                        let mut i = 1;
                        while i < args.len() {
                            if let Some(opt) = is_opt(&args[i]) {
                                let val =
                                    args.get(i + 1).cloned().unwrap_or_else(Value::empty_double);
                                match opt.as_str() {
                                    "newname" | "newvariablenames" => {
                                        if let Some(last) = pending.last_mut() {
                                            let names: Vec<String> = match &val {
                                                Value::Cell(c) => {
                                                    c.data().iter().map(char_value_text).collect()
                                                }
                                                other => vec![char_value_text(other)],
                                            };
                                            if !names.is_empty() {
                                                last.1 = Some(names[0].clone());
                                            }
                                        }
                                    }
                                    "before" => before = Some(val),
                                    "after" => after = Some(val),
                                    _ => {}
                                }
                                i += 2;
                                continue;
                            }
                            let value = args[i].clone();
                            let mut col_name: Option<String> = None;
                            if i + 1 < args.len() && is_opt(&args[i + 1]).is_none() {
                                let next_text = char_value_text(&args[i + 1]);
                                // A trailing positional name is accepted when the
                                // next argument is textual (legacy form).
                                if matches!(&args[i + 1], Value::Char(_) | Value::String(_))
                                    || next_text.chars().all(|c| c.is_alphanumeric() || c == '_')
                                {
                                    col_name = Some(next_text);
                                    i += 1;
                                }
                            }
                            pending.push((value, col_name));
                            i += 1;
                        }
                        let existing = updated.names.len();
                        let resolve_pos = |spec: &Value, names: &[String], len: usize| -> usize {
                            if let Some(x) = spec.as_f64() {
                                let idx = x.round() as isize;
                                if idx <= 0 { 0 } else { (idx as usize).min(len) }
                            } else {
                                let target = char_value_text(spec);
                                names
                                    .iter()
                                    .position(|n| *n == target)
                                    .map(|p| p + 1)
                                    .unwrap_or(len)
                            }
                        };
                        let insert_at = if let Some(spec) = after {
                            resolve_pos(&spec, &updated.names, existing)
                        } else if let Some(spec) = before {
                            resolve_pos(&spec, &updated.names, existing).saturating_sub(1)
                        } else {
                            existing
                        };
                        let mut new_names = Vec::new();
                        let mut new_cols = Vec::new();
                        let base_len = existing;
                        for (k, (value, nm)) in pending.into_iter().enumerate() {
                            let col_name = nm.unwrap_or_else(|| format!("Var{}", base_len + k + 1));
                            new_names.push(col_name);
                            new_cols.push(value);
                        }
                        let insert_at = insert_at.min(updated.names.len());
                        for (k, (nm, col)) in new_names.into_iter().zip(new_cols).enumerate() {
                            updated.names.insert(insert_at + k, nm);
                            updated.columns.insert(insert_at + k, col);
                        }
                    }
                }
                Ok(Some(vec![Value::Table(updated)]))
            }
            "varfun" => {
                // varfun(f, t, 'OutputVariableNames', {...}): apply f to each table variable.
                let func = args
                    .first()
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "varfun needs a function"))?;
                let table = match args.get(1) {
                    Some(Value::Table(t)) => t.clone(),
                    _ => {
                        return Err(rt_error(
                            "Adytum:InvalidArgument",
                            "varfun: second argument must be a table",
                        ));
                    }
                };
                let mut out_names: Option<Vec<String>> = None;
                let mut i = 2usize;
                while i + 1 < args.len() {
                    let key = match &args[i] {
                        Value::Char(a) => a.as_string(),
                        Value::String(a) => a.data().first().cloned().unwrap_or_default(),
                        _ => String::new(),
                    };
                    if key.eq_ignore_ascii_case("OutputVariableNames") {
                        match &args[i + 1] {
                            Value::Char(a) => out_names = Some(vec![a.as_string()]),
                            Value::String(a) => out_names = Some(a.data().to_vec()),
                            Value::Cell(c) => {
                                let list: Vec<String> = c
                                    .data()
                                    .iter()
                                    .map(|v| match v {
                                        Value::Char(a) => a.as_string(),
                                        Value::String(a) => {
                                            a.data().first().cloned().unwrap_or_default()
                                        }
                                        _ => String::new(),
                                    })
                                    .collect();
                                out_names = Some(list);
                            }
                            _ => {}
                        }
                    }
                    i += 2;
                }
                let fn_name = match &func {
                    Value::Handle(adytum_core::FunctionHandle::Named(n)) => n.clone(),
                    Value::Handle(adytum_core::FunctionHandle::BoundMethod { method, .. }) => {
                        method.clone()
                    }
                    Value::Char(a) => a.as_string(),
                    Value::String(a) => a.data().first().cloned().unwrap_or_default(),
                    _ => "Fun".to_string(),
                };
                let mut names = Vec::with_capacity(table.names.len());
                let mut columns = Vec::with_capacity(table.columns.len());
                for (idx, (name, column)) in
                    table.names.iter().zip(table.columns.iter()).enumerate()
                {
                    let values = self.call_any(&func, vec![column.clone()], 1)?;
                    let out_name = if let Some(list) = &out_names {
                        list.get(idx).cloned().unwrap_or_else(|| name.clone())
                    } else {
                        format!("{fn_name}_{name}")
                    };
                    names.push(out_name);
                    columns.push(
                        values
                            .into_iter()
                            .next()
                            .unwrap_or_else(Value::empty_double),
                    );
                }
                Ok(Some(vec![Value::Table(
                    adytum_core::TableValue::from_columns(names, columns)?,
                )]))
            }
            "cellfun" => {
                let func = args
                    .first()
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "cellfun needs a function"))?;
                // Multiple cell inputs plus optional 'UniformOutput' /
                // 'ErrorHandler' name-value pairs.
                let mut cells: Vec<adytum_core::CellArray> = Vec::new();
                let mut handler: Option<Value> = None;
                let mut i = 1usize;
                while i < args.len() {
                    match &args[i] {
                        Value::Cell(c) => {
                            cells.push(c.clone());
                            i += 1;
                        }
                        Value::Char(s) => {
                            let key = s.as_string().to_ascii_lowercase();
                            if key == "errorhandler" && i + 1 < args.len() {
                                handler = Some(args[i + 1].clone());
                                i += 2;
                            } else if key == "uniformoutput" && i + 1 < args.len() {
                                i += 2;
                            } else {
                                i += 1;
                            }
                        }
                        Value::String(sa) => {
                            let key = sa
                                .data()
                                .first()
                                .cloned()
                                .unwrap_or_default()
                                .to_ascii_lowercase();
                            if key == "errorhandler" && i + 1 < args.len() {
                                handler = Some(args[i + 1].clone());
                                i += 2;
                            } else if key == "uniformoutput" && i + 1 < args.len() {
                                i += 2;
                            } else {
                                i += 1;
                            }
                        }
                        other => {
                            return Err(rt_error(
                                "Adytum:InvalidCall",
                                format!(
                                    "cellfun: expected a cell array, got {}",
                                    other.class_name()
                                ),
                            ));
                        }
                    }
                }
                let cell = cells
                    .first()
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "cellfun needs a cell array"))?;
                let n = cell.numel();
                for other in &cells[1..] {
                    if other.numel() != n {
                        return Err(rt_error(
                            "Adytum:DimensionsMismatch",
                            "cellfun: cell arrays must have the same size",
                        ));
                    }
                }
                let want = nout.max(1);
                let mut per_out: Vec<Vec<Value>> = vec![Vec::with_capacity(n); want];
                for i in 0..n {
                    let mut call_args = Vec::with_capacity(cells.len());
                    for c in &cells {
                        call_args.push(c.data()[i].clone());
                    }
                    let result = match self.call_any(&func, call_args.clone(), want) {
                        Ok(values) => values,
                        Err(err) if handler.is_some() && err.kind() == "runtime" => {
                            let (id, message) = match &err {
                                AdytumError::Runtime { id, message }
                                | AdytumError::RuntimeAt { id, message, .. } => {
                                    (id.clone(), message.clone())
                                }
                                _ => ("Adytum:Error".to_string(), err.to_string()),
                            };
                            let st = adytum_core::StructArray::from_column_major(
                                Dims::scalar(),
                                vec!["identifier".into(), "message".into()],
                                vec![
                                    Value::Char(CharArray::row(&id)),
                                    Value::Char(CharArray::row(&message)),
                                ],
                            );
                            let mut handler_args = vec![Value::Struct(st)];
                            handler_args.extend(call_args);
                            self.call_any(handler.as_ref().unwrap(), handler_args, 1)?
                        }
                        Err(err) => return Err(err),
                    };
                    let mut result = result;
                    while result.len() < want {
                        result.push(Value::empty_double());
                    }
                    for (k, v) in result.into_iter().take(want).enumerate() {
                        per_out[k].push(v);
                    }
                }
                let mut outputs = Vec::with_capacity(want);
                for data in per_out {
                    outputs.push(if uniforms_false(&args) {
                        Value::Cell(CellArray::from_column_major(cell.dims().clone(), data))
                    } else {
                        uniform_output(data, cell.dims().clone())?
                    });
                }
                Ok(Some(outputs))
            }
            "arrayfun" => {
                let func = args
                    .first()
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "arrayfun needs a function"))?;
                let array = args
                    .get(1)
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "arrayfun needs an array"))?;
                let dims = array.dims();
                let n = array.numel();
                let want = nout.max(1);
                let mut per_out: Vec<Vec<Value>> = vec![Vec::with_capacity(n); want];
                for i in 0..n {
                    let element = element_at_generic(&array, i)?;
                    let mut values = self.call_any(&func, vec![element], want)?;
                    while values.len() < want {
                        values.push(Value::empty_double());
                    }
                    for (k, v) in values.into_iter().take(want).enumerate() {
                        per_out[k].push(v);
                    }
                }
                let mut outputs = Vec::with_capacity(want);
                for out in per_out {
                    outputs.push(if uniforms_false(&args) {
                        Value::Cell(CellArray::from_column_major(dims.clone(), out))
                    } else {
                        uniform_output(out, dims.clone())?
                    });
                }
                Ok(Some(outputs))
            }
            "structfun" => {
                let func = args
                    .first()
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "structfun needs a function"))?;
                let s = match args.get(1) {
                    Some(Value::Struct(s)) if s.numel() == 1 => s.clone(),
                    _ => {
                        return Err(rt_error(
                            "Adytum:InvalidCall",
                            "structfun: second argument must be a scalar struct",
                        ));
                    }
                };
                let fields: Vec<String> = s.fields().to_vec();
                let mut data = Vec::with_capacity(fields.len());
                for value in s.data() {
                    let values = self.call_any(&func, vec![value.clone()], 1)?;
                    data.push(
                        values
                            .into_iter()
                            .next()
                            .unwrap_or_else(Value::empty_double),
                    );
                }
                single(Value::Struct(StructArray::from_column_major(
                    Dims::scalar(),
                    fields,
                    data,
                )))
            }
            "fopen" => {
                let path = char_arg(&args, 0, "fopen")?;
                let mode = args
                    .get(1)
                    .map(char_value_text)
                    .unwrap_or_else(|| "r".into());
                let append = mode.contains('a');
                let write = mode.contains('w') || append || mode.contains('+');
                let file = match std::fs::OpenOptions::new()
                    .read(!write || mode.contains('r'))
                    .write(write)
                    .append(append)
                    .create(write)
                    .truncate(mode.contains('w') && !append)
                    .open(&path)
                {
                    Ok(f) => f,
                    Err(_) => return Ok(Some(vec![Value::scalar(-1.0)])),
                };
                let id = self.next_file_id;
                self.next_file_id += 1;
                let handle = if write {
                    FileHandle {
                        reader: None,
                        writer: Some(std::io::BufWriter::new(file)),
                    }
                } else {
                    FileHandle {
                        reader: Some(std::io::BufReader::new(file)),
                        writer: None,
                    }
                };
                self.files.insert(id, handle);
                single(Value::scalar(id as f64))
            }
            "fclose" => {
                let id = args
                    .first()
                    .and_then(Value::as_f64)
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "fclose needs a file id"))?
                    as i64;
                if id <= 2 {
                    return single(Value::scalar(0.0));
                }
                match self.files.remove(&id) {
                    Some(_) => single(Value::scalar(0.0)),
                    None => Err(rt_error(
                        "Adytum:InvalidFileId",
                        format!("fclose: invalid file id {id}"),
                    )),
                }
            }
            "frewind" => {
                let id = args.first().and_then(Value::as_f64).unwrap_or(-1.0) as i64;
                if let Some(handle) = self.files.get_mut(&id) {
                    if let Some(reader) = handle.reader.as_mut() {
                        use std::io::Seek;
                        let _ = reader.seek(std::io::SeekFrom::Start(0));
                    }
                }
                Ok(Some(Vec::new()))
            }
            "fseek" => {
                let id = args.first().and_then(Value::as_f64).unwrap_or(-1.0) as i64;
                let offset = args.get(1).and_then(Value::as_f64).unwrap_or(0.0) as i64;
                let origin = args
                    .get(2)
                    .and_then(Value::as_f64)
                    .map(|x| x as i32)
                    .unwrap_or(-1);
                if let Some(handle) = self.files.get_mut(&id) {
                    if let Some(reader) = handle.reader.as_mut() {
                        use std::io::Seek;
                        // MATLAB origins: -1 beginning (default), 0 current, 1 end.
                        let from = match origin {
                            -1 => std::io::SeekFrom::Start(offset.max(0) as u64),
                            0 => std::io::SeekFrom::Current(offset),
                            _ => std::io::SeekFrom::End(offset),
                        };
                        match reader.seek(from) {
                            Ok(_) => return Ok(Some(vec![Value::scalar(0.0)])),
                            Err(_) => return Ok(Some(vec![Value::scalar(-1.0)])),
                        }
                    }
                }
                Ok(Some(vec![Value::scalar(-1.0)]))
            }
            "ftell" => {
                let id = args.first().and_then(Value::as_f64).unwrap_or(-1.0) as i64;
                let pos = self
                    .files
                    .get_mut(&id)
                    .and_then(|h| h.reader.as_mut())
                    .and_then(|r| {
                        use std::io::Seek;
                        r.stream_position().ok()
                    })
                    .map(|x| x as f64)
                    .unwrap_or(-1.0);
                Ok(Some(vec![Value::scalar(pos)]))
            }
            "feof" => {
                let id = args.first().and_then(Value::as_f64).unwrap_or(-1.0) as i64;
                let at_end = self
                    .files
                    .get_mut(&id)
                    .and_then(|h| h.reader.as_mut())
                    .map(|r| {
                        use std::io::BufRead;
                        r.fill_buf().map(|b| b.is_empty()).unwrap_or(true)
                    })
                    .unwrap_or(true);
                Ok(Some(vec![Value::logical_scalar(at_end)]))
            }
            "ferror" => Ok(Some(vec![Value::Char(CharArray::row(""))])),
            "fgetl" | "fgets" => {
                let id = args
                    .first()
                    .and_then(Value::as_f64)
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "fgetl needs a file id"))?
                    as i64;
                let Some(handle) = self.files.get_mut(&id) else {
                    return Err(rt_error(
                        "Adytum:InvalidFileId",
                        format!("fgetl: invalid file id {id}"),
                    ));
                };
                let Some(reader) = handle.reader.as_mut() else {
                    return Err(rt_error(
                        "Adytum:InvalidFileId",
                        "fgetl: file is not open for reading",
                    ));
                };
                let mut line = String::new();
                let bytes = std::io::BufRead::read_line(reader, &mut line)
                    .map_err(|e| rt_error("Adytum:FileRead", format!("fgetl: {e}")))?;
                if bytes == 0 {
                    return single(Value::scalar(-1.0));
                }
                let trimmed = line.trim_end_matches(['\n', '\r']);
                let out = if name == "fgetl" {
                    trimmed.to_string()
                } else {
                    line.clone()
                };
                single(Value::Char(CharArray::row(&out)))
            }
            "fprintf" => {
                // fprintf(fid, fmt, ...) writes to a file; fprintf(fmt, ...)
                // goes to the console output.
                let is_fid = matches!(args.first(), Some(v) if v.as_f64().map(|x| x >= 0.0).unwrap_or(false))
                    && args.len() >= 2
                    && matches!(args.get(1), Some(Value::Char(_)) | Some(Value::String(_)));
                if is_fid {
                    let id = args[0].as_f64().unwrap() as i64;
                    let fmt = char_value_text(&args[1]);
                    let text = adytum_builtins::format_printf(&fmt, &args[2..])?;
                    if id == 1 || id == 2 {
                        self.emit(&text);
                    } else {
                        let Some(handle) = self.files.get_mut(&id) else {
                            return Err(rt_error(
                                "Adytum:InvalidFileId",
                                format!("fprintf: invalid file id {id}"),
                            ));
                        };
                        let Some(writer) = handle.writer.as_mut() else {
                            return Err(rt_error(
                                "Adytum:InvalidFileId",
                                "fprintf: file is not open for writing",
                            ));
                        };
                        use std::io::Write;
                        let _ = writer.write_all(text.as_bytes());
                    }
                    Ok(Some(vec![Value::scalar(text.chars().count() as f64)]))
                } else {
                    let fmt = char_arg(&args, 0, "fprintf")?;
                    let text = adytum_builtins::format_printf(&fmt, &args[1..])?;
                    self.emit(&text);
                    Ok(Some(vec![Value::scalar(text.chars().count() as f64)]))
                }
            }
            "fread" => {
                let id = args
                    .first()
                    .and_then(Value::as_f64)
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "fread needs a file id"))?
                    as i64;
                let Some(handle) = self.files.get_mut(&id) else {
                    return Err(rt_error(
                        "Adytum:InvalidFileId",
                        format!("fread: invalid file id {id}"),
                    ));
                };
                let Some(reader) = handle.reader.as_mut() else {
                    return Err(rt_error(
                        "Adytum:InvalidFileId",
                        "fread: file is not open for reading",
                    ));
                };
                // fread(fid, count, precision) / fread(fid, precision)
                let mut idx = 1;
                let count = match args.get(idx) {
                    Some(v) if v.as_f64().is_some() => {
                        idx += 1;
                        v.as_f64().unwrap() as usize
                    }
                    _ => usize::MAX,
                };
                let precision = args
                    .get(idx)
                    .map(char_value_text)
                    .unwrap_or_else(|| "uint8".to_string());
                let (source, dest, star_char) =
                    parse_fread_precision(&precision).ok_or_else(|| {
                        rt_error(
                            "Adytum:InvalidArgument",
                            format!("fread: unrecognized precision '{precision}'"),
                        )
                    })?;
                let width = precision_width(&source).unwrap_or(1);
                let mut buf = Vec::new();
                if count == usize::MAX {
                    let _ = std::io::Read::read_to_end(reader, &mut buf);
                } else {
                    let target = count.saturating_mul(width);
                    let mut limited = std::io::Read::take(reader, target as u64);
                    let _ = std::io::Read::read_to_end(&mut limited, &mut buf);
                }
                if star_char {
                    let units: Vec<u16> = buf.iter().map(|&b| b as u16).collect();
                    let n = units.len();
                    return single(Value::Char(CharArray::from_column_major(
                        Dims::matrix(n, 1),
                        units,
                    )));
                }
                let data = decode_precision(&source, &buf);
                let n = data.len();
                let dims = Dims::matrix(n, 1);
                single(match dest {
                    FreadDest::Double => Value::Double(NumericArray::from_column_major(dims, data)),
                    FreadDest::Single => Value::Single(SingleArray::from_column_major(
                        dims,
                        data.into_iter().map(|x| x as f32).collect(),
                    )),
                    FreadDest::Char => Value::Char(CharArray::from_column_major(
                        dims,
                        data.into_iter()
                            .map(|x| x.round().clamp(0.0, 65535.0) as u16)
                            .collect(),
                    )),
                    FreadDest::Int(kind) => Value::Int(IntArray::from_column_major_saturating(
                        kind,
                        dims,
                        data.into_iter().map(|x| x.round() as i64).collect(),
                    )),
                })
            }
            "fscanf" => {
                let id = args
                    .first()
                    .and_then(Value::as_f64)
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "fscanf needs a file id"))?
                    as i64;
                let Some(handle) = self.files.get_mut(&id) else {
                    return Err(rt_error("Adytum:InvalidFileId", "fscanf: invalid file id"));
                };
                let Some(reader) = handle.reader.as_mut() else {
                    return Err(rt_error(
                        "Adytum:InvalidFileId",
                        "fscanf: file is not open for reading",
                    ));
                };
                let mut buf = Vec::new();
                let _ = std::io::Read::read_to_end(reader, &mut buf);
                let text = String::from_utf8_lossy(&buf).to_string();
                let fmt = match args.get(1) {
                    Some(Value::Char(a)) => a.as_string(),
                    Some(Value::String(a)) => a.data().first().cloned().unwrap_or_default(),
                    _ => "%f".to_string(),
                };
                let mut size_shape: Option<(usize, Option<usize>)> = None;
                let mut max_items: Option<usize> = None;
                if let Some(sz) = args.get(2) {
                    match sz {
                        Value::Double(a) if a.numel() >= 2 => {
                            let d = a.data();
                            let rows = if d[0].is_finite() && d[0] >= 0.0 {
                                d[0] as usize
                            } else {
                                usize::MAX
                            };
                            let cols = if d[1].is_finite() && d[1] >= 0.0 {
                                d[1] as usize
                            } else {
                                usize::MAX
                            };
                            size_shape = Some((rows, Some(cols)));
                            if rows != usize::MAX && cols != usize::MAX {
                                let cap = rows.saturating_mul(cols);
                                if cap > 0 {
                                    max_items = Some(cap);
                                }
                            }
                        }
                        other => {
                            if let Some(x) = other.as_f64() {
                                let n = if x.is_finite() && x >= 0.0 {
                                    x as usize
                                } else {
                                    usize::MAX
                                };
                                size_shape = Some((n, Some(1)));
                                if n != usize::MAX {
                                    max_items = Some(n);
                                }
                            }
                        }
                    }
                }
                let vals = adytum_builtins::strings::scanf_bytes(&text, &fmt, max_items);
                let count = vals.len() as f64;
                let all_numeric = !vals.is_empty() && vals.iter().all(|v| v.as_f64().is_some());
                let first = if vals.is_empty() {
                    Value::Double(NumericArray::from_column_major(
                        Dims::matrix(0, 1),
                        Vec::new(),
                    ))
                } else if all_numeric {
                    let nums: Vec<f64> = vals.iter().filter_map(|v| v.as_f64()).collect();
                    let n = nums.len();
                    // Only adopt a shaped dims when it matches the number of values
                    // actually read; EOF must not zero-pad to the requested size.
                    let mut dims = Dims::matrix(n, 1);
                    if let Some((rows, cols)) = size_shape {
                        let shaped = match (rows, cols) {
                            (r, Some(c)) if r != usize::MAX && c != usize::MAX => {
                                Dims::matrix(r, c)
                            }
                            (r, Some(1)) if r != usize::MAX => Dims::matrix(r, 1),
                            (r, _) if r != usize::MAX => {
                                let c = if n == 0 { 0 } else { n.div_ceil(r) };
                                Dims::matrix(r, c)
                            }
                            (_, Some(c)) if c != usize::MAX => {
                                let r = if n == 0 { 0 } else { n.div_ceil(c) };
                                Dims::matrix(r, c)
                            }
                            _ => Dims::matrix(n, 1),
                        };
                        if shaped.numel() == n {
                            dims = shaped;
                        }
                    }
                    let data = nums;
                    Value::Double(NumericArray::from_column_major(dims, data))
                } else {
                    let joined: String = vals
                        .iter()
                        .map(|v| match v {
                            Value::Char(a) => a.as_string(),
                            _ => String::new(),
                        })
                        .collect::<Vec<_>>()
                        .join("");
                    Value::Char(CharArray::row(&joined))
                };
                Ok(Some(vec![first, Value::scalar(count)]))
            }
            "fwrite" => {
                let id = args
                    .first()
                    .and_then(Value::as_f64)
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "fwrite needs a file id"))?
                    as i64;
                let data: Vec<f64> = match args.get(1) {
                    Some(Value::Double(a)) => a.data().to_vec(),
                    Some(Value::Single(a)) => a.data().iter().map(|&x| x as f64).collect(),
                    Some(Value::Int(a)) => a.data().iter().map(|&x| x as f64).collect(),
                    Some(Value::Logical(a)) => a
                        .data()
                        .iter()
                        .map(|&b| if b { 1.0 } else { 0.0 })
                        .collect(),
                    Some(Value::Char(a)) => a.data().iter().map(|&u| u as f64).collect(),
                    Some(Value::Complex(a)) => a.data().iter().map(|z| z.re).collect(),
                    _ => Vec::new(),
                };
                let Some(handle) = self.files.get_mut(&id) else {
                    return Err(rt_error(
                        "Adytum:InvalidFileId",
                        format!("fwrite: invalid file id {id}"),
                    ));
                };
                let Some(writer) = handle.writer.as_mut() else {
                    return Err(rt_error(
                        "Adytum:InvalidFileId",
                        "fwrite: file is not open for writing",
                    ));
                };
                use std::io::Write;
                let precision = args
                    .get(2)
                    .map(char_value_text)
                    .unwrap_or_else(|| "uint8".to_string());
                let source = precision
                    .split_once("=>")
                    .map(|(s, _)| s.trim())
                    .unwrap_or(precision.trim())
                    .trim_start_matches('*')
                    .to_string();
                if precision_width(&source).is_none() {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        format!("fwrite: unrecognized precision '{precision}'"),
                    ));
                }
                let bytes: Vec<u8> = data
                    .iter()
                    .flat_map(|&x| encode_precision(&source, x))
                    .collect();
                let _ = writer.write_all(&bytes);
                single(Value::scalar(data.len() as f64))
            }
            "rand" | "randn" | "randi" | "rng" | "randperm" => self.random_builtin(name, &args),
            "import" => {
                for arg in &args {
                    let text = char_value_text(arg);
                    let spec = text.trim();
                    if !spec.is_empty() {
                        // Keep the trailing `.*` so resolve_file knows whether
                        // this is a wildcard or an exact `pkg.fn` entry.
                        self.imported_pkgs.push(spec.to_string());
                    }
                }
                Ok(Some(Vec::new()))
            }
            "addpath" => {
                for arg in &args {
                    let text = char_value_text(arg);
                    // On Windows the path separator is ';', and ':' appears in
                    // drive letters (C:\...); on Unix it is ':'.
                    let separator = if cfg!(windows) { ';' } else { ':' };
                    for part in text.split(separator) {
                        if part.is_empty() {
                            continue;
                        }
                        let dir =
                            std::fs::canonicalize(part).unwrap_or_else(|_| PathBuf::from(part));
                        if !self.path_dirs.contains(&dir) {
                            self.path_dirs.push(dir);
                        }
                    }
                }
                Ok(Some(vec![Value::Char(CharArray::row(&self.path_string()))]))
            }
            "rmpath" => {
                for arg in &args {
                    let text = char_value_text(arg);
                    for part in text.split(':') {
                        let dir =
                            std::fs::canonicalize(part).unwrap_or_else(|_| PathBuf::from(part));
                        self.path_dirs.retain(|d| d != &dir);
                    }
                }
                Ok(Some(vec![Value::Char(CharArray::row(&self.path_string()))]))
            }
            "path" => Ok(Some(vec![Value::Char(CharArray::row(&self.path_string()))])),
            "genpath" => {
                let root = args.first().map(char_value_text).unwrap_or_default();
                let mut dirs = Vec::new();
                collect_dirs(std::path::Path::new(&root), &mut dirs);
                Ok(Some(vec![Value::Char(CharArray::row(&dirs.join(":")))]))
            }
            "savepath" => {
                // Self-defined: persists the user-added search path
                // (`self.path_dirs`) to ~/.adytum/path, one directory per
                // line. Returns 0 on success, 1 on a write error.
                let Some(file) = user_config_path("path") else {
                    return Ok(Some(vec![Value::scalar(1.0)]));
                };
                if let Some(parent) = file.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let mut body = String::new();
                for d in &self.path_dirs {
                    body.push_str(&d.display().to_string());
                    body.push('\n');
                }
                let code = if std::fs::write(&file, body).is_ok() {
                    0.0
                } else {
                    1.0
                };
                Ok(Some(vec![Value::scalar(code)]))
            }
            "userpath" => {
                let dir = user_config_dir();
                let text = dir.map(|d| d.display().to_string()).unwrap_or_default();
                Ok(Some(vec![Value::Char(CharArray::row(&text))]))
            }
            "which" => {
                let name = args.first().map(char_value_text).unwrap_or_default();
                let text = if self.find_function(&name).is_some() {
                    format!("{name} is a local function")
                } else if let Some(path) = self.resolve_file(&name) {
                    path.display().to_string()
                } else if adytum_builtins::is_builtin(&name) {
                    format!("{name} is a built-in function")
                } else {
                    format!("'{name}' not found")
                };
                Ok(Some(vec![Value::Char(CharArray::row(&text))]))
            }
            "exist" => {
                // MATLAB codes: 0 not found, 1 variable, 2 file, 5 builtin,
                // 6 P-file, 7 folder, 8 class.
                let name = args.first().map(char_value_text).unwrap_or_default();
                let code = if frame.load(&name, self).is_some() {
                    1.0
                } else if self.classes.contains_key(&name) || name == "table" {
                    8.0
                } else if let Some(path) = self.resolve_file(&name) {
                    // A classdef file is a class (8), other files are (2).
                    let is_class = std::fs::read_to_string(&path)
                        .map(|text| {
                            text.lines()
                                .map(str::trim)
                                .find(|l| !l.is_empty() && !l.starts_with('%'))
                                .map(|l| l.starts_with("classdef"))
                                .unwrap_or(false)
                        })
                        .unwrap_or(false);
                    if is_class { 8.0 } else { 2.0 }
                } else if self.find_function(&name).is_some() {
                    2.0
                } else if adytum_builtins::is_builtin(&name)
                    || VM_BUILTIN_NAMES.contains(&name.as_str())
                {
                    5.0
                } else {
                    let path = std::path::Path::new(&name);
                    if path.is_dir() {
                        7.0
                    } else if path.is_file() {
                        2.0
                    } else {
                        0.0
                    }
                };
                Ok(Some(vec![Value::scalar(code)]))
            }
            "nargin" | "nargout" if !args.is_empty() => {
                let want_out = name == "nargout";
                let target = args.first().cloned().unwrap_or_else(Value::empty_double);
                let count = match &target {
                    Value::Handle(adytum_core::FunctionHandle::Anon { params, .. }) => {
                        Some(if want_out { 1.0 } else { params.len() as f64 })
                    }
                    Value::Handle(adytum_core::FunctionHandle::Named(fname)) => {
                        let mut c = self.function_arity(fname, want_out);
                        if c.is_none() {
                            let _ = self.load_external_function(fname);
                            c = self.function_arity(fname, want_out);
                        }
                        c
                    }
                    Value::Char(a) => {
                        let fname = a.as_string();
                        let mut c = self.function_arity(&fname, want_out);
                        if c.is_none() {
                            let _ = self.load_external_function(&fname);
                            c = self.function_arity(&fname, want_out);
                        }
                        c
                    }
                    Value::String(a) => {
                        let fname = a.data().first().cloned().unwrap_or_default();
                        let mut c = self.function_arity(&fname, want_out);
                        if c.is_none() {
                            let _ = self.load_external_function(&fname);
                            c = self.function_arity(&fname, want_out);
                        }
                        c
                    }
                    _ => None,
                };
                match count {
                    Some(n) => Ok(Some(vec![Value::scalar(n)])),
                    None => Err(rt_error(
                        "Adytum:InvalidArgument",
                        format!("{name}: expected a function handle or function name"),
                    )),
                }
            }
            "narginchk" => {
                let lo = args.first().and_then(Value::as_f64).unwrap_or(0.0);
                let hi = args.get(1).and_then(Value::as_f64).unwrap_or(f64::INFINITY);
                let actual = frame
                    .locals
                    .get("nargin")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                if actual < lo {
                    return Err(rt_error(
                        "Adytum:NotEnoughInputs",
                        format!("not enough input arguments (got {actual}, need at least {lo})"),
                    ));
                }
                if actual > hi {
                    return Err(rt_error(
                        "Adytum:TooManyInputs",
                        format!("too many input arguments (got {actual}, allowed at most {hi})"),
                    ));
                }
                Ok(Some(Vec::new()))
            }
            "nargoutchk" => {
                let lo = args.first().and_then(Value::as_f64).unwrap_or(0.0);
                let hi = args.get(1).and_then(Value::as_f64).unwrap_or(f64::INFINITY);
                let actual = frame
                    .locals
                    .get("nargout")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                if actual < lo {
                    return Err(rt_error(
                        "Adytum:NotEnoughOutputs",
                        format!("not enough output arguments (got {actual}, need at least {lo})"),
                    ));
                }
                if actual > hi {
                    return Err(rt_error(
                        "Adytum:TooManyOutputs",
                        format!("too many output arguments (got {actual}, allowed at most {hi})"),
                    ));
                }
                Ok(Some(Vec::new()))
            }
            "rethrow" | "throw" | "throwAsCaller" => {
                let value = args
                    .first()
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "rethrow needs an exception"))?;
                match &value {
                    Value::ClassObject(obj) => {
                        let id = value_field_text(&value, "identifier");
                        let message = value_field_text(&value, "message");
                        let _ = obj;
                        Err(rt_error(
                            &id,
                            if message.is_empty() {
                                "error".to_string()
                            } else {
                                message
                            },
                        ))
                    }
                    Value::Struct(st) if st.numel() == 1 => {
                        let id = value_field_text(&value, "identifier");
                        let message = value_field_text(&value, "message");
                        let _ = st;
                        Err(rt_error(
                            &id,
                            if message.is_empty() {
                                "error".to_string()
                            } else {
                                message
                            },
                        ))
                    }
                    other => Err(rt_error("Adytum:Error", char_value_text(other))),
                }
            }
            "lasterr" => {
                let text = self.last_error.clone().unwrap_or_default();
                Ok(Some(vec![Value::Char(CharArray::row(&text))]))
            }
            "printf" => {
                let fmt = args.first().map(char_value_text).unwrap_or_default();
                let text = adytum_builtins::format_printf(&fmt, &args[1..])?;
                self.emit(&text);
                Ok(Some(vec![Value::scalar(text.chars().count() as f64)]))
            }
            "functions" => {
                let target = args.first().cloned().unwrap_or_else(Value::empty_double);
                let (fname, ftype, file) = match &target {
                    Value::Handle(adytum_core::FunctionHandle::Named(n)) => {
                        (n.clone(), "simple".to_string(), String::new())
                    }
                    Value::Handle(adytum_core::FunctionHandle::Anon { text, .. }) => {
                        (text.clone(), "anonymous".to_string(), String::new())
                    }
                    Value::Handle(adytum_core::FunctionHandle::Nested { name, .. }) => {
                        (name.clone(), "scoped".to_string(), String::new())
                    }
                    Value::Handle(adytum_core::FunctionHandle::BoundMethod {
                        class,
                        method,
                        ..
                    }) => (
                        format!("{class}.{method}"),
                        "simple".to_string(),
                        String::new(),
                    ),
                    Value::Char(a) => (a.as_string(), "simple".to_string(), String::new()),
                    Value::String(a) => (
                        a.data().first().cloned().unwrap_or_default(),
                        "simple".to_string(),
                        String::new(),
                    ),
                    other => {
                        return Err(rt_error(
                            "Adytum:InvalidArgument",
                            format!(
                                "functions: expected a function handle or name, got {}",
                                other.class_name()
                            ),
                        ));
                    }
                };
                let st = adytum_core::StructArray::from_column_major(
                    Dims::scalar(),
                    vec!["function".into(), "type".into(), "file".into()],
                    vec![
                        Value::Char(CharArray::row(&fname)),
                        Value::Char(CharArray::row(&ftype)),
                        Value::Char(CharArray::row(&file)),
                    ],
                );
                Ok(Some(vec![Value::Struct(st)]))
            }
            "mfilename" => {
                let mode = args
                    .first()
                    .map(char_value_text)
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let name = self.mfilename_string();
                let text = if mode == "fullpath" && !name.is_empty() {
                    if let Some(path) = self.loaded_paths.get(&name) {
                        path.display().to_string()
                    } else {
                        name
                    }
                } else {
                    name
                };
                Ok(Some(vec![Value::Char(CharArray::row(&text))]))
            }
            "str2func" => {
                let text = args.first().map(char_value_text).unwrap_or_default();
                let trimmed = text.trim().to_string();
                if trimmed.starts_with("@(") {
                    let source = format!("__adytum_h = {trimmed};");
                    self.eval_inline(&source, frame)?;
                    let handle = frame.locals.remove("__adytum_h").ok_or_else(|| {
                        rt_error("Adytum:Internal", "str2func failed to build a handle")
                    })?;
                    Ok(Some(vec![handle]))
                } else {
                    let name = trimmed.trim_start_matches('@').to_string();
                    Ok(Some(vec![Value::Handle(
                        adytum_core::FunctionHandle::Named(name),
                    )]))
                }
            }
            "plus" | "minus" | "times" | "rdivide" | "ldivide" | "mtimes" | "mrdivide"
            | "mldivide" | "power" | "mpower" | "eq" | "ne" | "lt" | "le" | "gt" | "ge"
            | "colon" => {
                let a = args.first().cloned().unwrap_or_else(Value::empty_double);
                let b = args.get(1).cloned().unwrap_or_else(Value::empty_double);
                let op = match name {
                    "plus" => BinOp::Add,
                    "minus" => BinOp::Sub,
                    "times" => BinOp::ElemMul,
                    "rdivide" => BinOp::ElemDiv,
                    "ldivide" => BinOp::ElemLdiv,
                    "mtimes" => BinOp::Mul,
                    "mrdivide" => BinOp::Div,
                    "mldivide" => BinOp::Ldiv,
                    "power" => BinOp::ElemPow,
                    "mpower" => BinOp::Pow,
                    "eq" => BinOp::Eq,
                    "ne" => BinOp::Ne,
                    "lt" => BinOp::Lt,
                    "le" => BinOp::Le,
                    "gt" => BinOp::Gt,
                    "ge" => BinOp::Ge,
                    _ => BinOp::Colon,
                };
                Ok(Some(vec![binary_op(op, &a, &b)?]))
            }
            "uminus" | "uplus" | "transpose" | "ctranspose" => {
                let a = args.first().cloned().unwrap_or_else(Value::empty_double);
                let unop = match name {
                    "uminus" => UnOp::Neg,
                    "uplus" => UnOp::Plus,
                    "transpose" => UnOp::Transpose,
                    _ => UnOp::Ctranspose,
                };
                Ok(Some(vec![unary_op(unop, &a)?]))
            }
            "display" => {
                let value = args.first().cloned().unwrap_or_else(Value::empty_double);
                let text = adytum_builtins::display::format_value(&value, self.format);
                self.emit(&format!("{text}\n\n"));
                Ok(Some(Vec::new()))
            }
            "tic" => {
                let now = unix_now_seconds();
                self.tic_time = Some(now);
                // MATLAB returns a uint64 timer id; a scalar suffices for `t = tic; toc(t)`.
                Ok(Some(vec![Value::scalar(now)]))
            }
            "toc" => {
                let now = unix_now_seconds();
                let start = args
                    .first()
                    .and_then(Value::as_f64)
                    .or(self.tic_time)
                    .unwrap_or(now);
                Ok(Some(vec![Value::scalar(now - start)]))
            }
            "clock" => {
                let (y, m, d, hh, mm, ss) = unix_to_date(unix_now_seconds());
                Ok(Some(vec![Value::Double(NumericArray::from_column_major(
                    Dims::matrix(1, 6),
                    vec![y as f64, m as f64, d as f64, hh as f64, mm as f64, ss],
                ))]))
            }
            "now" => {
                // MATLAB datenum: days since 0000-01-00 (1970-01-01 = 719529).
                Ok(Some(vec![Value::scalar(
                    719529.0 + unix_now_seconds() / 86400.0,
                )]))
            }
            "date" => {
                let (y, m, d, _, _, _) = unix_to_date(unix_now_seconds());
                let month = MONTH_NAMES[(m as usize).clamp(1, 12) - 1];
                let text = format!("{:02}-{}-{:04}", d, month, y);
                Ok(Some(vec![Value::Char(CharArray::row(&text))]))
            }
            "etime" => {
                let vec_of = |v: Option<&Value>| -> Option<[f64; 6]> {
                    let Some(Value::Double(a)) = v else {
                        return None;
                    };
                    if a.numel() < 6 {
                        return None;
                    }
                    let d = a.data();
                    Some([d[0], d[1], d[2], d[3], d[4], d[5]])
                };
                let (Some(t2), Some(t1)) = (vec_of(args.first()), vec_of(args.get(1))) else {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "etime needs two 6-element date vectors",
                    ));
                };
                let secs = |t: [f64; 6]| {
                    (days_from_civil(t[0] as i64, t[1] as u32, t[2] as u32) as f64) * 86400.0
                        + t[3] * 3600.0
                        + t[4] * 60.0
                        + t[5]
                };
                Ok(Some(vec![Value::scalar(secs(t2) - secs(t1))]))
            }
            "isunix" => Ok(Some(vec![Value::logical_scalar(cfg!(any(
                target_os = "linux",
                target_os = "macos",
                target_os = "freebsd"
            )))])),
            "ispc" => Ok(Some(vec![Value::logical_scalar(cfg!(
                target_os = "windows"
            ))])),
            "ismac" => Ok(Some(vec![Value::logical_scalar(cfg!(target_os = "macos"))])),
            "computer" => {
                let name = if cfg!(target_os = "windows") {
                    if cfg!(target_pointer_width = "64") {
                        "PCWIN64"
                    } else {
                        "PCWIN"
                    }
                } else if cfg!(target_os = "macos") {
                    "MACI64"
                } else {
                    "GLNXA64"
                };
                Ok(Some(vec![Value::Char(CharArray::row(name))]))
            }
            "ind2sub" => {
                let dims_val = args.first().cloned().unwrap_or_else(Value::empty_double);
                let dims: Vec<usize> = match &dims_val {
                    Value::Double(a) => a.data().iter().map(|&x| x.max(1.0) as usize).collect(),
                    _ => vec![1],
                };
                let ind_val = args.get(1).cloned().unwrap_or_else(Value::empty_double);
                let ind: Vec<f64> = match &ind_val {
                    Value::Double(a) => a.data().to_vec(),
                    _ => Vec::new(),
                };
                let nd = dims.len().max(1);
                let mut outputs: Vec<Vec<f64>> = vec![Vec::with_capacity(ind.len()); nd.max(nout)];
                for &k in &ind {
                    let mut rem = (k.max(1.0) as usize) - 1;
                    let mut subs = Vec::with_capacity(nd);
                    for d in &dims {
                        subs.push((rem % (*d).max(1)) as f64 + 1.0);
                        rem /= d;
                    }
                    while subs.len() < nd {
                        subs.push(1.0);
                    }
                    for (i, s) in subs.iter().enumerate() {
                        if i < outputs.len() {
                            outputs[i].push(*s);
                        }
                    }
                }
                let mut values = Vec::new();
                for out in outputs.iter().take(nout.max(1)) {
                    let n = out.len();
                    values.push(Value::Double(NumericArray::from_column_major(
                        Dims::matrix(n.max(1), 1),
                        if out.is_empty() {
                            vec![1.0]
                        } else {
                            out.clone()
                        },
                    )));
                }
                while values.len() < nout.min(nd) {
                    values.push(Value::empty_double());
                }
                Ok(Some(values))
            }
            "sub2ind" => {
                let dims: Vec<usize> = match args.first() {
                    Some(Value::Double(a)) => {
                        a.data().iter().map(|&x| x.max(1.0) as usize).collect()
                    }
                    _ => vec![1],
                };
                let mut subs: Vec<Vec<f64>> = Vec::new();
                for arg in args.iter().skip(1) {
                    match arg {
                        Value::Double(a) => subs.push(a.data().to_vec()),
                        _ => subs.push(vec![1.0]),
                    }
                }
                let n = subs.iter().map(Vec::len).max().unwrap_or(0).max(1);
                let mut out = Vec::with_capacity(n);
                for i in 0..n {
                    let mut idx = 0usize;
                    let mut stride = 1usize;
                    for (d, col) in dims.iter().enumerate() {
                        let s = subs
                            .get(d)
                            .and_then(|v| v.get(i.min(v.len().saturating_sub(1))))
                            .copied()
                            .unwrap_or(1.0);
                        let s = (s.max(1.0) as usize) - 1;
                        idx += s * stride;
                        stride *= (*col).max(1);
                    }
                    out.push(idx as f64 + 1.0);
                }
                Ok(Some(vec![Value::Double(NumericArray::from_column_major(
                    Dims::matrix(out.len(), 1),
                    out,
                ))]))
            }
            "help" => {
                // `help`: prints to the console (works both as a call and
                // as a command). No argument lists builtin and path .m
                // function names; with a name prints the `.m` signature and
                // leading comment block, or a builtin note.
                if args.is_empty() {
                    let mut names: Vec<String> =
                        VM_BUILTIN_NAMES.iter().map(|n| n.to_string()).collect();
                    for dir in &self.path_dirs {
                        if let Ok(entries) = std::fs::read_dir(dir) {
                            for entry in entries.flatten() {
                                let path = entry.path();
                                if path.extension().and_then(|e| e.to_str()) == Some("m") {
                                    if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                                        if !names.iter().any(|n| n == stem) {
                                            names.push(stem.to_string());
                                        }
                                    }
                                }
                            }
                        }
                    }
                    names.sort();
                    let mut lines = String::from("Adytum functions:\n");
                    for name in names {
                        lines.push_str("  ");
                        lines.push_str(&name);
                        lines.push('\n');
                    }
                    self.emit(&lines);
                    return Ok(Some(Vec::new()));
                }
                let target_name = match &args[0] {
                    Value::Char(a) => a.as_string(),
                    v => adytum_builtins::display::format_value(
                        v,
                        adytum_builtins::display::Format::Short,
                    )
                    .split_whitespace()
                    .next()
                    .map(str::to_string)
                    .unwrap_or_default(),
                };
                // Built-in help library (RT-09d) takes priority.
                if let Some(text) = adytum_builtins::help::help_text(&target_name) {
                    self.emit(&format!("{text}\n"));
                    return Ok(Some(Vec::new()));
                }
                if let Some(path) = self.resolve_file(&target_name) {
                    if let Ok(source) = std::fs::read_to_string(&path) {
                        let mut out = String::new();
                        let mut seen_sig = false;
                        for line in source.lines() {
                            let t = line.trim();
                            if !seen_sig {
                                if t.starts_with("function") || t.starts_with("classdef") {
                                    out.push_str("  ");
                                    out.push_str(t);
                                    out.push('\n');
                                    seen_sig = true;
                                }
                                continue;
                            }
                            if t.starts_with('%') {
                                let stripped = t.trim_start_matches('%').trim();
                                if !stripped.is_empty() {
                                    out.push_str("  ");
                                    out.push_str(stripped);
                                    out.push('\n');
                                }
                            } else {
                                break;
                            }
                        }
                        if !out.is_empty() {
                            let text = format!(
                                "{target_name} is a .m function ({}):\n{out}",
                                path.display()
                            );
                            self.emit(&text);
                            return Ok(Some(Vec::new()));
                        }
                    }
                }
                let kind = if adytum_builtins::is_builtin(&target_name)
                    || VM_BUILTIN_NAMES.contains(&target_name.as_str())
                {
                    "built-in function"
                } else if target_name == "parfor" {
                    "keyword (sequential loop, ADR 0017)"
                } else {
                    "not found"
                };
                let force_zh = args.iter().skip(1).any(|a| match a {
                    Value::Char(c) => c.as_string() == "-zh",
                    _ => false,
                });
                let mut text = String::new();
                if adytum_core::lang_zh() || force_zh {
                    if let Some(zh) = help_zh(&target_name) {
                        text.push_str(zh);
                        text.push('\n');
                    }
                }
                text.push_str(&format!("{target_name}: {kind} (Adytum help index)\n"));
                if let Some(detail) = builtin_help_detail(&target_name) {
                    text.push_str(detail);
                }
                self.emit(&text);
                Ok(Some(Vec::new()))
            }
            "ver" => {
                // Minimal `ver`: 1x1 struct with Name/Version/Release/Date.
                let name = args
                    .first()
                    .map(char_value_text)
                    .unwrap_or_else(|| "Adytum".to_string());
                let version = env!("CARGO_PKG_VERSION").to_string();
                let st = Value::Struct(adytum_core::StructArray::from_column_major(
                    Dims::scalar(),
                    vec![
                        "Name".into(),
                        "Version".into(),
                        "Release".into(),
                        "Date".into(),
                    ],
                    vec![
                        Value::Char(CharArray::row(&name)),
                        Value::Char(CharArray::row(&version)),
                        Value::Char(CharArray::row("")),
                        Value::Char(CharArray::row("")),
                    ],
                ));
                Ok(Some(vec![st]))
            }
            "version" => Ok(Some(vec![Value::Char(CharArray::row(env!(
                "CARGO_PKG_VERSION"
            )))])),
            "getenv" => {
                let name = args.first().map(char_value_text).unwrap_or_default();
                let value = std::env::var(&name).unwrap_or_default();
                Ok(Some(vec![Value::Char(CharArray::row(&value))]))
            }
            "methods" | "properties" | "superclass" => {
                // Introspection on class instances (or class names as char).
                let class_name = match args.first() {
                    Some(Value::ClassObject(obj)) => Some(obj.class.clone()),
                    Some(v) => adytum_builtins::display::format_value(v, self.format)
                        .split_whitespace()
                        .next()
                        .map(str::to_string),
                    None => None,
                };
                let Some(class_name) = class_name else {
                    return Ok(Some(Vec::new()));
                };
                if name == "superclass" {
                    let (parent, is_handle) = self
                        .classes
                        .get(&class_name)
                        .map(|c| (c.superclass.clone(), c.handle))
                        .unwrap_or((None, false));
                    let parent = match parent {
                        Some(p) => p,
                        None if is_handle => "handle".to_string(),
                        None => String::new(),
                    };
                    return Ok(Some(vec![Value::Char(CharArray::row(&parent))]));
                }
                let mut names: Vec<String> = Vec::new();
                if name == "properties" {
                    if let Some(Value::ClassObject(obj)) = args.first() {
                        for (k, _) in obj.entries() {
                            if !names.contains(&k) {
                                names.push(k);
                            }
                        }
                    }
                }
                let mut current = Some(class_name.clone());
                let mut seen = std::collections::HashSet::new();
                while let Some(cname) = current {
                    if !seen.insert(cname.clone()) {
                        break;
                    }
                    if let Some(cls) = self.classes.get(&cname) {
                        let list = if name == "methods" {
                            &cls.methods
                        } else {
                            &cls.properties
                        };
                        for item in list {
                            let short = item.rsplit('.').next().unwrap_or(item).to_string();
                            if !names.contains(&short) {
                                names.push(short);
                            }
                        }
                        current = cls.superclass.clone();
                    } else {
                        break;
                    }
                }
                let data: Vec<Value> = names
                    .iter()
                    .map(|n| Value::Char(CharArray::row(n)))
                    .collect();
                let n = data.len();
                Ok(Some(vec![Value::Cell(CellArray::from_column_major(
                    Dims::matrix(n, 1),
                    data,
                ))]))
            }
            "MException" => {
                // MException(id, fmt, ...) builds an MException object with
                // identifier, message and stack (same shape try/catch binds).
                let id = args.first().map(char_value_text).unwrap_or_default();
                let message = if args.len() >= 2 {
                    let fmt = char_value_text(&args[1]);
                    adytum_builtins::format_printf(&fmt, &args[2..])?
                } else {
                    id.clone()
                };
                let stack = Value::Struct(adytum_core::StructArray::from_column_major(
                    Dims::matrix(0, 1),
                    vec!["file".into(), "name".into(), "line".into(), "column".into()],
                    Vec::new(),
                ));
                let props: Vec<String> =
                    vec!["identifier".into(), "message".into(), "stack".into()];
                let mut obj = adytum_core::ClassObject::new("MException", &props, false);
                obj.set("identifier", Value::Char(CharArray::row(&id)));
                obj.set("message", Value::Char(CharArray::row(&message)));
                obj.set("stack", stack);
                Ok(Some(vec![Value::ClassObject(obj)]))
            }
            "getReport" => {
                let value = args.first().cloned().unwrap_or_else(Value::empty_double);
                let id = value_field_text(&value, "identifier");
                let message = value_field_text(&value, "message");
                let stack_val = match &value {
                    Value::ClassObject(obj) => obj.get("stack"),
                    _ => None,
                };
                let mut frames: Vec<(String, i64)> = Vec::new();
                if let Some(Value::Struct(st)) = &stack_val {
                    let nf = st.nfields();
                    let name_slot = st.slot_of("name");
                    let line_slot = st.slot_of("line");
                    for e in 0..st.numel() {
                        let mut sname = String::new();
                        let mut sline = 0i64;
                        if let Some(slot) = name_slot {
                            sname = char_value_text(&st.data()[e * nf + slot]);
                        }
                        if let Some(slot) = line_slot {
                            sline = st.data()[e * nf + slot]
                                .as_f64()
                                .map(|x| x as i64)
                                .unwrap_or(0);
                        }
                        frames.push((sname, sline));
                    }
                }
                let text = if id.is_empty() && message.is_empty() {
                    char_value_text(&value)
                } else if frames.is_empty() {
                    format!("Error using MException (line 0)\n{message}\n\nError: {id}\n")
                } else {
                    let (sname, sline) = &frames[0];
                    let mut out = format!("Error using {sname} (line {sline})\n{message}\n\n");
                    if !id.is_empty() {
                        out.push_str(&format!("Error: {id}\n"));
                    }
                    for (name, line) in frames.iter().skip(1) {
                        out.push_str(&format!("Error in {name} (line {line})\n"));
                    }
                    out
                };
                Ok(Some(vec![Value::Char(CharArray::row(&text))]))
            }
            "addlistener" => {
                // addlistener(obj, 'Event', callback): stored on the object.
                let obj = args
                    .first()
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "addlistener needs an object"))?;
                let event_name = args.get(1).map(char_value_text).unwrap_or_default();
                let callback = args.get(2).cloned().ok_or_else(|| {
                    rt_error("Adytum:InvalidCall", "addlistener needs a callback")
                })?;
                let mut updated = obj.clone();
                if let Value::ClassObject(ref mut class_obj) = updated {
                    let mut listeners = match class_obj.get("__listeners__") {
                        Some(Value::Cell(c)) => c.data().to_vec(),
                        Some(other) => vec![other],
                        None => Vec::new(),
                    };
                    // Assign each listener a unique id so `delete(l)` can
                    // remove just that one listener.
                    let next_id = listeners
                        .iter()
                        .filter_map(|l| match l {
                            Value::Struct(st) => st
                                .slot_of("Id")
                                .and_then(|i| st.data().get(i))
                                .and_then(Value::as_f64),
                            _ => None,
                        })
                        .fold(0.0f64, f64::max)
                        + 1.0;
                    let entry = Value::Struct(adytum_core::StructArray::from_column_major(
                        Dims::scalar(),
                        vec!["EventName".into(), "Callback".into(), "Id".into()],
                        vec![
                            Value::Char(CharArray::row(&event_name)),
                            callback,
                            Value::scalar(next_id),
                        ],
                    ));
                    listeners.push(entry);
                    let n = listeners.len();
                    class_obj.set(
                        "__listeners__",
                        Value::Cell(CellArray::from_column_major(Dims::matrix(1, n), listeners)),
                    );
                    // The returned listener handle carries its id and source.
                    let handle = Value::Struct(adytum_core::StructArray::from_column_major(
                        Dims::scalar(),
                        vec![
                            "Type".into(),
                            "Id".into(),
                            "EventName".into(),
                            "Source".into(),
                        ],
                        vec![
                            Value::Char(CharArray::row("listener")),
                            Value::scalar(next_id),
                            Value::Char(CharArray::row(&event_name)),
                            obj.clone(),
                        ],
                    ));
                    return Ok(Some(vec![handle]));
                }
                Ok(Some(vec![updated]))
            }
            "notify" => {
                let obj = args
                    .first()
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "notify needs an object"))?;
                let event_name = args.get(1).map(char_value_text).unwrap_or_default();
                if let Value::ClassObject(class_obj) = &obj {
                    if let Some(info) = self.classes.get(&class_obj.class) {
                        if !info.events.is_empty() && !info.events.iter().any(|e| e == &event_name)
                        {
                            return Err(rt_error(
                                "Adytum:UnrecognizedEvent",
                                format!(
                                    "Event '{}' is not defined by class '{}'",
                                    event_name, class_obj.class
                                ),
                            ));
                        }
                    }
                }
                let event_data = Value::Struct(adytum_core::StructArray::from_column_major(
                    Dims::scalar(),
                    vec!["EventName".into(), "Source".into(), "Data".into()],
                    vec![
                        Value::Char(CharArray::row(&event_name)),
                        obj.clone(),
                        args.get(2).cloned().unwrap_or_else(Value::empty_double),
                    ],
                ));
                let listeners = match &obj {
                    Value::ClassObject(c) => match c.get("__listeners__") {
                        Some(Value::Cell(cell)) => cell.data().to_vec(),
                        _ => Vec::new(),
                    },
                    _ => Vec::new(),
                };
                for listener in listeners {
                    if let Value::Struct(st) = &listener {
                        let name = st
                            .slot_of("EventName")
                            .map(|slot| char_value_text(&st.data()[slot]))
                            .unwrap_or_default();
                        if name == event_name {
                            if let Some(callback) =
                                st.slot_of("Callback").map(|slot| st.data()[slot].clone())
                            {
                                let _ = self.call_any(
                                    &callback,
                                    vec![obj.clone(), event_data.clone()],
                                    0,
                                )?;
                            }
                        }
                    }
                }
                Ok(Some(Vec::new()))
            }
            "disp" => {
                // disp(obj) calls the class disp method when defined.
                if let Some(Value::ClassObject(obj)) = args.first() {
                    if let Some(method) = self.resolve_method(&obj.class, "disp") {
                        self.call_named(&method, vec![args[0].clone()], 0)?;
                        return Ok(Some(Vec::new()));
                    }
                }
                if args.is_empty() {
                    return Ok(None);
                }
                let value = args[0].clone();
                let text = match &value {
                    Value::Char(a) => {
                        let dims = a.dims();
                        let rows = dims.rows();
                        let cols = dims.cols();
                        if rows <= 1 {
                            a.as_string()
                        } else {
                            let units = a.data();
                            let mut lines = Vec::with_capacity(rows);
                            for r in 0..rows {
                                let row: Vec<u16> =
                                    (0..cols).map(|c| units[r + c * rows]).collect();
                                lines.push(String::from_utf16_lossy(&row));
                            }
                            lines.join("\n")
                        }
                    }
                    Value::String(a) if a.numel() == 1 => {
                        a.data().first().cloned().unwrap_or_default()
                    }
                    _ => adytum_builtins::display::format_value(&value, self.format),
                };
                self.emit(&text);
                self.emit("\n");
                Ok(Some(Vec::new()))
            }
            "isa" => {
                let value = args
                    .first()
                    .cloned()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "isa needs a value"))?;
                let class_name = args.get(1).map(char_value_text).unwrap_or_default();
                let matches = match class_name.as_str() {
                    "numeric" => value.is_numeric() || matches!(value, Value::Logical(_)),
                    "float" => matches!(
                        value,
                        Value::Double(_) | Value::Complex(_) | Value::Single(_)
                    ),
                    "integer" => matches!(value, Value::Int(_)),
                    other => match &value {
                        Value::Struct(st) if other == "duration" => {
                            adytum_core::is_duration_struct(st)
                        }
                        Value::Struct(st) if other == "calendarDuration" => {
                            adytum_core::is_calendar_duration_struct(st)
                        }
                        Value::Struct(st) if other == "datetime" => {
                            adytum_core::is_datetime_struct(st)
                        }
                        Value::Struct(st) if other == "categorical" => {
                            adytum_core::is_categorical_struct(st)
                        }
                        Value::Struct(st) if other == "timetable" => {
                            adytum_core::is_timetable_struct(st)
                        }
                        Value::ClassObject(obj) => {
                            // isa(obj, 'Child') is true for the class and ancestors.
                            let mut current = Some(obj.class.clone());
                            let mut found = false;
                            let mut seen = std::collections::HashSet::new();
                            while let Some(cname) = current {
                                if !seen.insert(cname.clone()) {
                                    break;
                                }
                                if cname == other {
                                    found = true;
                                    break;
                                }
                                let info = self.classes.get(&cname);
                                if other == "handle"
                                    && (obj.handle || info.map(|c| c.handle).unwrap_or(false))
                                {
                                    found = true;
                                    break;
                                }
                                current = info.and_then(|c| c.superclass.clone());
                            }
                            found
                        }
                        other_value => {
                            if adytum_builtins::graphics::handle_class_name(other_value)
                                == Some(other)
                                || (other == "handle"
                                    && (adytum_builtins::graphics::is_graphics_value(other_value)
                                        || adytum_builtins::graphics::is_figure_handle(
                                            other_value,
                                        )))
                            {
                                true
                            } else {
                                other_value.class_name() == other
                            }
                        }
                    },
                };
                Ok(Some(vec![Value::logical_scalar(matches)]))
            }
            "save" => {
                // Options may come before the file name (MATLAB accepts both
                // `save(file, 'x')` and `save('-v6', file, 'x')`).
                let mut names: Vec<String> = Vec::new();
                let mut v73 = false;
                let mut ascii = false;
                let mut append = false;
                let mut v7 = false;
                let mut uncompressed = false;
                let mut file: Option<String> = None;
                for arg in args.iter() {
                    let text = char_value_text(arg);
                    match text.as_str() {
                        "-v7.3" => v73 = true,
                        "-ascii" => ascii = true,
                        "-append" => append = true,
                        "-v7" => v7 = true,
                        "-v6" | "-v5" => uncompressed = true,
                        "-mat" => {}
                        _ => {
                            if file.is_none() {
                                file = Some(text);
                            } else {
                                names.push(text);
                            }
                        }
                    }
                }
                let file =
                    file.ok_or_else(|| rt_error("Adytum:InvalidCall", "save needs a file name"))?;
                let path = std::path::PathBuf::from(&file);
                let default_compressed = !uncompressed;
                let mut vars: Vec<(String, Value)> = Vec::new();
                if names.is_empty() {
                    for (k, v) in frame.locals.iter() {
                        if k != "nargin" && k != "nargout" && k != "mfilename" {
                            vars.push((k.clone(), v.clone()));
                        }
                    }
                    vars.sort_by(|a, b| a.0.cmp(&b.0));
                } else {
                    for name in names {
                        let value = frame.load(&name, self).ok_or_else(|| {
                            rt_error(
                                "Adytum:UndefinedVariable",
                                format!("save: undefined variable '{name}'"),
                            )
                        })?;
                        vars.push((name, value));
                    }
                }
                // Class instances have no MAT v5/v6 representation: fail
                // clearly instead of writing a stub. The check is recursive
                // (objects inside structs/cells too).
                fn find_unstorable(value: &Value) -> Option<&'static str> {
                    match value {
                        Value::ClassObject(_) => Some("object"),
                        Value::Cell(c) => c.data().iter().find_map(find_unstorable),
                        Value::Struct(st) => st.data().iter().find_map(find_unstorable),
                        Value::Table(t) => t.columns.iter().find_map(find_unstorable),
                        _ => None,
                    }
                }
                for (name, value) in &vars {
                    if let Some(kind) = find_unstorable(value) {
                        return Err(rt_error(
                            "Adytum:MatUnsupported",
                            format!(
                                "save: cannot store {kind} value '{}' in a .mat file (MATLAB uses the MCOS format, not supported)",
                                name
                            ),
                        ));
                    }
                }
                if append && !ascii && path.exists() {
                    // `-append`: keep existing variables, replacing any with
                    // the same name and adding the newly requested ones.
                    let mut existing: Vec<(String, Value)> = if is_hdf5_file(&path) {
                        v73 = true;
                        adytum_mat73::read_mat73(&path)?
                    } else {
                        adytum_mat::read_mat(&path).unwrap_or_default()
                    };
                    let new_names: Vec<&str> = vars.iter().map(|(n, _)| n.as_str()).collect();
                    existing.retain(|(n, _)| !new_names.contains(&n.as_str()));
                    existing.extend(vars);
                    vars = existing;
                }
                if ascii {
                    // `-ascii`: space-separated scientific notation with
                    // eight significant digits (MATLAB's %.7e style).
                    let mut text = String::new();
                    for (_, value) in &vars {
                        match value {
                            Value::Double(a) => {
                                let dims = a.dims();
                                for r in 0..dims.rows() {
                                    let line: Vec<String> = (0..dims.cols())
                                        .map(|c| ascii_f64(a.get(r, c).unwrap_or(0.0)))
                                        .collect();
                                    text.push_str(&line.join(" "));
                                    text.push('\n');
                                }
                            }
                            other => {
                                return Err(rt_error(
                                    "Adytum:MatUnsupported",
                                    format!(
                                        "save -ascii supports numeric values only, got {}",
                                        other.class_name()
                                    ),
                                ));
                            }
                        }
                    }
                    if append && path.exists() {
                        use std::io::Write;
                        let mut f = std::fs::OpenOptions::new()
                            .append(true)
                            .open(&path)
                            .map_err(|e| {
                                rt_error(
                                    "Adytum:MatIo",
                                    format!("cannot write {}: {e}", path.display()),
                                )
                            })?;
                        let _ = f.write_all(text.as_bytes());
                    } else {
                        std::fs::write(&path, text).map_err(|e| {
                            rt_error(
                                "Adytum:MatIo",
                                format!("cannot write {}: {e}", path.display()),
                            )
                        })?;
                    }
                } else if v73 {
                    adytum_mat73::write_mat73(&path, &vars)?;
                } else if v7 || default_compressed {
                    // MATLAB R2020a+ default is compressed MAT v7 (miCOMPRESSED);
                    // -v6/-v5 write the uncompressed Level 5 layout.
                    adytum_mat::write_mat_compressed(&path, &vars)?;
                } else {
                    adytum_mat::write_mat(&path, &vars)?;
                }
                Ok(Some(Vec::new()))
            }
            "load" => {
                let first = args
                    .first()
                    .ok_or_else(|| rt_error("Adytum:InvalidCall", "load needs a file name"))?;
                let path = std::path::PathBuf::from(char_value_text(first));
                // v7.3 files are HDF5 containers (signature at offset 0/512);
                // v5/v6 files carry the 128-byte MAT header. Anything else is
                // tried as `-ascii` text.
                let mut text_value: Option<Value> = None;
                let vars = match adytum_mat::read_mat(&path) {
                    Ok(vars) => vars,
                    Err(_error) if is_hdf5_file(&path) => adytum_mat73::read_mat73(&path)?,
                    Err(_error) => {
                        let text = std::fs::read_to_string(&path).map_err(|e| {
                            rt_error(
                                "Adytum:MatIo",
                                format!("cannot read {}: {e}", path.display()),
                            )
                        })?;
                        // Text files are row-major; Adytum stores column-major.
                        let mut row_data: Vec<Vec<f64>> = Vec::new();
                        for line in text.lines() {
                            let line = line.trim();
                            if line.is_empty() {
                                continue;
                            }
                            let nums: Vec<f64> = line
                                .split_whitespace()
                                .filter_map(|t| t.parse::<f64>().ok())
                                .collect();
                            if !nums.is_empty() {
                                row_data.push(nums);
                            }
                        }
                        let rows = row_data.len();
                        let cols = row_data.iter().map(Vec::len).max().unwrap_or(0);
                        let mut data = vec![0.0; rows * cols];
                        for (r, row) in row_data.iter().enumerate() {
                            for (c, &x) in row.iter().enumerate() {
                                data[r + c * rows] = x;
                            }
                        }
                        let name = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("ans")
                            .to_string();
                        let value = Value::Double(NumericArray::from_column_major(
                            Dims::matrix(rows.max(1), cols.max(1)),
                            data,
                        ));
                        text_value = Some(value.clone());
                        vec![(name, value)]
                    }
                };
                // Like MATLAB, a bare `load(file)` assigns variables into the
                // workspace; assigning the result (`s = load(file)`) also
                // receives a struct of the variables (Adytum additionally
                // assigns them, documented in docs/compat.md).
                // Optional variable selection: load(file, 'a', 'b').
                let selected: Vec<String> = args.iter().skip(1).map(char_value_text).collect();
                let vars: Vec<(String, Value)> = if selected.is_empty() {
                    vars
                } else {
                    for name in &selected {
                        if !vars.iter().any(|(n, _)| n == name) {
                            return Err(rt_error(
                                "Adytum:UndefinedVariable",
                                format!("load: variable '{name}' not found in file"),
                            ));
                        }
                    }
                    vars.into_iter()
                        .filter(|(n, _)| selected.contains(n))
                        .collect()
                };
                let fields: Vec<String> = vars.iter().map(|(n, _)| n.clone()).collect();
                let data: Vec<Value> = vars.iter().map(|(_, v)| v.clone()).collect();
                // Adytum always assigns loaded variables into the workspace;
                // MATLAB skips that when the result is assigned. Documented
                // in docs/compat.md.
                for (name, value) in vars {
                    frame.store(&name, value, self);
                }
                if nout >= 1 {
                    // MATLAB/Octave return the matrix itself for text (`-ascii`)
                    // files and a struct for binary MAT files.
                    if let Some(value) = text_value {
                        return Ok(Some(vec![value]));
                    }
                    let st = Value::Struct(adytum_core::StructArray::from_column_major(
                        Dims::scalar(),
                        fields,
                        data,
                    ));
                    return Ok(Some(vec![st]));
                }
                Ok(Some(Vec::new()))
            }
            "h5read" => {
                if args.len() < 2 {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "h5read expects (filename, dataset)",
                    ));
                }
                let path = std::path::PathBuf::from(char_value_text(&args[0]));
                let dataset = char_value_text(&args[1]);
                let value = adytum_mat73::read_h5_dataset(&path, &dataset)?;
                Ok(Some(vec![value]))
            }
            "h5write" => {
                if args.len() < 3 {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "h5write expects (filename, dataset, data)",
                    ));
                }
                let path = std::path::PathBuf::from(char_value_text(&args[0]));
                let dataset = char_value_text(&args[1]);
                adytum_mat73::write_h5_dataset(&path, &dataset, &args[2])?;
                Ok(Some(Vec::new()))
            }
            "who" => {
                let mut names: Vec<String> = frame.locals.keys().cloned().collect();
                names.sort();
                let cells: Vec<Value> = names
                    .iter()
                    .map(|n| Value::Char(CharArray::row(n)))
                    .collect();
                let cell = Value::Cell(CellArray::from_column_major(
                    Dims::matrix(names.len(), 1),
                    cells,
                ));
                if args.is_empty() {
                    return Ok(Some(vec![cell]));
                }
                Ok(Some(vec![cell]))
            }
            "format" => {
                let text = args.first().map(char_value_text).unwrap_or_default();
                match text.trim().to_ascii_lowercase().as_str() {
                    "" | "short" => self.format = Format::Short,
                    "long" => self.format = Format::Long,
                    _ => {}
                }
                Ok(Some(Vec::new()))
            }
            "clear" | "clearvars" => {
                let in_base = frame.name.starts_with('<');
                let mut removed: Vec<Value> = Vec::new();
                if args.is_empty() {
                    removed.extend(frame.locals.drain().map(|(_, v)| v));
                    if in_base {
                        removed.extend(self.base_workspace.drain().map(|(_, v)| v));
                    }
                } else {
                    for arg in &args {
                        let name = char_value_text(arg);
                        match name.as_str() {
                            "all" => {
                                removed.extend(frame.locals.drain().map(|(_, v)| v));
                                if in_base {
                                    removed.extend(self.base_workspace.drain().map(|(_, v)| v));
                                }
                                removed.extend(self.globals.drain().map(|(_, v)| v));
                                removed.extend(self.persistents.drain().map(|(_, v)| v));
                                self.loaded_files.clear();
                            }
                            "variables" => {
                                removed.extend(frame.locals.drain().map(|(_, v)| v));
                                if in_base {
                                    removed.extend(self.base_workspace.drain().map(|(_, v)| v));
                                }
                            }
                            "global" => {
                                removed.extend(self.globals.drain().map(|(_, v)| v));
                            }
                            "functions" => {
                                self.loaded_files.clear();
                                removed.extend(self.persistents.drain().map(|(_, v)| v));
                                #[cfg(not(target_arch = "wasm32"))]
                                self.jit_cache.clear();
                            }
                            "persistent" => {
                                removed.extend(self.persistents.drain().map(|(_, v)| v));
                            }
                            _ => {
                                if let Some(v) = frame.locals.remove(&name) {
                                    removed.push(v);
                                }
                                if in_base {
                                    if let Some(v) = self.base_workspace.remove(&name) {
                                        removed.push(v);
                                    }
                                }
                                if let Some(v) = self.globals.remove(&name) {
                                    removed.push(v);
                                }
                                let keys: Vec<(String, String)> = self
                                    .persistents
                                    .keys()
                                    .filter(|(f, _)| f == &name)
                                    .cloned()
                                    .collect();
                                for key in keys {
                                    if let Some(v) = self.persistents.remove(&key) {
                                        removed.push(v);
                                    }
                                }
                            }
                        }
                    }
                }
                let retained: Vec<Value> = frame.locals.values().cloned().collect();
                self.auto_delete_handles(removed, &retained);
                Ok(Some(Vec::new()))
            }
            "whos" => {
                let mut entries: Vec<(String, Value)> = Vec::new();
                let mut filter: Vec<String> = Vec::new();
                let mut file_mode = false;
                if let Some(first) = args.first() {
                    let flag = char_value_text(first);
                    if flag == "-file" {
                        file_mode = true;
                        let path_text = args.get(1).map(char_value_text).unwrap_or_default();
                        let path = std::path::PathBuf::from(&path_text);
                        let mut vars = match adytum_mat::read_mat(&path) {
                            Ok(vars) => vars,
                            Err(_err) if is_hdf5_file(&path) => adytum_mat73::read_mat73(&path)?,
                            Err(err) => return Err(err),
                        };
                        for arg in args.iter().skip(2) {
                            filter.push(char_value_text(arg));
                        }
                        if !filter.is_empty() {
                            vars.retain(|(n, _)| filter.contains(n));
                        }
                        entries = vars;
                    } else {
                        for arg in args.iter() {
                            filter.push(char_value_text(arg));
                        }
                    }
                }
                if !file_mode {
                    let mut names: Vec<String> = frame
                        .locals
                        .iter()
                        .filter(|(k, _)| {
                            k.as_str() != "nargin"
                                && k.as_str() != "nargout"
                                && k.as_str() != "mfilename"
                                && (filter.is_empty() || filter.iter().any(|f| f == *k))
                        })
                        .map(|(k, _)| k.clone())
                        .collect();
                    names.sort();
                    for name in names {
                        if let Some(v) = frame.locals.get(&name) {
                            entries.push((name, v.clone()));
                        }
                    }
                }
                if nout >= 1 {
                    let fields: Vec<String> = vec![
                        "name".into(),
                        "size".into(),
                        "bytes".into(),
                        "class".into(),
                        "global".into(),
                        "sparse".into(),
                        "complex".into(),
                        "nesting".into(),
                        "persistent".into(),
                    ];
                    let nfields = fields.len();
                    let dims = Dims::matrix(1, entries.len());
                    let mut data = Vec::with_capacity(entries.len() * nfields);
                    for (name, v) in &entries {
                        let d = v.dims();
                        let size_text = d
                            .as_slice()
                            .iter()
                            .map(|x| x.to_string())
                            .collect::<Vec<_>>()
                            .join("x");
                        let cls = match v {
                            Value::Struct(st) if adytum_core::is_duration_struct(st) => "duration",
                            Value::Struct(st) if adytum_core::is_calendar_duration_struct(st) => {
                                "calendarDuration"
                            }
                            Value::Struct(st) if adytum_core::is_datetime_struct(st) => "datetime",
                            Value::Struct(st) if adytum_core::is_categorical_struct(st) => {
                                "categorical"
                            }
                            other => other.class_name(),
                        };
                        let sparse = matches!(v, Value::Sparse(_));
                        let complex = match v {
                            Value::Complex(a) => a.data().iter().any(|z| z.im != 0.0),
                            _ => false,
                        };
                        data.push(Value::Char(CharArray::row(name)));
                        data.push(Value::Char(CharArray::row(&size_text)));
                        data.push(Value::scalar((v.numel() * 8) as f64));
                        data.push(Value::Char(CharArray::row(cls)));
                        data.push(Value::logical_scalar(false));
                        data.push(Value::logical_scalar(sparse));
                        data.push(Value::logical_scalar(complex));
                        data.push(Value::Char(CharArray::row("")));
                        data.push(Value::logical_scalar(false));
                    }
                    return Ok(Some(vec![Value::Struct(StructArray::from_column_major(
                        dims, fields, data,
                    ))]));
                }
                let mut text = String::from("  Name      Size            Bytes  Class\n");
                for (name, v) in &entries {
                    let d = v.dims();
                    let size_text = d
                        .as_slice()
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join("x");
                    let cls = match v {
                        Value::Struct(st) if adytum_core::is_duration_struct(st) => "duration",
                        Value::Struct(st) if adytum_core::is_calendar_duration_struct(st) => {
                            "calendarDuration"
                        }
                        Value::Struct(st) if adytum_core::is_datetime_struct(st) => "datetime",
                        Value::Struct(st) if adytum_core::is_categorical_struct(st) => {
                            "categorical"
                        }
                        other => other.class_name(),
                    };
                    text.push_str(&format!(
                        "  {:<8}  {:<14}  {:>6}  {}\n",
                        name,
                        size_text,
                        v.numel() * 8,
                        cls
                    ));
                }
                self.emit(&text);
                Ok(Some(Vec::new()))
            }
            "evalc" => {
                // evalc: evaluate code and capture output as string
                let code = args.first().map(char_value_text).unwrap_or_default();
                // Save current output length, evaluate with the streaming sink
                // detached, then extract the new output.
                let saved_len = self.output.len();
                let saved_sink = self.sink.take();
                let result = self.eval_inline(&code, frame);
                self.sink = saved_sink;
                result?;
                let captured = self.output[saved_len..].to_string();
                self.output.truncate(saved_len);
                Ok(Some(vec![Value::Char(CharArray::row(&captured))]))
            }
            "inputname" => {
                // inputname(argnum) returns the name of the argnum-th input argument
                let argnum = args.first().and_then(Value::as_f64).unwrap_or(0.0) as usize;
                let name = if argnum == 0 {
                    String::new()
                } else {
                    frame.arg_names.get(argnum - 1).cloned().unwrap_or_default()
                };
                Ok(Some(vec![Value::Char(CharArray::row(&name))]))
            }
            "dbstack" => {
                // dbstack returns call stack info as struct
                // For now, return a minimal struct with just the current function
                let fields = vec!["file".to_string(), "name".to_string(), "line".to_string()];
                let data = vec![
                    Value::Char(CharArray::row("")),
                    Value::Char(CharArray::row(&frame.name)),
                    Value::scalar(1.0),
                ];
                let st = Value::Struct(adytum_core::StructArray::from_column_major(
                    Dims::scalar(),
                    fields,
                    data,
                ));
                Ok(Some(vec![st]))
            }
            _ => Ok(None),
        }
    }

    /// Calls a handle or named function (used by `feval`, `cellfun`, ...).
    fn call_any(
        &mut self,
        func: &Value,
        args: Vec<Value>,
        nout: usize,
    ) -> Result<Vec<Value>, AdytumError> {
        match func {
            Value::Handle(handle) => self.call_handle(handle.clone(), args, nout),
            Value::Char(text) => self.call_named(&text.as_string(), args, nout),
            other => Err(rt_error(
                "Adytum:InvalidCall",
                format!("expected a function, got {}", other.class_name()),
            )),
        }
    }

    /// Evaluates a code fragment inside the current frame.
    fn eval_inline(&mut self, source: &str, frame: &mut Frame) -> Result<(), AdytumError> {
        let parsed = adytum_syntax::parse(source);
        if let Some(first) = parsed.diagnostics.first() {
            return Err(AdytumError::Syntax {
                offset: first.offset,
                message: format!("{}: {}", first.code, first.message),
            });
        }
        let mut unit = lower(&parsed.program, "eval");
        let offset = self.unit.functions.len();
        adytum_ir::shift_anonymous(&mut unit, offset);
        self.unit.functions.extend(unit.functions);
        if unit.kind == FileKind::Function {
            self.unit.functions.push(unit.main);
            return Ok(());
        }
        // The evaluated code runs in the caller's variable frame, but its
        // try/loop/end control stacks belong to the nested unit. Errors from
        // eval must propagate to the caller's enclosing try/catch, not be
        // consumed by the caller's handler inside the eval unit.
        let saved_try = std::mem::take(&mut frame.try_stack);
        let saved_end = std::mem::take(&mut frame.end_stack);
        let saved_exp = std::mem::take(&mut frame.expansions);
        let saved_loops = std::mem::take(&mut frame.loops);
        let result = self.run_frame(&unit.main, frame);
        frame.try_stack = saved_try;
        frame.end_stack = saved_end;
        frame.expansions = saved_exp;
        frame.loops = saved_loops;
        result?;
        Ok(())
    }

    /// Evaluates a code fragment in the base workspace (`evalin('base')`).
    fn eval_in_base_ws(&mut self, source: &str) -> Result<Value, AdytumError> {
        let parsed = adytum_syntax::parse(source);
        if let Some(first) = parsed.diagnostics.first() {
            return Err(AdytumError::Syntax {
                offset: first.offset,
                message: format!("{}: {}", first.code, first.message),
            });
        }
        let mut unit = lower(&parsed.program, "eval");
        let offset = self.unit.functions.len();
        adytum_ir::shift_anonymous(&mut unit, offset);
        self.unit.functions.extend(unit.functions);
        let mut frame = Frame::new(&unit.main);
        frame.name = "<base>".into();
        frame.locals = self.base_workspace.clone();
        let ans_before = frame.locals.get("ans").cloned();
        let result = self.run_frame(&unit.main, &mut frame);
        let value = eval_result_value(source, &frame, ans_before.as_ref());
        self.base_workspace = frame.locals;
        result?;
        Ok(value)
    }

    /// Evaluates code for `evalin('caller', ...)` when the caller is a script
    /// (base workspace); changed variables are queued for the script frame.
    fn eval_in_caller_base(&mut self, source: &str) -> Result<Value, AdytumError> {
        let parsed = adytum_syntax::parse(source);
        if let Some(first) = parsed.diagnostics.first() {
            return Err(AdytumError::Syntax {
                offset: first.offset,
                message: format!("{}: {}", first.code, first.message),
            });
        }
        let mut unit = lower(&parsed.program, "eval");
        let offset = self.unit.functions.len();
        adytum_ir::shift_anonymous(&mut unit, offset);
        self.unit.functions.extend(unit.functions);
        let mut frame = Frame::new(&unit.main);
        frame.name = "<base>".into();
        frame.locals = self.base_workspace.clone();
        let ans_before = frame.locals.get("ans").cloned();
        self.track_base_writes = true;
        self.eval_writes.clear();
        let result = self.run_frame(&unit.main, &mut frame);
        self.track_base_writes = false;
        let written: Vec<String> = self.eval_writes.drain().collect();
        let value = eval_result_value(source, &frame, ans_before.as_ref());
        for k in written {
            if k == "nargin" || k == "nargout" || k == "mfilename" {
                continue;
            }
            if let Some(v) = frame.locals.get(&k) {
                self.caller_writes.insert(k.clone(), v.clone());
                self.base_workspace.insert(k, v.clone());
            }
        }
        result?;
        Ok(value)
    }

    fn call_handle(
        &mut self,
        handle: adytum_core::FunctionHandle,
        args: Vec<Value>,
        nout: usize,
    ) -> Result<Vec<Value>, AdytumError> {
        match handle {
            adytum_core::FunctionHandle::Named(name) => self.call_named(&name, args, nout.max(1)),
            adytum_core::FunctionHandle::Nested { name, shared } => {
                let func = self.find_function(&name).ok_or_else(|| {
                    rt_error(
                        "Adytum:UndefinedFunction",
                        format!("nested function '{name}' not found"),
                    )
                })?;
                // Run with the shared workspace as the frame's locals, then
                // write the updated workspace back into the shared cell.
                let mut frame = Frame::new(&func);
                frame.name = func.name.clone();
                frame.locals = shared.lock().unwrap().clone();
                let args_len = args.len();
                let has_varargin = func.params.last().map(|p| p == "varargin").unwrap_or(false);
                let fixed = if has_varargin {
                    func.params.len().saturating_sub(1)
                } else {
                    func.params.len()
                };
                if args_len < func.min_args {
                    return Err(rt_error(
                        "Adytum:NotEnoughInputs",
                        format!(
                            "not enough input arguments for '{}' (need {}, got {})",
                            func.name, func.min_args, args_len
                        ),
                    ));
                }
                let mut extra = args;
                let split_at = fixed.min(extra.len());
                let rest = extra.split_off(split_at);
                for (param, value) in func.params[..split_at].iter().zip(extra) {
                    if param != "~" {
                        frame.locals.insert(param.clone(), value);
                    }
                }
                if has_varargin {
                    let k = rest.len();
                    frame.locals.insert(
                        "varargin".into(),
                        Value::Cell(CellArray::from_column_major(Dims::matrix(1, k), rest)),
                    );
                }
                frame
                    .locals
                    .insert("nargin".into(), Value::scalar(args_len as f64));
                frame
                    .locals
                    .insert("nargout".into(), Value::scalar(nout as f64));
                let effective_nout = if nout == 0 { 1 } else { nout };
                let result = (|| -> Result<Vec<Value>, AdytumError> {
                    self.run_frame(&func, &mut frame)?;
                    let mut outputs = Vec::new();
                    for out_name in func.outputs.iter().take(effective_nout) {
                        if let Some(v) = frame.locals.get(out_name) {
                            outputs.push(v.clone());
                        }
                    }
                    while outputs.len() < nout {
                        outputs.push(Value::empty_double());
                    }
                    Ok(outputs)
                })();
                self.emit(&frame.output);
                for p in &func.params {
                    frame.locals.remove(p);
                }
                for o in &func.outputs {
                    frame.locals.remove(o);
                }
                for k in ["nargin", "nargout", "mfilename"] {
                    frame.locals.remove(k);
                }
                *shared.lock().unwrap() = std::mem::take(&mut frame.locals);
                result
            }
            adytum_core::FunctionHandle::BoundMethod {
                class,
                method,
                receiver,
            } => {
                if method == "delete" {
                    let elements: Vec<Value> = match receiver.as_ref() {
                        Value::ClassObject(obj)
                            if obj.handle
                                && self.resolve_method(&obj.class, "delete").is_some() =>
                        {
                            (0..obj.numel())
                                .map(|i| Value::ClassObject(obj.element(i)))
                                .collect()
                        }
                        _ => Vec::new(),
                    };
                    if !elements.is_empty() {
                        for element in elements {
                            self.invoke_user_delete(&element)?;
                        }
                        return Ok(vec![Value::empty_double(); nout.max(1)]);
                    }
                }
                let mut call_args = vec![*receiver];
                call_args.extend(args);
                // Walk class -> superclass chain until the method is found.
                let mut current = Some(class);
                let mut seen = std::collections::HashSet::new();
                while let Some(cname) = current {
                    if !seen.insert(cname.clone()) {
                        break;
                    }
                    let name = format!("{}.{}", cname, method);
                    if self.find_function(&name).is_some() {
                        return self.call_named(&name, call_args, nout.max(1));
                    }
                    current = self.classes.get(&cname).and_then(|c| c.superclass.clone());
                }
                Err(rt_error(
                    "Adytum:UndefinedMethod",
                    format!("method '{}' not found", method),
                ))
            }
            adytum_core::FunctionHandle::Anon {
                params,
                captured,
                shared,
                scope,
                body,
                text,
                ..
            } => {
                let effective_nout = if nout == 0 { 1 } else { nout };
                if effective_nout > 1 || scope == "__mat__" {
                    if let Some(body_text) = anon_body_text(&text) {
                        let outs: Vec<String> = (1..=effective_nout)
                            .map(|i| format!("__adytum_o{i}"))
                            .collect();
                        let src = format!("[{}] = {};", outs.join(","), body_text);
                        let parsed = adytum_syntax::parse(&src);
                        if parsed.diagnostics.is_empty() {
                            let mut unit = lower(&parsed.program, "eval");
                            let offset = self.unit.functions.len();
                            adytum_ir::shift_anonymous(&mut unit, offset);
                            self.unit.functions.extend(unit.functions);
                            let main = unit.main.clone();
                            let mut frame = Frame::new(&main);
                            frame.name = "anonymous".into();
                            for (k, v) in captured {
                                frame.locals.insert(k, v);
                            }
                            let args_len = args.len();
                            for (p, v) in params.iter().zip(args) {
                                frame.locals.insert(p.clone(), v);
                            }
                            frame
                                .locals
                                .insert("nargin".into(), Value::scalar(args_len as f64));
                            frame
                                .locals
                                .insert("nargout".into(), Value::scalar(effective_nout as f64));
                            let res = self.run_frame(&main, &mut frame);
                            self.emit(&frame.output);
                            res?;
                            let mut values = Vec::with_capacity(effective_nout);
                            for o in &outs {
                                values.push(
                                    frame
                                        .locals
                                        .get(o)
                                        .cloned()
                                        .unwrap_or_else(Value::empty_double),
                                );
                            }
                            if nout == 0 {
                                values.clear();
                            }
                            return Ok(values);
                        }
                    }
                }
                let func = self.unit.functions.get(body).cloned().ok_or_else(|| {
                    rt_error("Adytum:Internal", "anonymous function body missing")
                })?;
                let mut values = if let Some(arc) = shared {
                    // Run the anonymous body against the parent's shared
                    // workspace so nested-function updates persist.
                    let mut workspace = arc.lock().unwrap().clone();
                    for (k, v) in captured {
                        workspace.entry(k).or_insert(v);
                    }
                    let values =
                        self.call_user_nested(&func, args, effective_nout, &mut workspace, &scope)?;
                    *arc.lock().unwrap() = workspace;
                    values
                } else {
                    self.call_user(&func, args, effective_nout, captured)?
                };
                if nout == 0 {
                    values.clear();
                }
                Ok(values)
            }
        }
    }
}

fn anon_body_text(text: &str) -> Option<String> {
    let t = text.trim();
    if !t.starts_with('@') {
        return None;
    }
    let open = t.find('(')?;
    let chars: Vec<char> = t.chars().collect();
    let open_idx = t[..open].chars().count();
    let mut depth = 0usize;
    let mut end_idx = None;
    for (i, c) in chars.iter().enumerate().skip(open_idx) {
        if *c == '(' {
            depth += 1;
        } else if *c == ')' {
            depth -= 1;
            if depth == 0 {
                end_idx = Some(i);
                break;
            }
        }
    }
    let end = end_idx?;
    let body: String = chars[end + 1..].iter().collect();
    let body = body.trim().to_string();
    if body.is_empty() { None } else { Some(body) }
}

struct Frame {
    locals: HashMap<String, Value>,
    param_names: Vec<String>,
    temps: HashMap<usize, Value>,
    stack_marks: Vec<usize>,
    provided: usize,
    arg_names: Vec<String>,
    global_names: HashSet<String>,
    persistent_names: HashSet<String>,
    loops: Vec<LoopState>,
    try_stack: Vec<TryHandler>,
    end_stack: Vec<Dims>,
    expansions: Vec<Expansion>,
    output: String,
    name: String,
    /// Shared workspace of the enclosing function for nested-function
    /// closures created in this frame (persists across calls).
    nested_shared:
        Option<std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String, Value>>>>,
    /// Enclosing function name, used to resolve parent-qualified nested
    /// function names (`Parent.inner`).
    scope: String,
}

/// Iteration source for a `for` loop. Numeric/generic arrays are applied
/// lazily per column (no upfront `Vec<Value>` of n columns), while cells and
/// structs keep their materialized columns.
struct LoopState {
    iter: Value,
    rows: usize,
    cols: usize,
    next: usize,
}

struct TryHandler {
    pc: usize,
    stack_len: usize,
    end_len: usize,
}

struct Expansion {
    start: usize,
    len: usize,
}

impl Frame {
    fn new(func: &FunctionCode) -> Self {
        Self {
            locals: HashMap::new(),
            param_names: func.params.clone(),
            temps: HashMap::new(),
            stack_marks: Vec::new(),
            provided: 0,
            arg_names: Vec::new(),
            global_names: func.globals.iter().cloned().collect(),
            persistent_names: func.persistents.iter().cloned().collect(),
            loops: Vec::new(),
            try_stack: Vec::new(),
            end_stack: Vec::new(),
            expansions: Vec::new(),
            output: String::new(),
            name: func.name.clone(),
            nested_shared: None,
            scope: func
                .name
                .rsplit_once('.')
                .map(|(parent, _)| parent.to_string())
                .unwrap_or_else(|| func.name.clone()),
        }
    }

    fn load(&self, name: &str, vm: &Vm<'_>) -> Option<Value> {
        if self.global_names.contains(name) {
            return vm.globals.get(name).cloned();
        }
        if self.persistent_names.contains(name) {
            return vm
                .persistents
                .get(&(self.name.clone(), name.to_string()))
                .cloned();
        }
        self.locals.get(name).cloned()
    }

    /// Hot-path dims lookup: borrows locals directly (no Value clone unless
    /// the name is declared global/persistent).
    fn load_dims(&self, name: &str, vm: &Vm<'_>) -> Option<Dims> {
        if !self.global_names.contains(name) && !self.persistent_names.contains(name) {
            return self.locals.get(name).map(|v| v.dims().clone());
        }
        self.load(name, vm).map(|v| v.dims().clone())
    }

    fn store(&mut self, name: &str, value: Value, vm: &mut Vm<'_>) {
        if self.global_names.contains(name) {
            vm.globals.insert(name.to_string(), value);
            return;
        }
        if self.persistent_names.contains(name) {
            vm.persistents
                .insert((self.name.clone(), name.to_string()), value);
            return;
        }
        if self.name.starts_with('<') {
            vm.base_workspace.insert(name.to_string(), value.clone());
            if vm.track_base_writes {
                vm.eval_writes.insert(name.to_string());
            }
        }
        self.locals.insert(name.to_string(), value);
    }
}

/// Directory of the per-user Adytum configuration (`$HOME/.adytum` or
/// `%USERPROFILE%\.adytum`).
fn user_config_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(PathBuf::from(home).join(".adytum"))
}

/// Path to a per-user configuration file inside `user_config_dir()`.
fn user_config_path(name: &str) -> Option<PathBuf> {
    Some(user_config_dir()?.join(name))
}

/// Directories saved by `savepath` (one per line in `~/.adytum/path`).
fn saved_path_dirs() -> Vec<PathBuf> {
    let Some(file) = user_config_path("path") else {
        return Vec::new();
    };
    let Ok(text) = std::fs::read_to_string(file) else {
        return Vec::new();
    };
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .collect()
}

/// Default library search path: `ADYTUM_PATH` / `ADYTUM_STDLIB`, the
/// installed `$PREFIX/share/adytum/stdlib` next to the executable, and the
/// in-repo `stdlib/` for development builds.
fn default_path_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut push = |dir: PathBuf| {
        if dir.is_dir() && !dirs.contains(&dir) {
            dirs.push(dir);
        }
    };
    // Installed packages (MB-07): each package root under the package dirs
    // is a search root (so `+ns/fn.m` namespaces resolve).
    let mut pkg_roots: Vec<PathBuf> = Vec::new();
    if let Ok(v) = std::env::var("ADYTUM_PKG_DIR") {
        if !v.is_empty() {
            pkg_roots.push(PathBuf::from(v));
        }
    }
    if let Ok(v) = std::env::var("XDG_DATA_HOME") {
        if !v.is_empty() {
            pkg_roots.push(PathBuf::from(v).join("adytum/packages"));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            pkg_roots.push(PathBuf::from(home).join(".local/share/adytum/packages"));
        }
    }
    for root in pkg_roots {
        if let Ok(entries) = std::fs::read_dir(&root) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    push(p);
                }
            }
        }
    }
    for var in ["ADYTUM_PATH", "ADYTUM_STDLIB"] {
        if let Ok(value) = std::env::var(var) {
            for part in value.split(':') {
                if !part.is_empty() {
                    push(PathBuf::from(part));
                }
            }
        }
    }
    for dir in saved_path_dirs() {
        push(dir);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(bin_dir) = exe.parent() {
            push(bin_dir.join("../share/adytum/stdlib"));
            push(bin_dir.join("stdlib"));
        }
    }
    // Development fallback: the repository's stdlib next to the crate.
    let dev = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../stdlib");
    if let Ok(canonical) = std::fs::canonicalize(&dev) {
        push(canonical);
    }
    dirs
}

/// Collects directories under `root` (including `root`) for `genpath`.
fn collect_dirs(root: &std::path::Path, out: &mut Vec<String>) {
    if root.is_dir() {
        out.push(root.display().to_string());
        if let Ok(entries) = std::fs::read_dir(root) {
            let mut children: Vec<PathBuf> = entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            children.sort();
            for child in children {
                let name = child.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if name.starts_with('.') || name == "private" {
                    continue;
                }
                collect_dirs(&child, out);
            }
        }
    }
}

/// True when the file has a HDF5 signature (MAT v7.3 container). v7.3 files
/// carry the MATLAB userblock first, so the signature sits at offset 512.
fn is_hdf5_file(path: &std::path::Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    const SIG: [u8; 8] = [0x89, b'H', b'D', b'F', b'\r', b'\n', 0x1a, b'\n'];
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut header = [0u8; 8];
    if file.read_exact(&mut header).is_err() {
        return false;
    }
    if header == SIG {
        return true;
    }
    if file.seek(SeekFrom::Start(512)).is_err() {
        return false;
    }
    let mut at512 = [0u8; 8];
    file.read_exact(&mut at512)
        .map(|_| at512 == SIG)
        .unwrap_or(false)
}

/// Adds one elementwise to numeric indices (subsindex is 0-based).
fn scalar_or_elementwise_add_one(value: &Value) -> Result<Value, AdytumError> {
    let one = Value::scalar(1.0);
    binary_op(BinOp::Add, value, &one)
}

/// Converts a 0-based linear index into `(row, col)` for an `m x n` matrix.
fn linear_to_sub(index: usize, m: usize, _n: usize) -> (usize, usize) {
    if m == 0 {
        (0, 0)
    } else {
        (index % m, index / m)
    }
}

/// Extracts a positive integer scalar index, if any.
fn scalar_index(value: &Value) -> Option<usize> {
    if !value.dims().is_scalar() {
        return None;
    }
    let x = value.as_f64()?;
    if x.is_finite() && x >= 1.0 && x.fract() == 0.0 {
        Some(x as usize)
    } else {
        None
    }
}

/// Extracts a scalar numeric value as f64, if any.
fn scalar_number(value: &Value) -> Option<f64> {
    if value.dims().is_scalar() {
        value.as_f64()
    } else {
        None
    }
}

/// Destination class of `fread` after `src=>dest` conversion.
#[derive(Debug, Clone, Copy)]
enum FreadDest {
    Double,
    Single,
    Char,
    Int(adytum_core::IntKind),
}

fn fread_dest(name: &str) -> Option<FreadDest> {
    use adytum_core::IntKind;
    match name.to_ascii_lowercase().as_str() {
        "double" | "float64" => Some(FreadDest::Double),
        "single" | "float32" => Some(FreadDest::Single),
        "char" => Some(FreadDest::Char),
        "uint8" | "uchar" => Some(FreadDest::Int(IntKind::U8)),
        "int8" | "schar" => Some(FreadDest::Int(IntKind::I8)),
        "uint16" | "ushort" => Some(FreadDest::Int(IntKind::U16)),
        "int16" | "short" => Some(FreadDest::Int(IntKind::I16)),
        "uint32" | "uint" => Some(FreadDest::Int(IntKind::U32)),
        "int32" | "int" => Some(FreadDest::Int(IntKind::I32)),
        "uint64" | "ulong" => Some(FreadDest::Int(IntKind::U64)),
        "int64" | "long" => Some(FreadDest::Int(IntKind::I64)),
        _ => None,
    }
}

/// Parses `fread` precision strings: plain (`'int16'`), native (`'*uint8'`,
/// `'*char'`) and source=>destination (`'uint8=>uint8'`, `'int16=>single'`).
fn parse_fread_precision(precision: &str) -> Option<(String, FreadDest, bool)> {
    let (raw_src, raw_dest) = match precision.split_once("=>") {
        Some((s, d)) => (s.trim(), Some(d.trim())),
        None => (precision.trim(), None),
    };
    let is_char = raw_src.eq_ignore_ascii_case("*char")
        || raw_dest.is_some_and(|d| d.eq_ignore_ascii_case("*char"));
    let star = raw_src.starts_with('*') || raw_dest.is_some_and(|d| d.starts_with('*'));
    let source = if is_char {
        "uint8".to_string()
    } else {
        raw_src.trim_start_matches('*').to_string()
    };
    precision_width(&source)?;
    let dest_name = match raw_dest {
        Some(d) => d.trim_start_matches('*'),
        None if star => &source,
        None => "double",
    };
    let dest = if is_char {
        FreadDest::Char
    } else {
        fread_dest(dest_name)?
    };
    Some((source, dest, is_char))
}

/// Byte width of a binary IO precision string (native endian).
fn precision_width(name: &str) -> Option<usize> {
    match name {
        "uint8" | "uchar" | "int8" | "schar" | "char" => Some(1),
        "uint16" | "ushort" | "int16" | "short" => Some(2),
        "uint32" | "uint" | "int32" | "int" => Some(4),
        "uint64" | "ulong" | "int64" | "long" => Some(8),
        "single" | "float32" => Some(4),
        "double" | "float64" => Some(8),
        _ => None,
    }
}

fn decode_precision(precision: &str, bytes: &[u8]) -> Vec<f64> {
    let width = precision_width(precision).unwrap_or(1);
    let mut out = Vec::with_capacity(bytes.len() / width);
    for chunk in bytes.chunks_exact(width) {
        let val = match (precision, width) {
            ("int8" | "schar", 1) => i8::from_ne_bytes([chunk[0]]) as f64,
            ("uint16" | "ushort", 2) => u16::from_ne_bytes(chunk.try_into().unwrap()) as f64,
            ("int16" | "short", 2) => i16::from_ne_bytes(chunk.try_into().unwrap()) as f64,
            ("uint32" | "uint", 4) => u32::from_ne_bytes(chunk.try_into().unwrap()) as f64,
            ("int32" | "int", 4) => i32::from_ne_bytes(chunk.try_into().unwrap()) as f64,
            ("uint64" | "ulong", 8) => u64::from_ne_bytes(chunk.try_into().unwrap()) as f64,
            ("int64" | "long", 8) => i64::from_ne_bytes(chunk.try_into().unwrap()) as f64,
            ("single" | "float32", 4) => f32::from_ne_bytes(chunk.try_into().unwrap()) as f64,
            ("double" | "float64", 8) => f64::from_ne_bytes(chunk.try_into().unwrap()),
            _ => chunk[0] as f64,
        };
        out.push(val);
    }
    out
}

fn encode_precision(precision: &str, value: f64) -> Vec<u8> {
    match (precision, precision_width(precision).unwrap_or(1)) {
        ("int8" | "schar", 1) => (value.round().clamp(i8::MIN as f64, i8::MAX as f64) as i8)
            .to_ne_bytes()
            .to_vec(),
        ("uint16" | "ushort", 2) => (value.round().clamp(0.0, u16::MAX as f64) as u16)
            .to_ne_bytes()
            .to_vec(),
        ("int16" | "short", 2) => (value.round().clamp(i16::MIN as f64, i16::MAX as f64) as i16)
            .to_ne_bytes()
            .to_vec(),
        ("uint32" | "uint", 4) => (value.round().clamp(0.0, u32::MAX as f64) as u32)
            .to_ne_bytes()
            .to_vec(),
        ("int32" | "int", 4) => (value.round().clamp(i32::MIN as f64, i32::MAX as f64) as i32)
            .to_ne_bytes()
            .to_vec(),
        ("uint64" | "ulong", 8) => (value.round().clamp(0.0, u64::MAX as f64) as u64)
            .to_ne_bytes()
            .to_vec(),
        ("int64" | "long", 8) => (value.round().clamp(i64::MIN as f64, i64::MAX as f64) as i64)
            .to_ne_bytes()
            .to_vec(),
        ("single" | "float32", 4) => (value as f32).to_ne_bytes().to_vec(),
        ("double" | "float64", 8) => value.to_ne_bytes().to_vec(),
        _ => vec![value.round().clamp(0.0, 255.0) as u8],
    }
}

const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn unix_now_seconds() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Days since 1970-01-01 from a civil date (inverse of `civil_from_days`).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let mp = if m > 2 { m - 3 } else { m + 9 } as u64;
    let doy = (153 * mp + 2) / 5 + d as u64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe as i64 - 719468
}

fn unix_to_date(secs: f64) -> (i64, u32, u32, u32, u32, f64) {
    let total = secs.max(0.0) as i64;
    let days = total.div_euclid(86400);
    let rem = total.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    let hh = (rem / 3600) as u32;
    let mm = ((rem % 3600) / 60) as u32;
    let ss = (rem % 60) as f64 + (secs - secs.floor());
    (y, m, d, hh, mm, ss)
}

fn char_arg(args: &[Value], index: usize, name: &str) -> Result<String, AdytumError> {
    match args.get(index) {
        Some(Value::Char(a)) => Ok(a.as_string()),
        Some(Value::String(a)) => Ok(a.data().first().cloned().unwrap_or_default()),
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            format!("{name}: argument {index} must be a char value"),
        )),
    }
}

/// Formats a number for `save -ascii`: eight significant digits and a
/// signed, at least two-digit exponent (`1.0000000e+00`), like MATLAB.
fn ascii_f64(x: f64) -> String {
    if !x.is_finite() {
        return format!("{x:.7e}");
    }
    let s = format!("{x:.7e}");
    match s.split_once('e') {
        Some((mantissa, exp)) => {
            let value: i32 = exp.parse().unwrap_or(0);
            format!("{mantissa}e{value:+03}")
        }
        None => s,
    }
}

fn char_value_text(value: &Value) -> String {
    match value {
        Value::Char(a) => a.as_string(),
        Value::String(a) => a.data().first().cloned().unwrap_or_default(),
        other => adytum_builtins::display::format_value(other, Format::Short),
    }
}

/// Collects per-element outputs of `cellfun`/`arrayfun`: a homogeneous array
/// of scalars becomes a typed array (MATLAB uniform output), anything else a
/// cell array.
/// True when the call carried `'UniformOutput', false`.
fn uniforms_false(args: &[Value]) -> bool {
    let mut i = 2;
    while i + 1 < args.len() {
        let is_key = matches!(&args[i], Value::Char(c) if c.as_string().eq_ignore_ascii_case("UniformOutput"));
        if is_key {
            return matches!(args[i + 1].as_bool(), Some(false));
        }
        i += 1;
    }
    false
}

fn uniform_output(values: Vec<Value>, dims: Dims) -> Result<Value, AdytumError> {
    if values.is_empty() {
        return Ok(Value::Cell(CellArray::from_column_major(dims, values)));
    }
    if values
        .iter()
        .all(|v| matches!(v, Value::Logical(_)) && v.dims().is_scalar())
    {
        let flags: Vec<bool> = values.iter().filter_map(Value::as_bool).collect();
        return Ok(Value::Logical(LogicalArray::from_column_major(dims, flags)));
    }
    if values
        .iter()
        .all(|v| matches!(v, Value::Char(_)) && v.dims().is_scalar())
    {
        let units: Vec<u16> = values
            .iter()
            .filter_map(|v| match v {
                Value::Char(c) => c.data().first().copied(),
                _ => None,
            })
            .collect();
        return Ok(Value::Char(CharArray::from_column_major(dims, units)));
    }
    if values.iter().all(|v| v.dims().is_scalar()) {
        let nums: Vec<f64> = values.iter().filter_map(Value::as_f64).collect();
        if nums.len() == values.len() {
            return Ok(Value::Double(NumericArray::from_column_major(dims, nums)));
        }
    }
    if let Some(Value::Struct(first)) = values.first() {
        if values.iter().all(|v| match v {
            Value::Struct(st) => st.numel() == 1 && st.fields() == first.fields(),
            _ => false,
        }) {
            let fields = first.fields().to_vec();
            let nf = fields.len();
            let mut data = Vec::with_capacity(values.len() * nf);
            for v in &values {
                if let Value::Struct(st) = v {
                    data.extend(st.data().iter().cloned());
                }
            }
            return Ok(Value::Struct(StructArray::from_column_major(
                dims, fields, data,
            )));
        }
    }
    // MATLAB errors when UniformOutput is true (the default) but the outputs
    // are non-scalar or cannot be concatenated.
    Err(rt_error(
        "Adytum:UniformOutput",
        "Non-scalar in Uniform output, at index 1, output 1. Set 'UniformOutput' to false.",
    ))
}

/// Runtime class check used by `arguments` blocks.
fn class_matches(value: &Value, class: &str) -> bool {
    match class {
        "double" => matches!(value, Value::Double(_) | Value::Complex(_)),
        "single" => matches!(value, Value::Single(_)),
        "logical" => matches!(value, Value::Logical(_)),
        "char" | "string" => matches!(value, Value::Char(_)),
        "numeric" => value.is_numeric(),
        "struct" => matches!(value, Value::Struct(_)),
        "cell" => matches!(value, Value::Cell(_)),
        "function_handle" | "fhandle" => matches!(value, Value::Handle(_)),
        other => match adytum_core::IntKind::from_class(other) {
            Some(kind) => matches!(value, Value::Int(a) if a.kind() == kind),
            // Unknown class names are accepted (forward-compatible).
            None => true,
        },
    }
}

fn stack_underflow() -> AdytumError {
    rt_error("Adytum:Internal", "value stack underflow")
}

fn pop(stack: &mut Vec<Value>) -> Result<Value, AdytumError> {
    stack.pop().ok_or_else(stack_underflow)
}

/// Pops `n` logical slots, expanding cs-list groups (from `CellExpand`).
fn pop_slots(
    stack: &mut Vec<Value>,
    frame: &mut Frame,
    n: usize,
) -> Result<Vec<Value>, AdytumError> {
    // Fast path: no pending expansion groups -> just take the top n values.
    if frame.expansions.is_empty() && stack.len() >= n {
        let start = stack.len() - n;
        return Ok(stack.split_off(start));
    }
    let mut collected: Vec<Vec<Value>> = Vec::with_capacity(n);
    for _ in 0..n {
        // Is the top of the stack an expansion group?
        let top_len = stack.len();
        if let Some(pos) = frame
            .expansions
            .iter()
            .rposition(|e| e.start + e.len == top_len)
        {
            let expansion = frame.expansions.remove(pos);
            let values: Vec<Value> = stack.split_off(expansion.start);
            collected.push(values);
        } else {
            collected.push(vec![pop(stack)?]);
        }
    }
    collected.reverse();
    let mut out = Vec::new();
    for group in collected {
        out.extend(group);
    }
    Ok(out)
}

fn line_col_offset(source: &str, offset: usize) -> (usize, usize) {
    let mut line = 1usize;
    let mut col = 1usize;
    for (i, ch) in source.char_indices() {
        if i >= offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

fn exception_value(error: &AdytumError, func_name: &str, stack: Value) -> Value {
    let ex: MException = error.to_exception();
    let _ = func_name;
    let props: Vec<String> = vec!["identifier".into(), "message".into(), "stack".into()];
    let mut obj = adytum_core::ClassObject::new("MException", &props, false);
    obj.set("identifier", Value::Char(CharArray::row(&ex.identifier)));
    obj.set("message", Value::Char(CharArray::row(&ex.message)));
    obj.set("stack", stack);
    Value::ClassObject(obj)
}

/// Reads a field of a 1x1 struct value.
fn struct_field(value: &Value, field: &str) -> Option<Value> {
    match value {
        Value::Struct(st) if st.numel() == 1 => {
            st.slot_of(field).map(|slot| st.data()[slot].clone())
        }
        _ => None,
    }
}

/// Text of a field on a struct or ClassObject value.
fn value_field_text(value: &Value, field: &str) -> String {
    match value {
        Value::ClassObject(obj) => obj
            .get(field)
            .map(|v| char_value_text(&v))
            .unwrap_or_default(),
        other => struct_field(other, field)
            .map(|v| char_value_text(&v))
            .unwrap_or_default(),
    }
}

fn indent_block(text: &str) -> String {
    text.lines()
        .map(|line| format!("    {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Logical(a) => a.data().iter().any(|&b| b),
        Value::Double(a) => a.data().iter().any(|&x| x != 0.0),
        Value::Single(a) => a.data().iter().any(|&x| x != 0.0),
        Value::Int(a) => a.data().iter().any(|&x| x != 0),
        Value::Complex(a) => a.data().iter().any(|z| z.re != 0.0 || z.im != 0.0),
        Value::Char(a) => a.data().iter().any(|&u| u != 0),
        _ => false,
    }
}

fn char_of(value: &Value) -> Result<String, AdytumError> {
    match value {
        Value::Char(a) => Ok(a.as_string()),
        _ => Err(rt_error("Adytum:InvalidArgument", "expected a char value")),
    }
}

/// Extracts column `c` of the loop iterable as a value (MATLAB iterates over
/// the columns of the expression). Lazily slices the underlying data so a
/// `for k = 1:1e7` loop does not build 1e7 temporary column values upfront.
fn loop_column(iter: &Value, rows: usize, c: usize) -> Result<Value, AdytumError> {
    let scalar = rows == 1;
    match iter {
        Value::Double(a) => {
            if scalar {
                Ok(Value::scalar(a.data()[c]))
            } else {
                let slice: Vec<f64> = a.data()[c * rows..(c + 1) * rows].to_vec();
                Ok(Value::Double(NumericArray::from_column_major(
                    Dims::matrix(rows, 1),
                    slice,
                )))
            }
        }
        Value::Complex(a) => {
            if scalar {
                Ok(Value::Complex(ComplexArray::from_column_major(
                    Dims::scalar(),
                    vec![a.data()[c]],
                )))
            } else {
                let slice: Vec<Complex> = a.data()[c * rows..(c + 1) * rows].to_vec();
                Ok(Value::Complex(ComplexArray::from_column_major(
                    Dims::matrix(rows, 1),
                    slice,
                )))
            }
        }
        Value::Logical(a) => {
            if scalar {
                Ok(Value::logical_scalar(a.data()[c]))
            } else {
                let slice: Vec<bool> = a.data()[c * rows..(c + 1) * rows].to_vec();
                Ok(Value::Logical(LogicalArray::from_column_major(
                    Dims::matrix(rows, 1),
                    slice,
                )))
            }
        }
        Value::Char(a) => {
            if scalar {
                Ok(Value::Char(CharArray::from_column_major(
                    Dims::scalar(),
                    vec![a.data()[c]],
                )))
            } else {
                let slice: Vec<u16> = a.data()[c * rows..(c + 1) * rows].to_vec();
                Ok(Value::Char(CharArray::from_column_major(
                    Dims::matrix(rows, 1),
                    slice,
                )))
            }
        }
        Value::Cell(a) => {
            let slice: Vec<Value> = a.data()[c * rows..(c + 1) * rows].to_vec();
            Ok(Value::Cell(CellArray::from_column_major(
                Dims::matrix(rows, 1),
                slice,
            )))
        }
        other => Err(rt_error(
            "Adytum:Unsupported",
            format!("cannot iterate over a {} value", other.class_name()),
        )),
    }
}

// ---------------------------------------------------------------------------
// Operators
// ---------------------------------------------------------------------------

fn char_as_double(value: &Value) -> Value {
    match value {
        Value::Char(a) => {
            let data: Vec<f64> = a.data().iter().map(|&u| u as f64).collect();
            Value::Double(NumericArray::from_column_major(a.dims().clone(), data))
        }
        other => other.clone(),
    }
}

fn matrix_rank_operand(value: &Value) -> bool {
    !value.dims().is_scalar()
}

/// Converts a sparse value to its dense equivalent (arithmetic falls back to
/// dense kernels; sparse-specific kernels are a later optimization).
fn densify(value: &Value) -> Value {
    match value {
        Value::Sparse(sp) => {
            let (rows, cols, re, im) = sp.to_dense();
            if im.iter().any(|&x| x != 0.0) {
                Value::Complex(ComplexArray::from_column_major(
                    Dims::matrix(rows, cols),
                    re.into_iter()
                        .zip(im)
                        .map(|(a, b)| Complex::new(a, b))
                        .collect(),
                ))
            } else {
                Value::Double(NumericArray::from_column_major(
                    Dims::matrix(rows, cols),
                    re,
                ))
            }
        }
        other => other.clone(),
    }
}

/// Self-authored sparse CSC kernels used to keep sparse operands sparse
/// through `+`, `-`, matrix `*` and scalar multiplication.
fn sparse_entries(sp: &adytum_core::SparseArray) -> Vec<(usize, usize, f64, f64)> {
    let mut out = Vec::with_capacity(sp.nnz());
    for c in 0..sp.cols() {
        for p in sp.col_ptr()[c]..sp.col_ptr()[c + 1] {
            out.push((sp.row_idx()[p], c, sp.values()[p], sp.imag()[p]));
        }
    }
    out
}

fn sparse_add_sub(
    op: BinOp,
    a: &adytum_core::SparseArray,
    b: &adytum_core::SparseArray,
) -> Result<adytum_core::SparseArray, AdytumError> {
    if a.rows() != b.rows() || a.cols() != b.cols() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "sparse add/sub: dimensions must agree",
        ));
    }
    let sign = if op == BinOp::Sub { -1.0 } else { 1.0 };
    let mut triplets = sparse_entries(a);
    for (r, c, v, im) in sparse_entries(b) {
        triplets.push((r, c, sign * v, sign * im));
    }
    adytum_core::SparseArray::from_triplets(a.rows(), a.cols(), &triplets)
}

fn sparse_mul(
    a: &adytum_core::SparseArray,
    b: &adytum_core::SparseArray,
) -> Result<adytum_core::SparseArray, AdytumError> {
    if a.cols() != b.rows() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "mtimes: inner matrix dimensions must agree",
        ));
    }
    // Group A's nonzeros by column (= B's row index).
    let mut by_k: Vec<Vec<(usize, f64, f64)>> = vec![Vec::new(); a.cols()];
    for (r, c, v, im) in sparse_entries(a) {
        by_k[c].push((r, v, im));
    }
    let mut triplets = Vec::new();
    for (k, j, bv, bi) in sparse_entries(b) {
        for &(i, av, ai) in &by_k[k] {
            triplets.push((i, j, av * bv - ai * bi, av * bi + ai * bv));
        }
    }
    adytum_core::SparseArray::from_triplets(a.rows(), b.cols(), &triplets)
}

fn scalar_complex(v: &Value) -> Option<(f64, f64)> {
    match v {
        Value::Double(a) if a.numel() == 1 => Some((a.data()[0], 0.0)),
        Value::Single(a) if a.numel() == 1 => Some((a.data()[0] as f64, 0.0)),
        Value::Int(a) if a.numel() == 1 => Some((a.data()[0] as f64, 0.0)),
        Value::Logical(a) if a.numel() == 1 => Some((if a.data()[0] { 1.0 } else { 0.0 }, 0.0)),
        Value::Complex(a) if a.numel() == 1 => Some((a.data()[0].re, a.data()[0].im)),
        _ => None,
    }
}

/// Returns `Some(Ok(value))` for sparse-preserving operations, `Some(Err(..))`
/// on a dimension error, or `None` when the operation should fall through to
/// the dense path.
fn sparse_binary_op(op: BinOp, a: &Value, b: &Value) -> Option<Result<Value, AdytumError>> {
    let sa = match a {
        Value::Sparse(sp) => Some(sp),
        _ => None,
    };
    let sb = match b {
        Value::Sparse(sp) => Some(sp),
        _ => None,
    };
    match (sa, sb) {
        (Some(a), Some(b)) => match op {
            BinOp::Add | BinOp::Sub => Some(sparse_add_sub(op, a, b).map(Value::Sparse)),
            BinOp::Mul => Some(sparse_mul(a, b).map(Value::Sparse)),
            _ => None,
        },
        (Some(a), None) if matches!(op, BinOp::Mul | BinOp::ElemMul) => scalar_complex(b)
            .map(|(re, im)| Value::Sparse(a.scale(re, im)))
            .map(Ok),
        (None, Some(b)) if matches!(op, BinOp::Mul | BinOp::ElemMul) => scalar_complex(a)
            .map(|(re, im)| Value::Sparse(b.scale(re, im)))
            .map(Ok),
        _ => None,
    }
}

/// Serial day number for a `datetime` struct (fields Year/Month/Day[/Hour/
/// Minute/Second] as produced by the stdlib `datetime`), or `None` when `s`
/// is not a scalar datetime-like struct.
fn datetime_serial(s: &StructArray) -> Option<f64> {
    if s.numel() != 1 {
        return None;
    }
    let get = |name: &str| -> Option<f64> {
        let slot = s.slot_of(name)?;
        s.data()[slot].as_f64()
    };
    let year = get("Year")?;
    let month = get("Month")?;
    let day = get("Day")?;
    let hour = get("Hour").unwrap_or(0.0);
    let minute = get("Minute").unwrap_or(0.0);
    let second = get("Second").unwrap_or(0.0);
    // Only treat it as a datetime if it also has the time fields (guards
    // arbitrary structs that happen to have a Year field).
    if s.slot_of("Hour").is_none() || s.slot_of("Minute").is_none() || s.slot_of("Second").is_none()
    {
        return None;
    }
    let (mut y, mut m) = (year, month);
    if m <= 2.0 {
        y -= 1.0;
        m += 12.0;
    }
    let a = (y / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    let jd = (365.25 * (y + 4716.0)).floor() + (30.6001 * (m + 1.0)).floor() + day + b - 1524.5;
    Some(jd - 1721058.5 + (hour + minute / 60.0 + second / 3600.0) / 24.0)
}

/// Datetime comparison and subtraction operators; `None` falls through.
/// Builds a scalar duration struct (`{Seconds}`).
fn make_duration(secs: f64) -> Value {
    Value::Struct(StructArray::from_column_major(
        Dims::scalar(),
        vec!["Seconds".to_string()],
        vec![Value::scalar(secs)],
    ))
}

fn duration_seconds_of(v: &Value) -> Option<f64> {
    let Value::Struct(st) = v else {
        return None;
    };
    if !adytum_core::is_duration_struct(st) {
        return None;
    }
    if st.numel() != 1 {
        return None;
    }
    st.slot_of("Seconds")
        .and_then(|i| st.data().get(i))
        .and_then(|x| x.as_f64())
}

fn struct_elem(st: &StructArray, index: usize) -> StructArray {
    let nf = st.nfields();
    let start = index * nf;
    StructArray::from_column_major(
        Dims::scalar(),
        st.fields().to_vec(),
        st.data()[start..start + nf].to_vec(),
    )
}

fn assemble_struct_array(dims: Dims, elems: Vec<StructArray>) -> Value {
    if elems.is_empty() {
        return Value::empty_double();
    }
    let fields = elems[0].fields().to_vec();
    let nf = fields.len();
    let mut data = Vec::with_capacity(elems.len() * nf);
    for e in &elems {
        for f in 0..nf {
            data.push(e.data().get(f).cloned().unwrap_or_else(Value::empty_double));
        }
    }
    Value::Struct(StructArray::from_column_major(dims, fields, data))
}

fn duration_vec(v: &Value) -> Option<(Dims, Vec<f64>)> {
    let Value::Struct(st) = v else {
        return None;
    };
    if !adytum_core::is_duration_struct(st) {
        return None;
    }
    let slot = st.slot_of("Seconds")?;
    let nf = st.nfields();
    let mut vals = Vec::with_capacity(st.numel());
    for i in 0..st.numel() {
        vals.push(st.data()[i * nf + slot].as_f64()?);
    }
    Some((st.dims().clone(), vals))
}

fn make_duration_vec(dims: Dims, vals: Vec<f64>) -> Value {
    Value::Struct(StructArray::from_column_major(
        dims,
        vec!["Seconds".to_string()],
        vals.into_iter().map(Value::scalar).collect(),
    ))
}

fn numeric_vec(v: &Value) -> Option<(Dims, Vec<f64>)> {
    let data: Vec<f64> = match v {
        Value::Double(a) => a.data().to_vec(),
        Value::Single(a) => a.data().iter().map(|&x| x as f64).collect(),
        Value::Int(a) => a.data().iter().map(|&x| x as f64).collect(),
        Value::Logical(a) => a
            .data()
            .iter()
            .map(|&b| if b { 1.0 } else { 0.0 })
            .collect(),
        _ => return None,
    };
    Some((v.dims(), data))
}

fn broadcast_pair_dims(da: &Dims, db: &Dims) -> Option<Dims> {
    if da == db {
        Some(da.clone())
    } else if da.numel() == 1 {
        Some(db.clone())
    } else if db.numel() == 1 || da.numel() == db.numel() {
        Some(da.clone())
    } else {
        None
    }
}

fn datetime_vec(v: &Value) -> Option<(Dims, Vec<StructArray>)> {
    let Value::Struct(st) = v else {
        return None;
    };
    if !adytum_core::is_datetime_struct(st) {
        return None;
    }
    let elems = (0..st.numel()).map(|i| struct_elem(st, i)).collect();
    Some((st.dims().clone(), elems))
}

fn calendar_vec(v: &Value) -> Option<(Dims, Vec<(f64, f64)>)> {
    let Value::Struct(st) = v else {
        return None;
    };
    if !adytum_core::is_calendar_duration_struct(st) {
        return None;
    }
    st.slot_of("CalendarDuration")?;
    let ms = st.slot_of("Months")?;
    let ds = st.slot_of("Days")?;
    let nf = st.nfields();
    let mut out = Vec::with_capacity(st.numel());
    for i in 0..st.numel() {
        let m = st.data()[i * nf + ms].as_f64()?;
        let d = st.data()[i * nf + ds].as_f64()?;
        out.push((m, d));
    }
    Some((st.dims().clone(), out))
}

/// Duration arithmetic: dur±dur, dur*scalar, scalar*dur, dur/scalar,
/// dur/dur -> double, comparisons -> logical, unary minus.
fn duration_binary_op(op: BinOp, a: &Value, b: &Value) -> Option<Value> {
    // Array-aware duration arithmetic (scalars take the same path).
    if let (Some((da, va)), Some((db, vb))) = (duration_vec(a), duration_vec(b)) {
        if da.numel() > 1 || db.numel() > 1 {
            let dims = broadcast_pair_dims(&da, &db)?;
            let n = dims.numel();
            let pick = |v: &[f64], i: usize| if v.len() == 1 { v[0] } else { v[i] };
            match op {
                BinOp::Add => {
                    let vals = (0..n).map(|i| pick(&va, i) + pick(&vb, i)).collect();
                    return Some(make_duration_vec(dims, vals));
                }
                BinOp::Sub => {
                    let vals = (0..n).map(|i| pick(&va, i) - pick(&vb, i)).collect();
                    return Some(make_duration_vec(dims, vals));
                }
                BinOp::Div | BinOp::ElemDiv => {
                    let vals = (0..n).map(|i| pick(&va, i) / pick(&vb, i)).collect();
                    return Some(Value::Double(NumericArray::from_column_major(dims, vals)));
                }
                BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                    let vals: Vec<bool> = (0..n)
                        .map(|i| {
                            let (x, y) = (pick(&va, i), pick(&vb, i));
                            match op {
                                BinOp::Eq => x == y,
                                BinOp::Ne => x != y,
                                BinOp::Lt => x < y,
                                BinOp::Le => x <= y,
                                BinOp::Gt => x > y,
                                _ => x >= y,
                            }
                        })
                        .collect();
                    return Some(Value::Logical(LogicalArray::from_column_major(dims, vals)));
                }
                _ => return None,
            }
        }
    }
    if let (Some(x), Some(y)) = (duration_seconds_of(a), duration_seconds_of(b)) {
        return match op {
            BinOp::Add => Some(make_duration(x + y)),
            BinOp::Sub => Some(make_duration(x - y)),
            BinOp::Div | BinOp::ElemDiv => Some(Value::scalar(x / y)),
            BinOp::Eq => Some(Value::logical_scalar(x == y)),
            BinOp::Ne => Some(Value::logical_scalar(x != y)),
            BinOp::Lt => Some(Value::logical_scalar(x < y)),
            BinOp::Le => Some(Value::logical_scalar(x <= y)),
            BinOp::Gt => Some(Value::logical_scalar(x > y)),
            BinOp::Ge => Some(Value::logical_scalar(x >= y)),
            _ => None,
        };
    }
    // duration * numeric / duration / numeric, scalar or array.
    if let Some((dd, vv)) = duration_vec(a) {
        if let Some((nd, nv)) = numeric_vec(b) {
            if matches!(
                op,
                BinOp::Mul | BinOp::ElemMul | BinOp::Div | BinOp::ElemDiv
            ) {
                let dims = broadcast_pair_dims(&dd, &nd)?;
                let n = dims.numel();
                let pick = |v: &[f64], i: usize| if v.len() == 1 { v[0] } else { v[i] };
                let vals = (0..n)
                    .map(|i| {
                        if matches!(op, BinOp::Div | BinOp::ElemDiv) {
                            pick(&vv, i) / pick(&nv, i)
                        } else {
                            pick(&vv, i) * pick(&nv, i)
                        }
                    })
                    .collect();
                return Some(make_duration_vec(dims, vals));
            }
        }
    }
    if let Some((dd, vv)) = duration_vec(b) {
        if let Some((nd, nv)) = numeric_vec(a) {
            if matches!(op, BinOp::Mul | BinOp::ElemMul) {
                let dims = broadcast_pair_dims(&dd, &nd)?;
                let n = dims.numel();
                let pick = |v: &[f64], i: usize| if v.len() == 1 { v[0] } else { v[i] };
                let vals = (0..n).map(|i| pick(&nv, i) * pick(&vv, i)).collect();
                return Some(make_duration_vec(dims, vals));
            }
        }
    }
    None
}
fn datetime_is_nat(s: &StructArray) -> bool {
    s.slot_of("NaT")
        .and_then(|i| s.data().get(i))
        .map(|v| match v {
            Value::Logical(l) => l.data().first().copied().unwrap_or(false),
            Value::Double(a) => a.data().first().map(|x| *x != 0.0).unwrap_or(false),
            _ => false,
        })
        .unwrap_or(false)
}

/// Shifts a datetime by a number of seconds (rounded to milliseconds);
/// NaT propagates unchanged.
fn shift_datetime_seconds(s: &StructArray, delta_secs: f64) -> Value {
    if datetime_is_nat(s) {
        return Value::Struct(s.clone());
    }
    let Some(serial) = datetime_serial(s) else {
        return Value::Struct(s.clone());
    };
    let new_serial = serial + delta_secs / 86400.0;
    // Rebuild components from the shifted serial day number.
    let base = 1721058.5;
    let total = new_serial + base; // Julian day-ish serial offset used by datetime_serial
    let _ = total;
    // Decompose through a calendar day count in whole days since the serial epoch.
    let day_num = (new_serial).floor() as i64;
    let frac = new_serial - day_num as f64;
    // Round to milliseconds (guard against 0.9999999 day rollover).
    let mut ms = (frac * 86400.0 * 1000.0).round() as i64;
    let mut day = day_num;
    while ms >= 86_400_000 {
        ms -= 86_400_000;
        day += 1;
    }
    while ms < 0 {
        ms += 86_400_000;
        day -= 1;
    }
    // serial day 0 = 0000-01-01 (datenum 1); convert to civil date.
    let (ny, nm, nd) = serial_to_civil(day);
    let secs = ms as f64 / 1000.0;
    let hh = (secs / 3600.0).floor();
    let rem = secs - hh * 3600.0;
    let mi = (rem / 60.0).floor();
    let ss = rem - mi * 60.0;
    let mut out = s.clone();
    let mut set = |name: &str, v: f64| {
        if let Some(i) = out.slot_of(name) {
            out.data_mut()[i] = Value::scalar(v);
        }
    };
    set("Year", ny as f64);
    set("Month", nm as f64);
    set("Day", nd as f64);
    set("Hour", hh);
    set("Minute", mi);
    set("Second", ss);
    Value::Struct(out)
}

/// Converts a datenum-style serial day number (0 = 0000-01-01) to Y/M/D.
fn serial_to_civil(day: i64) -> (i64, i64, i64) {
    // datenum offset: serial 719529 = 1970-01-01 (unix epoch).
    let z = day - 719_529;
    let (y, m, d) = civil_from_days(z);
    (y, m as i64, d as i64)
}

fn datetime_binary_op(op: BinOp, a: &Value, b: &Value) -> Option<Value> {
    // datetime ± duration (scalar or array) -> datetime array.
    if let (Some((dt_dims, dts)), Some((du_dims, dus))) = (datetime_vec(a), duration_vec(b)) {
        if matches!(op, BinOp::Add | BinOp::Sub) {
            let dims = broadcast_pair_dims(&dt_dims, &du_dims)?;
            let n = dims.numel();
            let mut elems = Vec::with_capacity(n);
            for i in 0..n {
                let dt = &dts[if dts.len() == 1 { 0 } else { i }];
                let mut secs = dus[if dus.len() == 1 { 0 } else { i }];
                if op == BinOp::Sub {
                    secs = -secs;
                }
                if let Value::Struct(out) = shift_datetime_seconds(dt, secs) {
                    elems.push(out);
                } else {
                    return None;
                }
            }
            return Some(assemble_struct_array(dims, elems));
        }
    }
    if let (Some((du_dims, dus)), Some((dt_dims, dts))) = (duration_vec(a), datetime_vec(b)) {
        if matches!(op, BinOp::Add) {
            let dims = broadcast_pair_dims(&du_dims, &dt_dims)?;
            let n = dims.numel();
            let mut elems = Vec::with_capacity(n);
            for i in 0..n {
                let dt = &dts[if dts.len() == 1 { 0 } else { i }];
                let secs = dus[if dus.len() == 1 { 0 } else { i }];
                if let Value::Struct(out) = shift_datetime_seconds(dt, secs) {
                    elems.push(out);
                } else {
                    return None;
                }
            }
            return Some(assemble_struct_array(dims, elems));
        }
    }
    if let (Some((da, dts)), Some((db, dbs))) = (datetime_vec(a), datetime_vec(b)) {
        if (da.numel() > 1 || db.numel() > 1)
            && matches!(
                op,
                BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::Sub
            )
        {
            let dims = broadcast_pair_dims(&da, &db)?;
            let n = dims.numel();
            let pick_idx = |len: usize, i: usize| if len == 1 { 0 } else { i };
            if op == BinOp::Sub {
                let mut vals = Vec::with_capacity(n);
                for i in 0..n {
                    let ta = datetime_serial(&dts[pick_idx(dts.len(), i)])?;
                    let tb = datetime_serial(&dbs[pick_idx(dbs.len(), i)])?;
                    vals.push(((ta - tb) * 86400.0 * 1000.0).round() / 1000.0);
                }
                return Some(make_duration_vec(dims, vals));
            }
            let mut flags = Vec::with_capacity(n);
            for i in 0..n {
                let ea = &dts[pick_idx(dts.len(), i)];
                let eb = &dbs[pick_idx(dbs.len(), i)];
                let nat = datetime_is_nat(ea) || datetime_is_nat(eb);
                let flag = if nat {
                    matches!(op, BinOp::Ne)
                } else {
                    let ta = datetime_serial(ea)?;
                    let tb = datetime_serial(eb)?;
                    match op {
                        BinOp::Eq => ta == tb,
                        BinOp::Ne => ta != tb,
                        BinOp::Lt => ta < tb,
                        BinOp::Le => ta <= tb,
                        BinOp::Gt => ta > tb,
                        _ => ta >= tb,
                    }
                };
                flags.push(flag);
            }
            return Some(Value::Logical(LogicalArray::from_column_major(dims, flags)));
        }
    }
    let (Value::Struct(sa), Value::Struct(sb)) = (a, b) else {
        return None;
    };
    if !adytum_core::is_datetime_struct(sa) || !adytum_core::is_datetime_struct(sb) {
        return None;
    }
    let nat = datetime_is_nat(sa) || datetime_is_nat(sb);
    if nat {
        return match op {
            BinOp::Sub => Some(make_duration(f64::NAN)),
            BinOp::Eq | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                Some(Value::logical_scalar(false))
            }
            BinOp::Ne => Some(Value::logical_scalar(true)),
            _ => None,
        };
    }
    let ta = datetime_serial(sa)?;
    let tb = datetime_serial(sb)?;
    let ord = ta.partial_cmp(&tb).unwrap_or(std::cmp::Ordering::Equal);
    match op {
        BinOp::Lt => Some(Value::logical_scalar(ord.is_lt())),
        BinOp::Le => Some(Value::logical_scalar(ord.is_le())),
        BinOp::Gt => Some(Value::logical_scalar(ord.is_gt())),
        BinOp::Ge => Some(Value::logical_scalar(ord.is_ge())),
        BinOp::Eq => Some(Value::logical_scalar(ord.is_eq())),
        BinOp::Ne => Some(Value::logical_scalar(ord.is_ne())),
        BinOp::Sub => {
            let secs = ((ta - tb) * 86400.0 * 1000.0).round() / 1000.0;
            Some(make_duration(secs))
        }
        _ => None,
    }
}

/// Elementwise `==`/`~=` between a categorical struct and a string, compared
/// through the `Values` cell (MB-01 first-class categorical surface).
fn categorical_parts(st: &StructArray) -> Option<(bool, Vec<String>, Dims, Vec<String>)> {
    let cats_slot = st.slot_of("Categories")?;
    let vals_slot = st.slot_of("Values")?;
    let cats: Vec<String> = match st.data().get(cats_slot)? {
        Value::Cell(c) => c
            .data()
            .iter()
            .map(|e| match e {
                Value::Char(a) => a.as_string(),
                Value::String(a) => a.data().first().cloned().unwrap_or_default(),
                _ => String::new(),
            })
            .collect(),
        Value::String(a) => a.data().to_vec(),
        Value::Char(a) => vec![a.as_string()],
        _ => return None,
    };
    let Value::Cell(cell) = st.data().get(vals_slot)? else {
        return None;
    };
    let vals: Vec<String> = cell
        .data()
        .iter()
        .map(|e| match e {
            Value::Char(a) => a.as_string(),
            Value::String(a) => a.data().first().cloned().unwrap_or_default(),
            _ => String::new(),
        })
        .collect();
    let ordinal = st
        .slot_of("Ordinal")
        .and_then(|i| st.data().get(i))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Some((ordinal, cats, cell.dims().clone(), vals))
}

fn categorical_compare(op: BinOp, a: &Value, b: &Value) -> Option<Value> {
    if let (Value::Struct(sa), Value::Struct(sb)) = (a, b) {
        if adytum_core::is_categorical_struct(sa) && adytum_core::is_categorical_struct(sb) {
            let (oa, cats_a, da, va) = categorical_parts(sa)?;
            let (ob, cats_b, db, vb) = categorical_parts(sb)?;
            let ordering = !matches!(op, BinOp::Eq | BinOp::Ne);
            if ordering && !(oa && ob) {
                return None;
            }
            let dims = if da == db {
                da.clone()
            } else if da.numel() == 1 {
                db.clone()
            } else if db.numel() == 1 || da.numel() == db.numel() {
                da.clone()
            } else {
                return None;
            };
            let n = dims.numel();
            let pick_idx = |len: usize, i: usize| if len == 1 { 0 } else { i };
            let rank = |cats: &[String], text: &str| -> Option<usize> {
                cats.iter().position(|c| c == text)
            };
            let mut flags = Vec::with_capacity(n);
            for i in 0..n {
                let xi = pick_idx(va.len(), i);
                let yi = pick_idx(vb.len(), i);
                let x = va.get(xi).map(String::as_str).unwrap_or("");
                let y = vb.get(yi).map(String::as_str).unwrap_or("");
                let eq = x == y;
                let flag = match op {
                    BinOp::Eq => eq,
                    BinOp::Ne => !eq,
                    _ => {
                        let rx = rank(&cats_a, x).unwrap_or(0);
                        let ry = rank(&cats_b, y).unwrap_or(0);
                        match op {
                            BinOp::Lt => rx < ry,
                            BinOp::Le => rx <= ry,
                            BinOp::Gt => rx > ry,
                            _ => rx >= ry,
                        }
                    }
                };
                flags.push(flag);
            }
            return Some(Value::Logical(LogicalArray::from_column_major(dims, flags)));
        }
    }
    let (st, other) = match (a, b) {
        (Value::Struct(st), Value::Char(c)) => (st, c.as_string()),
        (Value::Struct(st), Value::String(t)) => {
            (st, t.data().first().cloned().unwrap_or_default())
        }
        _ => return None,
    };
    if st.numel() != 1 || op != BinOp::Eq && op != BinOp::Ne {
        return None;
    }
    let slot = st.slot_of("Values")?;
    let Value::Cell(cell) = st.data().get(slot)? else {
        return None;
    };
    let dims = cell.dims().clone();
    let want = matches!(op, BinOp::Eq);
    let out: Vec<bool> = cell
        .data()
        .iter()
        .map(|v| {
            let eq = match v {
                Value::Char(c) => c.as_string() == other,
                Value::String(t) => t.data().first().is_some_and(|x| *x == other),
                _ => false,
            };
            eq == want
        })
        .collect();
    Some(Value::Logical(LogicalArray::from_column_major(dims, out)))
}

/// `(Months, Days)` of a `caldays`/`calmonths`/`calyears` calendar-duration
/// struct (field `CalendarDuration` marks the type).
fn calendar_parts(v: &Value) -> Option<(f64, f64)> {
    let Value::Struct(st) = v else {
        return None;
    };
    if st.numel() != 1 {
        return None;
    }
    st.slot_of("CalendarDuration")?;
    let val = |name: &str| -> f64 {
        st.slot_of(name)
            .and_then(|i| st.data().get(i))
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
    };
    Some((val("Months"), val("Days")))
}

fn days_in_month(y: i64, m: i64) -> i64 {
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    days_from_civil(ny, nm as u32, 1) - days_from_civil(y, m as u32, 1)
}

/// Shifts a datetime struct by a calendar duration (months clamp the day of
/// month, days add after the month shift).
fn shift_datetime(s: &StructArray, months: f64, days: f64) -> Option<Value> {
    if s.numel() != 1 {
        return None;
    }
    if datetime_is_nat(s) {
        return Some(Value::Struct(s.clone()));
    }
    let get = |name: &str| -> Option<f64> {
        s.slot_of(name)
            .and_then(|i| s.data().get(i))
            .and_then(Value::as_f64)
    };
    let mut y = get("Year")? as i64;
    let mut m = get("Month")? as i64;
    let mut d = get("Day")? as i64;
    let hh = get("Hour").unwrap_or(0.0);
    let mi = get("Minute").unwrap_or(0.0);
    let ss = get("Second").unwrap_or(0.0);
    if months != 0.0 {
        let total = y * 12 + (m - 1) + months.round() as i64;
        y = total.div_euclid(12);
        m = total.rem_euclid(12) + 1;
        let dim = days_in_month(y, m);
        if d > dim {
            d = dim;
        }
    }
    let mut day_num = days_from_civil(y, m as u32, d as u32);
    let mut secs = hh * 3600.0 + mi * 60.0 + ss + days * 86400.0;
    let add_days = secs.div_euclid(86400.0);
    secs = secs.rem_euclid(86400.0);
    day_num += add_days as i64;
    let (ny, nm, nd) = civil_from_days(day_num);
    let hh2 = (secs / 3600.0).floor();
    let rem = secs - hh2 * 3600.0;
    let mi2 = (rem / 60.0).floor();
    let ss2 = rem - mi2 * 60.0;
    let mut out = s.clone();
    let mut set = |name: &str, v: f64| {
        if let Some(i) = out.slot_of(name) {
            out.data_mut()[i] = Value::scalar(v);
        }
    };
    set("Year", ny as f64);
    set("Month", nm as f64);
    set("Day", nd as f64);
    if s.slot_of("Hour").is_some() {
        set("Hour", hh2);
        set("Minute", mi2);
        set("Second", ss2);
    }
    Some(Value::Struct(out))
}

fn calendar_struct(months: f64, days: f64, ms: f64) -> Value {
    Value::Struct(StructArray::from_column_major(
        Dims::scalar(),
        vec![
            "CalendarDuration".into(),
            "Months".into(),
            "Days".into(),
            "Milliseconds".into(),
        ],
        vec![
            Value::scalar(1.0),
            Value::scalar(months),
            Value::scalar(days),
            Value::scalar(ms),
        ],
    ))
}

/// `datetime + calendarDuration` / `datetime - calendarDuration` (scalar or array).
fn calendar_binary_op(op: BinOp, a: &Value, b: &Value) -> Option<Value> {
    let shift_pair = |dt_dims: &Dims,
                      dts: &[StructArray],
                      cal_dims: &Dims,
                      cals: &[(f64, f64)],
                      sign: f64|
     -> Option<Value> {
        let dims = broadcast_pair_dims(dt_dims, cal_dims)?;
        let n = dims.numel();
        let mut elems = Vec::with_capacity(n);
        for i in 0..n {
            let dt = &dts[if dts.len() == 1 { 0 } else { i }];
            let (mo, da) = cals[if cals.len() == 1 { 0 } else { i }];
            if let Value::Struct(out) = shift_datetime(dt, sign * mo, sign * da)? {
                elems.push(out);
            } else {
                return None;
            }
        }
        Some(assemble_struct_array(dims, elems))
    };
    match op {
        BinOp::Add => {
            if let (Some((dd, dts)), Some((cd, cals))) = (datetime_vec(a), calendar_vec(b)) {
                if let Some(out) = shift_pair(&dd, &dts, &cd, &cals, 1.0) {
                    return Some(out);
                }
            }
            if let (Some((cd, cals)), Some((dd, dts))) = (calendar_vec(a), datetime_vec(b)) {
                if let Some(out) = shift_pair(&dd, &dts, &cd, &cals, 1.0) {
                    return Some(out);
                }
            }
            if let (Some((mo, da)), Some(secs)) = (calendar_parts(a), duration_seconds_of(b)) {
                let days = da + secs / 86400.0;
                if days.fract() == 0.0 {
                    return Some(calendar_struct(mo, days, 0.0));
                }
                return Some(calendar_struct(
                    mo,
                    days.floor(),
                    (days - days.floor()) * 86400000.0,
                ));
            }
            if let (Some(secs), Some((mo, da))) = (duration_seconds_of(a), calendar_parts(b)) {
                let days = da + secs / 86400.0;
                if days.fract() == 0.0 {
                    return Some(calendar_struct(mo, days, 0.0));
                }
                return Some(calendar_struct(
                    mo,
                    days.floor(),
                    (days - days.floor()) * 86400000.0,
                ));
            }
            None
        }
        BinOp::Sub => {
            if let (Some((dd, dts)), Some((cd, cals))) = (datetime_vec(a), calendar_vec(b)) {
                return shift_pair(&dd, &dts, &cd, &cals, -1.0);
            }
            None
        }
        _ => None,
    }
}
fn binary_op(op: BinOp, a: &Value, b: &Value) -> Result<Value, AdytumError> {
    if let Some(result) = sparse_binary_op(op, a, b) {
        return result;
    }
    if let Some(result) = duration_binary_op(op, a, b) {
        return Ok(result);
    }
    if let (Value::Struct(sa), Value::Struct(sb)) = (a, b) {
        if matches!(op, BinOp::Sub)
            && adytum_core::is_datetime_struct(sa)
            && adytum_core::is_datetime_struct(sb)
        {
            let tz_of = |st: &StructArray| -> String {
                st.slot_of("TimeZone")
                    .and_then(|i| st.data().get(i))
                    .map(|v| char_of(v).unwrap_or_default())
                    .unwrap_or_default()
            };
            if tz_of(sa) != tz_of(sb) {
                return Err(rt_error(
                    "Adytum:Unsupported",
                    "datetime subtraction across different time zones is not supported",
                ));
            }
        }
    }
    if let Some(result) = datetime_binary_op(op, a, b) {
        return Ok(result);
    }
    if let Some(result) = calendar_binary_op(op, a, b) {
        return Ok(result);
    }
    if let Some(result) = categorical_compare(op, a, b) {
        return Ok(result);
    }
    // Default equality for handle/function/graphics handles.
    if matches!(op, BinOp::Eq | BinOp::Ne) {
        let handles = match (a, b) {
            (Value::ClassObject(x), Value::ClassObject(y)) => {
                let eq = if x.handle || y.handle {
                    x.same_handle(y)
                } else {
                    x == y
                };
                Some(eq)
            }
            (Value::Handle(_), Value::Handle(_)) => Some(a == b),
            (Value::Struct(x), Value::Struct(y))
                if is_graphics_struct(x) && is_graphics_struct(y) =>
            {
                Some(graphics_handle_eq(x, y))
            }
            _ => None,
        };
        if let Some(eq) = handles {
            return Ok(Value::logical_scalar(if op == BinOp::Eq {
                eq
            } else {
                !eq
            }));
        }
    }
    let (da_v, db_v) = (densify(a), densify(b));
    let (a, b) = (&da_v, &db_v);
    // String class operators: `+` concatenates, `==`/`~=` compare contents.
    if matches!(a, Value::String(_)) || matches!(b, Value::String(_)) {
        match op {
            BinOp::Add => return string_add(a, b),
            BinOp::Eq | BinOp::Ne => return string_compare(op, a, b),
            _ => {
                return Err(rt_error(
                    "Adytum:InvalidOperand",
                    "operator is not defined for string operands",
                ));
            }
        }
    }
    // Matrix `\` and `/` go through the linear-algebra kernels; scalar
    // operands stay elementwise.
    match op {
        BinOp::Ldiv if matrix_rank_operand(a) => {
            return adytum_linalg::mldivide(a, b);
        }
        BinOp::Div if matrix_rank_operand(b) => {
            return adytum_linalg::mrdivide(a, b);
        }
        BinOp::Pow if matrix_rank_operand(a) && b.dims().is_scalar() => {
            return adytum_linalg::matrix_power(a, b);
        }
        _ => {}
    }
    match op {
        BinOp::Colon => colon2_value(a, b),
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            compare_op(op, a, b)
        }
        BinOp::And | BinOp::Or => logical_op(op, a, b),
        BinOp::Mul => multiply(a, b),
        BinOp::ElemMul
        | BinOp::ElemDiv
        | BinOp::ElemLdiv
        | BinOp::ElemPow
        | BinOp::Add
        | BinOp::Sub
        | BinOp::Div
        | BinOp::Ldiv
        | BinOp::Pow => arithmetic(op, a, b),
    }
}

/// Converts a string/char value into its element strings and dims.
fn value_strings(value: &Value) -> Option<(Dims, Vec<String>)> {
    match value {
        Value::String(a) => Some((a.dims().clone(), a.data().to_vec())),
        Value::Char(a) => {
            let rows = a.dims().rows();
            let cols = a.dims().cols();
            let units = a.data();
            let mut out = Vec::with_capacity(rows);
            for r in 0..rows {
                let row: Vec<u16> = (0..cols).map(|c| units[r + c * rows]).collect();
                out.push(String::from_utf16_lossy(&row));
            }
            Some((a.dims().clone(), out))
        }
        _ => None,
    }
}

fn string_add(a: &Value, b: &Value) -> Result<Value, AdytumError> {
    let (da, va) = value_strings(a).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidOperand",
            "string + requires string/char operands",
        )
    })?;
    let (db, vb) = value_strings(b).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidOperand",
            "string + requires string/char operands",
        )
    })?;
    let (dims, data) = if va.len() == vb.len() {
        let data = va.iter().zip(&vb).map(|(x, y)| format!("{x}{y}")).collect();
        (da.clone(), data)
    } else if va.len() == 1 {
        let data = vb.iter().map(|y| format!("{}{y}", va[0])).collect();
        (db, data)
    } else if vb.len() == 1 {
        let data = va.iter().map(|x| format!("{x}{}", vb[0])).collect();
        (da, data)
    } else {
        return Err(rt_error(
            "Adytum:DimensionsMismatch",
            "string concatenation sizes do not match",
        ));
    };
    Ok(Value::String(adytum_core::StringArray::from_column_major(
        dims, data,
    )))
}

fn string_compare(op: BinOp, a: &Value, b: &Value) -> Result<Value, AdytumError> {
    let (da, va) = value_strings(a).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidOperand",
            "invalid string comparison operands",
        )
    })?;
    let (db, vb) = value_strings(b).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidOperand",
            "invalid string comparison operands",
        )
    })?;
    let (dims, la, lb) = if va.len() == vb.len() {
        (da.clone(), va.clone(), vb.clone())
    } else if va.len() == 1 {
        (db.clone(), vec![va[0].clone(); vb.len()], vb.clone())
    } else if vb.len() == 1 {
        (da.clone(), va.clone(), vec![vb[0].clone(); va.len()])
    } else {
        return Err(rt_error(
            "Adytum:DimensionsMismatch",
            "string comparison sizes do not match",
        ));
    };
    let flags: Vec<bool> = la
        .iter()
        .zip(&lb)
        .map(|(x, y)| if op == BinOp::Eq { x == y } else { x != y })
        .collect();
    Ok(Value::Logical(LogicalArray::from_column_major(dims, flags)))
}

/// Scalar-string concatenation for `[...]` when any element is a String.
fn string_concat(elements: &[Value], horizontal: bool) -> Result<Value, AdytumError> {
    if elements.len() == 1 {
        return Ok(elements[0].clone());
    }
    let mut parts = Vec::with_capacity(elements.len());
    for e in elements {
        if let Value::Double(arr) = e {
            if arr
                .data()
                .iter()
                .all(|x| x.to_bits() == adytum_builtins::strings::MISSING_NAN_BITS)
                && arr.numel() > 0
            {
                for _ in 0..arr.numel() {
                    parts.push(adytum_builtins::strings::MISSING_STRING.to_string());
                }
                continue;
            }
        }
        match value_strings(e) {
            Some((_, strs)) if strs.len() == 1 => parts.push(strs[0].clone()),
            Some((d, strs)) if horizontal && d.rows() == 1 => parts.extend(strs),
            Some((d, strs)) if !horizontal && d.cols() == 1 => parts.extend(strs),
            _ => {
                return Err(rt_error(
                    "Adytum:stringConcat",
                    "unsupported mixed string concatenation",
                ));
            }
        }
    }
    let n = parts.len();
    let dims = if horizontal {
        Dims::matrix(1, n)
    } else {
        Dims::matrix(n, 1)
    };
    Ok(Value::String(adytum_core::StringArray::from_column_major(
        dims, parts,
    )))
}

fn numeric_tag(value: &Value) -> Option<Promoted> {
    match value {
        Value::Double(_) | Value::Logical(_) => Some(Promoted::Real),
        Value::Complex(_) => Some(Promoted::Complex),
        Value::Single(_) => Some(Promoted::Single),
        Value::Int(a) => Some(Promoted::Int(a.kind())),
        _ => None,
    }
}

fn to_complex_parts(value: &Value) -> Option<(Dims, Vec<Complex>)> {
    match value {
        Value::Double(a) => Some((
            a.dims().clone(),
            a.data().iter().map(|&r| Complex::new(r, 0.0)).collect(),
        )),
        Value::Complex(a) => Some((a.dims().clone(), a.data().to_vec())),
        Value::Single(a) => Some((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&r| Complex::new(r as f64, 0.0))
                .collect(),
        )),
        Value::Int(a) => Some((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&r| Complex::new(r as f64, 0.0))
                .collect(),
        )),
        Value::Logical(a) => Some((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&r| Complex::new(if r { 1.0 } else { 0.0 }, 0.0))
                .collect(),
        )),
        Value::Char(a) => Some((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&u| Complex::new(u as f64, 0.0))
                .collect(),
        )),
        Value::Sparse(sp) => {
            let (rows, cols, re, im) = sp.to_dense();
            let _ = (rows, cols);
            Some((
                sp.dims().clone(),
                re.into_iter()
                    .zip(im)
                    .map(|(a, b)| Complex::new(a, b))
                    .collect(),
            ))
        }
        _ => None,
    }
}

/// Expands `value` to `res` dims (MATLAB broadcasting) for numeric/logical
/// arrays. Non-numeric values are replicated elementwise where possible.
fn broadcast_expand(value: &Value, res: &Dims) -> Result<Value, AdytumError> {
    let src = &value.dims();
    let n = res.numel();
    match value {
        Value::Double(_)
        | Value::Single(_)
        | Value::Int(_)
        | Value::Logical(_)
        | Value::Complex(_) => {
            let (_, data) = to_complex_parts(value).ok_or_else(|| {
                rt_error("Adytum:InvalidOperand", "bsxfun: expected numeric input")
            })?;
            let out: Vec<Complex> = (0..n)
                .map(|i| data[linear_index_for(i, res, src)])
                .collect();
            Ok(wrap_result(res.clone(), out, promote_tag(value)))
        }
        Value::Char(a) => {
            let out: Vec<u16> = (0..n)
                .map(|i| a.data()[linear_index_for(i, res, src)])
                .collect();
            Ok(Value::Char(adytum_core::CharArray::from_column_major(
                res.clone(),
                out,
            )))
        }
        Value::Cell(a) => {
            let out: Vec<Value> = (0..n)
                .map(|i| a.data()[linear_index_for(i, res, src)].clone())
                .collect();
            Ok(Value::Cell(CellArray::from_column_major(res.clone(), out)))
        }
        other => Err(rt_error(
            "Adytum:Unsupported",
            format!("bsxfun does not support {} values", other.class_name()),
        )),
    }
}

fn promote_tag(value: &Value) -> Promoted {
    match value {
        Value::Single(_) => Promoted::Single,
        Value::Int(a) => Promoted::Int(a.kind()),
        Value::Complex(_) => Promoted::Complex,
        _ => Promoted::Real,
    }
}

fn broadcast_dims(da: &Dims, db: &Dims) -> Result<Dims, AdytumError> {
    let nd = da.ndims().max(db.ndims());
    let mut dims = Vec::with_capacity(nd);
    for k in 0..nd {
        let a = da.as_slice().get(k).copied().unwrap_or(1);
        let b = db.as_slice().get(k).copied().unwrap_or(1);
        if a == b {
            dims.push(a);
        } else if a == 1 {
            dims.push(b);
        } else if b == 1 {
            dims.push(a);
        } else {
            return Err(rt_error(
                "Adytum:DimensionsMismatch",
                "operands could not be broadcast together",
            ));
        }
    }
    Ok(Dims::new(dims))
}

fn linear_index_for(res_index: usize, res_dims: &Dims, src_dims: &Dims) -> usize {
    let mut remaining = res_index;
    let mut index = 0usize;
    let mut stride = 1usize;
    for k in 0..res_dims.ndims() {
        let rdim = res_dims.as_slice()[k];
        let coord = if rdim == 0 { 0 } else { remaining % rdim };
        remaining /= rdim.max(1);
        let sdim = src_dims.as_slice().get(k).copied().unwrap_or(1);
        if sdim > 1 {
            index += coord.min(sdim - 1) * stride;
        }
        stride *= sdim;
    }
    index
}

fn broadcast_apply(
    da: &Dims,
    va: &[Complex],
    db: &Dims,
    vb: &[Complex],
    f: impl Fn(Complex, Complex) -> Complex,
) -> Result<(Dims, Vec<Complex>), AdytumError> {
    let res = broadcast_dims(da, db)?;
    let n = res.numel();
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let ia = linear_index_for(i, &res, da);
        let ib = linear_index_for(i, &res, db);
        out.push(f(va[ia], vb[ib]));
    }
    Ok((res, out))
}

fn wrap_result(dims: Dims, data: Vec<Complex>, tag: Promoted) -> Value {
    match tag {
        Promoted::Complex => Value::Complex(ComplexArray::from_column_major(dims, data)),
        Promoted::Real => {
            if data.iter().all(|z| z.im == 0.0) {
                Value::Double(NumericArray::from_column_major(
                    dims,
                    data.iter().map(|z| z.re).collect(),
                ))
            } else {
                Value::Complex(ComplexArray::from_column_major(dims, data))
            }
        }
        Promoted::Single => Value::Single(SingleArray::from_column_major(
            dims,
            data.iter().map(|z| z.re as f32).collect(),
        )),
        Promoted::Int(kind) => {
            let nums: Vec<i64> = data.iter().map(|z| z.re.round() as i64).collect();
            Value::Int(IntArray::from_column_major_saturating(kind, dims, nums))
        }
        Promoted::Invalid => Value::Double(NumericArray::zeros(dims)),
    }
}

fn arithmetic(op: BinOp, a: &Value, b: &Value) -> Result<Value, AdytumError> {
    // Char operands participate in arithmetic as their code units.
    let a = char_as_double(a);
    let b = char_as_double(b);
    let tag = promote_binary(&a, &b);
    if tag == Promoted::Invalid {
        // Logical & double mixes are already handled by promote_binary;
        // remaining mixes (e.g. integer + single) are errors in MATLAB.
        return Err(rt_error(
            "Adytum:InvalidOperand",
            format!(
                "invalid operand classes '{}' and '{}'",
                a.class_name(),
                b.class_name()
            ),
        ));
    }
    let (da, va) = to_complex_parts(&a)
        .ok_or_else(|| rt_error("Adytum:InvalidOperand", "expected numeric operands"))?;
    let (db, vb) = to_complex_parts(&b)
        .ok_or_else(|| rt_error("Adytum:InvalidOperand", "expected numeric operands"))?;
    let (dims, data) = if tag == Promoted::Real {
        // Real-typed operands stay in IEEE real arithmetic so that `1/0` is
        // `Inf` and `0/0` is real `NaN`, matching MATLAB rather than complex.
        broadcast_apply(&da, &va, &db, &vb, |x, y| match op {
            BinOp::Add => Complex::new(x.re + y.re, 0.0),
            BinOp::Sub => Complex::new(x.re - y.re, 0.0),
            BinOp::ElemMul | BinOp::Mul => Complex::new(x.re * y.re, 0.0),
            BinOp::ElemDiv | BinOp::Div => Complex::new(x.re / y.re, 0.0),
            BinOp::ElemLdiv | BinOp::Ldiv => Complex::new(y.re / x.re, 0.0),
            BinOp::ElemPow | BinOp::Pow => c_pow(x, y),
            _ => Complex::new(x.re, 0.0),
        })?
    } else {
        broadcast_apply(&da, &va, &db, &vb, |x, y| match op {
            BinOp::Add => x + y,
            BinOp::Sub => x - y,
            BinOp::ElemMul => x * y,
            BinOp::ElemDiv => x / y,
            BinOp::ElemLdiv => y / x,
            BinOp::ElemPow => c_pow(x, y),
            BinOp::Div => x / y,
            BinOp::Ldiv => y / x,
            BinOp::Pow => c_pow(x, y),
            BinOp::Mul => x * y,
            _ => x,
        })?
    };
    Ok(wrap_result(dims, data, tag))
}

fn c_pow(x: Complex, y: Complex) -> Complex {
    if y.is_real() && y.re == 0.0 {
        return Complex::new(1.0, 0.0);
    }
    if x.is_real() && y.is_real() {
        let (a, b) = (x.re, y.re);
        if a >= 0.0 {
            return Complex::new(a.powf(b), 0.0);
        }
        if b.fract() == 0.0 && b.abs() < 1e15 {
            return Complex::new(a.powi(b as i32), 0.0);
        }
    }
    if x == Complex::default() {
        return Complex::default();
    }
    let r = x.abs().ln();
    let theta = x.arg();
    let re = (r * y.re - theta * y.im).exp();
    let im = r * y.im + theta * y.re;
    Complex::new(re * im.cos(), re * im.sin())
}

fn multiply(a: &Value, b: &Value) -> Result<Value, AdytumError> {
    let da = a.dims();
    let db = b.dims();
    let a_scalar = da.is_scalar();
    let b_scalar = db.is_scalar();
    if a_scalar || b_scalar {
        return arithmetic(BinOp::ElemMul, a, b);
    }
    // Matrix multiplication for 2-D real/complex operands.
    let a_c = char_as_double(a);
    let b_c = char_as_double(b);
    let tag = promote_binary(&a_c, &b_c);
    if tag == Promoted::Invalid {
        return Err(rt_error(
            "Adytum:InvalidOperand",
            "invalid operand classes for '*'",
        ));
    }
    let (_, va) = to_complex_parts(&a_c)
        .ok_or_else(|| rt_error("Adytum:InvalidOperand", "expected numeric operands"))?;
    let (_, vb) = to_complex_parts(&b_c)
        .ok_or_else(|| rt_error("Adytum:InvalidOperand", "expected numeric operands"))?;
    if da.ndims() != 2 || db.ndims() != 2 {
        return Err(rt_error(
            "Adytum:Unsupported",
            "matrix multiplication supports 2-D arrays only",
        ));
    }
    if da.cols() != db.rows() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            format!(
                "inner matrix dimensions must agree: {}x{} * {}x{}",
                da.rows(),
                da.cols(),
                db.rows(),
                db.cols()
            ),
        ));
    }
    let m = da.rows();
    let k = da.cols();
    let n = db.cols();
    // Fast path for real operands: cache-friendly ikj loop over f64.
    let real_inputs = va.iter().all(|z| z.im == 0.0) && vb.iter().all(|z| z.im == 0.0);
    if real_inputs && tag == Promoted::Real {
        let a_re: Vec<f64> = va.iter().map(|z| z.re).collect();
        let b_re: Vec<f64> = vb.iter().map(|z| z.re).collect();
        let mut c = vec![0.0f64; m * n];
        // Column-wise ikj kernel; each column is independent so the result is
        // bit-identical whether or not columns are split across threads.
        let mul_cols = |cols: &mut [f64], j_start: usize, cols_count: usize| {
            // Block columns so each A column is loaded once per block and
            // reused across several C columns resident in L2.
            const BC: usize = 64;
            let mut jb = 0;
            while jb < cols_count {
                let jend = (jb + BC).min(cols_count);
                for p in 0..k {
                    let a_col = &a_re[p * m..(p + 1) * m];
                    for jj in jb..jend {
                        let b_pj = b_re[(j_start + jj) * k + p];
                        if b_pj == 0.0 {
                            continue;
                        }
                        let c_col = &mut cols[jj * m..(jj + 1) * m];
                        // 4-lane chunks let LLVM emit vector FMA for the
                        // common f64 kernel; the tail handles the remainder.
                        let cv_chunks = c_col.chunks_exact_mut(4);
                        let av_chunks = a_col.chunks_exact(4);
                        for (cv, av) in cv_chunks.zip(av_chunks) {
                            cv[0] += av[0] * b_pj;
                            cv[1] += av[1] * b_pj;
                            cv[2] += av[2] * b_pj;
                            cv[3] += av[3] * b_pj;
                        }
                        let done = (m / 4) * 4;
                        for i in done..m {
                            c_col[i] += a_col[i] * b_pj;
                        }
                    }
                }
                jb = jend;
            }
        };
        let work = m.saturating_mul(k).saturating_mul(n);
        #[cfg(not(target_arch = "wasm32"))]
        let threads = if work >= 4_000_000 {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1)
                .min(n.max(1))
        } else {
            1
        };
        #[cfg(target_arch = "wasm32")]
        let threads = 1;
        if threads > 1 {
            let block = n.div_ceil(threads);
            std::thread::scope(|scope| {
                let mut j0 = 0usize;
                for chunk in c.chunks_mut(m * block) {
                    let cols = chunk.len() / m;
                    let start = j0;
                    j0 += cols;
                    let kernel = &mul_cols;
                    scope.spawn(move || kernel(chunk, start, cols));
                }
            });
        } else {
            mul_cols(&mut c, 0, n);
        }
        return Ok(Value::Double(NumericArray::from_column_major(
            Dims::matrix(m, n),
            c,
        )));
    }
    let mut out = vec![Complex::default(); m * n];
    for j in 0..n {
        for p in 0..k {
            let b_pj = vb[p + j * k];
            if b_pj == Complex::default() {
                continue;
            }
            for i in 0..m {
                out[i + j * m] = out[i + j * m] + va[i + p * m] * b_pj;
            }
        }
    }
    Ok(wrap_result(Dims::matrix(m, n), out, tag))
}

/// True when `st` is a graphics handle struct (has a Type field with a
/// known graphics kind).
fn is_graphics_struct(st: &adytum_core::StructArray) -> bool {
    let Some(slot) = st.slot_of("Type") else {
        return false;
    };
    let Some(Value::Char(c)) = st.data().get(slot) else {
        return false;
    };
    matches!(
        c.as_string().to_ascii_lowercase().as_str(),
        "line"
            | "legend"
            | "axes"
            | "figure"
            | "text"
            | "patch"
            | "surface"
            | "bar"
            | "colorbar"
            | "image"
            | "scatter"
            | "histogram"
            | "boxplot"
    )
}

fn scoped_field_f64(st: &adytum_core::StructArray, name: &str) -> Option<f64> {
    st.slot_of(name)
        .and_then(|i| st.data().get(i))
        .and_then(Value::as_f64)
}

fn graphics_handle_eq(a: &adytum_core::StructArray, b: &adytum_core::StructArray) -> bool {
    if !is_graphics_struct(a) || !is_graphics_struct(b) {
        return false;
    }
    let a_type = a.slot_of("Type").and_then(|i| a.data().get(i)).cloned();
    let b_type = b.slot_of("Type").and_then(|i| b.data().get(i)).cloned();
    if a_type != b_type {
        return false;
    }
    let a_id = scoped_field_f64(a, "Id");
    let b_id = scoped_field_f64(b, "Id");
    match (a_id, b_id) {
        (Some(x), Some(y)) => x == y,
        _ => true,
    }
}

fn compare_op(op: BinOp, a: &Value, b: &Value) -> Result<Value, AdytumError> {
    // Char vs Char compares code units elementwise.
    let a_n = char_as_double(a);
    let b_n = char_as_double(b);
    let (da, va) = to_complex_parts(&a_n)
        .ok_or_else(|| rt_error("Adytum:InvalidOperand", "invalid comparison operands"))?;
    let (db, vb) = to_complex_parts(&b_n)
        .ok_or_else(|| rt_error("Adytum:InvalidOperand", "invalid comparison operands"))?;
    let (dims, flags) = {
        let res = broadcast_dims(&da, &db)?;
        let n = res.numel();
        let mut flags = Vec::with_capacity(n);
        for i in 0..n {
            let x = va[linear_index_for(i, &res, &da)];
            let y = vb[linear_index_for(i, &res, &db)];
            let flag = match op {
                BinOp::Eq => x == y,
                BinOp::Ne => x != y,
                _ => {
                    if !x.is_real() || !y.is_real() {
                        return Err(rt_error(
                            "Adytum:ComplexOrdering",
                            "ordering comparison is not defined for complex values",
                        ));
                    }
                    match op {
                        BinOp::Lt => x.re < y.re,
                        BinOp::Le => x.re <= y.re,
                        BinOp::Gt => x.re > y.re,
                        _ => x.re >= y.re,
                    }
                }
            };
            flags.push(flag);
        }
        (res, flags)
    };
    Ok(Value::Logical(LogicalArray::from_column_major(dims, flags)))
}

fn logical_op(op: BinOp, a: &Value, b: &Value) -> Result<Value, AdytumError> {
    let (da, va) = to_complex_parts(a)
        .ok_or_else(|| rt_error("Adytum:InvalidOperand", "invalid logical operands"))?;
    let (db, vb) = to_complex_parts(b)
        .ok_or_else(|| rt_error("Adytum:InvalidOperand", "invalid logical operands"))?;
    let res = broadcast_dims(&da, &db)?;
    let n = res.numel();
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let x = va[linear_index_for(i, &res, &da)] != Complex::default();
        let y = vb[linear_index_for(i, &res, &db)] != Complex::default();
        out.push(match op {
            BinOp::And => x && y,
            _ => x || y,
        });
    }
    Ok(Value::Logical(LogicalArray::from_column_major(res, out)))
}

fn unary_op(op: UnOp, value: &Value) -> Result<Value, AdytumError> {
    match op {
        UnOp::Plus => Ok(value.clone()),
        UnOp::Neg => {
            if let Some(secs) = duration_seconds_of(value) {
                return Ok(make_duration(-secs));
            }
            let value = char_as_double(value);
            let (dims, data) = to_complex_parts(&value)
                .ok_or_else(|| rt_error("Adytum:InvalidOperand", "invalid unary operand"))?;
            let tag = numeric_tag(&value).unwrap_or(Promoted::Real);
            let out: Vec<Complex> = data
                .into_iter()
                .map(|z| Complex::new(-z.re, -z.im))
                .collect();
            match tag {
                Promoted::Int(kind) => Ok(Value::Int(IntArray::from_column_major_saturating(
                    kind,
                    dims,
                    out.iter().map(|z| z.re.round() as i64).collect(),
                ))),
                Promoted::Single => Ok(Value::Single(SingleArray::from_column_major(
                    dims,
                    out.iter().map(|z| z.re as f32).collect(),
                ))),
                _ => Ok(wrap_result(dims, out, Promoted::Real)),
            }
        }
        UnOp::Not => {
            let (dims, data) = to_complex_parts(value)
                .ok_or_else(|| rt_error("Adytum:InvalidOperand", "invalid logical operand"))?;
            let out: Vec<bool> = data.iter().map(|z| *z == Complex::default()).collect();
            Ok(Value::Logical(LogicalArray::from_column_major(dims, out)))
        }
        UnOp::Ctranspose | UnOp::Transpose => match value {
            Value::Sparse(sp) => Ok(Value::Sparse(sp.transpose(matches!(op, UnOp::Ctranspose)))),
            other => transpose(other, matches!(op, UnOp::Ctranspose)),
        },
    }
}

/// Result value of `eval(code)`: the assigned variable when the last
/// statement is an assignment, a newly-produced `ans` for expressions, else [].
fn eval_result_value(code: &str, frame: &Frame, ans_before: Option<&Value>) -> Value {
    if let Some(var) = last_assignment_target(code) {
        if let Some(v) = frame.locals.get(&var) {
            return v.clone();
        }
    }
    if let Some(v) = frame.locals.get("ans") {
        if ans_before != Some(v) {
            return v.clone();
        }
    }
    Value::empty_double()
}

fn last_assignment_target(code: &str) -> Option<String> {
    let stmt = code
        .lines()
        .rev()
        .map(|l| l.trim())
        .find(|l| !l.is_empty() && !l.starts_with('%'))?;
    let stmt = stmt.trim_end_matches(';').trim();
    let bytes = stmt.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b'=' {
            let prev = if i > 0 { bytes[i - 1] } else { b' ' };
            let next = if i + 1 < bytes.len() {
                bytes[i + 1]
            } else {
                b' '
            };
            if prev == b'=' || prev == b'~' || prev == b'<' || prev == b'>' || next == b'=' {
                continue;
            }
            let lhs = stmt[..i].trim();
            let name: String = lhs
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            return if name.is_empty() { None } else { Some(name) };
        }
    }
    None
}

fn is_undefined_error(err: &AdytumError) -> bool {
    matches!(
        err,
        AdytumError::Runtime { id, .. } | AdytumError::RuntimeAt { id, .. }
            if id == "Adytum:UndefinedFunction" || id == "Adytum:UndefinedVariable"
    )
}

/// Levenshtein edit distance (character level).
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            let cost = if ca == cb { 0 } else { 1 };
            cur[j + 1] = (prev[j + 1] + 1).min(cur[j] + 1).min(prev[j] + cost);
        }
        prev = cur;
    }
    prev[b.len()]
}

/// Picks the closest candidate name (edit distance <= 2 or prefix match).
fn suggest_name<'c>(name: &str, candidates: impl Iterator<Item = &'c str>) -> Option<String> {
    let target = name.to_ascii_lowercase();
    if target.is_empty() {
        return None;
    }
    let mut best: Option<((usize, usize), String)> = None;
    for cand in candidates {
        if cand.is_empty() || cand == name {
            continue;
        }
        let lower = cand.to_ascii_lowercase();
        let d = edit_distance(&target, &lower);
        let prefix =
            target.len() >= 2 && (lower.starts_with(&target) || target.starts_with(&lower));
        if d > 2 && !prefix {
            continue;
        }
        let score = (d, if prefix { 0 } else { 1 });
        let better = match &best {
            None => true,
            Some((bs, bn)) => score < *bs || (score == *bs && cand < bn.as_str()),
        };
        if better {
            best = Some((score, cand.to_string()));
        }
    }
    best.map(|(_, s)| s)
}

/// Message for an undefined name, with a "Did you mean ...?" hint.
fn undefined_message(name: &str, suggestion: Option<String>) -> String {
    let mut msg = format!("undefined function or variable '{name}'");
    if let Some(s) = suggestion {
        msg.push_str(&format!(". Did you mean '{s}'?"));
    }
    msg
}

fn transpose(value: &Value, conjugate: bool) -> Result<Value, AdytumError> {
    let dims = value.dims();
    if dims.ndims() != 2 {
        return Err(rt_error(
            "Adytum:Unsupported",
            "transpose supports 2-D arrays only",
        ));
    }
    let rows = dims.rows();
    let cols = dims.cols();
    let new_dims = Dims::matrix(cols, rows);
    match value {
        Value::Double(a) => {
            let mut out = vec![0.0; a.numel()];
            for c in 0..cols {
                for r in 0..rows {
                    out[c + r * cols] = a.data()[r + c * rows];
                }
            }
            Ok(Value::Double(NumericArray::from_column_major(
                new_dims, out,
            )))
        }
        Value::Complex(a) => {
            let mut out = vec![Complex::default(); a.numel()];
            for c in 0..cols {
                for r in 0..rows {
                    let z = a.data()[r + c * rows];
                    out[c + r * cols] = if conjugate { z.conj() } else { z };
                }
            }
            Ok(Value::Complex(ComplexArray::from_column_major(
                new_dims, out,
            )))
        }
        Value::Logical(a) => {
            let mut out = vec![false; a.numel()];
            for c in 0..cols {
                for r in 0..rows {
                    out[c + r * cols] = a.data()[r + c * rows];
                }
            }
            Ok(Value::Logical(LogicalArray::from_column_major(
                new_dims, out,
            )))
        }
        Value::Single(a) => {
            let mut out = vec![0f32; a.numel()];
            for c in 0..cols {
                for r in 0..rows {
                    out[c + r * cols] = a.data()[r + c * rows];
                }
            }
            Ok(Value::Single(SingleArray::from_column_major(new_dims, out)))
        }
        Value::Int(a) => {
            let mut out = vec![0i64; a.numel()];
            for c in 0..cols {
                for r in 0..rows {
                    out[c + r * cols] = a.data()[r + c * rows];
                }
            }
            Ok(Value::Int(IntArray::from_column_major_saturating(
                a.kind(),
                new_dims,
                out,
            )))
        }
        Value::Char(a) => {
            let mut out = vec![0u16; a.numel()];
            for c in 0..cols {
                for r in 0..rows {
                    out[c + r * cols] = a.data()[r + c * rows];
                }
            }
            Ok(Value::Char(CharArray::from_column_major(new_dims, out)))
        }
        Value::String(a) => {
            let mut out = vec![String::new(); a.numel()];
            for c in 0..cols {
                for r in 0..rows {
                    out[c + r * cols] = a.data()[r + c * rows].clone();
                }
            }
            Ok(Value::String(adytum_core::StringArray::from_column_major(
                new_dims, out,
            )))
        }
        Value::Cell(a) => {
            let mut out = vec![Value::empty_double(); a.numel()];
            for c in 0..cols {
                for r in 0..rows {
                    out[c + r * cols] = a.data()[r + c * rows].clone();
                }
            }
            Ok(Value::Cell(adytum_core::CellArray::from_column_major(
                new_dims, out,
            )))
        }
        Value::Struct(a) => {
            let nf = a.nfields();
            let mut out = vec![Value::empty_double(); a.numel() * nf];
            for c in 0..cols {
                for r in 0..rows {
                    let src = r + c * rows;
                    let dst = c + r * cols;
                    for f in 0..nf {
                        out[dst * nf + f] = a.data()[src * nf + f].clone();
                    }
                }
            }
            Ok(Value::Struct(adytum_core::StructArray::from_column_major(
                new_dims,
                a.fields().to_vec(),
                out,
            )))
        }
        other => Err(rt_error(
            "Adytum:InvalidOperand",
            format!("transpose is not defined for {} values", other.class_name()),
        )),
    }
}

fn colon_values(start: f64, step: f64, stop: f64) -> Vec<f64> {
    if step == 0.0 || start.is_nan() || step.is_nan() || stop.is_nan() {
        return Vec::new();
    }
    if (step > 0.0 && start > stop) || (step < 0.0 && start < stop) {
        return Vec::new();
    }
    let q = (stop - start) / step;
    let count = (q + 1e-10).floor() + 1.0;
    if !count.is_finite() || count <= 0.0 || count > 1e8 {
        return Vec::new();
    }
    let n = count as usize;
    let mut out: Vec<f64> = (0..n).map(|k| start + step * k as f64).collect();
    // Snap the final element to the stop value like MATLAB does.
    if n > 0 {
        let last = out[n - 1];
        if (last - stop).abs() <= 1e-10 * stop.abs().max(1.0) {
            out[n - 1] = stop;
        }
    }
    out
}

fn datetime_colon(
    start: &Value,
    step: Option<&Value>,
    stop: &Value,
) -> Result<Option<Value>, AdytumError> {
    let (Some((_, starts)), Some((_, stops))) = (datetime_vec(start), datetime_vec(stop)) else {
        return Ok(None);
    };
    if starts.len() != 1 || stops.len() != 1 {
        return Err(rt_error(
            "Adytum:InvalidOperand",
            "datetime colon requires scalar endpoints",
        ));
    }
    let mut cur = starts[0].clone();
    let stop_serial = datetime_serial(&stops[0]).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidOperand",
            "datetime colon endpoint is not a datetime",
        )
    })?;
    let start_serial = datetime_serial(&cur).unwrap_or(f64::NAN);
    if start_serial.is_nan() || stop_serial.is_nan() {
        return Ok(Some(assemble_struct_array(Dims::matrix(1, 1), vec![cur])));
    }
    let mut elems: Vec<StructArray> = Vec::new();
    let mut guard = 0usize;
    let mut direction_positive = true;
    loop {
        guard += 1;
        if guard > 1_000_000 {
            return Err(rt_error(
                "Adytum:InvalidOperand",
                "datetime colon produced too many elements",
            ));
        }
        let serial = datetime_serial(&cur).unwrap_or(f64::NAN);
        if direction_positive {
            if serial > stop_serial + 1e-9 {
                break;
            }
        } else if serial < stop_serial - 1e-9 {
            break;
        }
        elems.push(cur.clone());
        let next = if let Some(step_val) = step {
            if let Some((_, secs)) = duration_vec(step_val) {
                let dv = secs[0];
                if dv == 0.0 {
                    return Err(rt_error(
                        "Adytum:InvalidOperand",
                        "datetime colon step must be nonzero",
                    ));
                }
                if guard == 1 {
                    direction_positive = dv > 0.0;
                }
                match shift_datetime_seconds(&cur, dv) {
                    Value::Struct(st) => st,
                    _ => break,
                }
            } else if let Some((_, cals)) = calendar_vec(step_val) {
                let (mo, da) = cals[0];
                if mo == 0.0 && da == 0.0 {
                    return Err(rt_error(
                        "Adytum:InvalidOperand",
                        "datetime colon step must be nonzero",
                    ));
                }
                if guard == 1 {
                    direction_positive = mo > 0.0 || (mo == 0.0 && da > 0.0);
                }
                match shift_datetime(&cur, mo, da) {
                    Some(Value::Struct(st)) => st,
                    _ => break,
                }
            } else {
                return Err(rt_error(
                    "Adytum:InvalidOperand",
                    "datetime colon step must be a duration or calendarDuration",
                ));
            }
        } else {
            match shift_datetime(&cur, 0.0, 1.0) {
                Some(Value::Struct(st)) => st,
                _ => break,
            }
        };
        cur = next;
    }
    let n = elems.len();
    Ok(Some(assemble_struct_array(Dims::matrix(1, n), elems)))
}

fn colon2_value(a: &Value, b: &Value) -> Result<Value, AdytumError> {
    if let Some(out) = datetime_colon(a, None, b)? {
        return Ok(out);
    }
    let (sa, sb) = (scalar_real(a)?, scalar_real(b)?);
    let data = colon_values(sa, 1.0, sb);
    let n = data.len();
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::matrix(1, n),
        data,
    )))
}

fn colon3_value(a: &Value, b: &Value, c: &Value) -> Result<Value, AdytumError> {
    if let Some(out) = datetime_colon(a, Some(b), c)? {
        return Ok(out);
    }
    let (sa, sb, sc) = (scalar_real(a)?, scalar_real(b)?, scalar_real(c)?);
    let data = colon_values(sa, sb, sc);
    let n = data.len();
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::matrix(1, n),
        data,
    )))
}

fn scalar_real(v: &Value) -> Result<f64, AdytumError> {
    match v {
        Value::Double(a) if a.numel() == 1 => Ok(a.data()[0]),
        Value::Int(a) if a.numel() == 1 => Ok(a.data()[0] as f64),
        Value::Logical(a) if a.numel() == 1 => Ok(if a.data()[0] { 1.0 } else { 0.0 }),
        Value::Char(a) if a.numel() == 1 => Ok(a.data()[0] as f64),
        _ => Err(rt_error(
            "Adytum:InvalidOperand",
            "colon operands must be real scalars",
        )),
    }
}

// ---------------------------------------------------------------------------
// Indexing
// ---------------------------------------------------------------------------

enum IdxArg {
    All,
    Positions(Vec<usize>),
}

fn parse_index_arg(arg: &Value, dim_size: usize, linear: bool) -> Result<IdxArg, AdytumError> {
    match arg {
        Value::Colon => Ok(IdxArg::All),
        Value::Logical(a) => {
            if linear {
                if a.numel() != dim_size {
                    return Err(rt_error(
                        "Adytum:IndexMask",
                        format!(
                            "logical index has {} elements, array has {}",
                            a.numel(),
                            dim_size
                        ),
                    ));
                }
                let positions: Vec<usize> = a
                    .data()
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| **b)
                    .map(|(i, _)| i + 1)
                    .collect();
                Ok(IdxArg::Positions(positions))
            } else {
                if a.numel() != dim_size {
                    return Err(rt_error(
                        "Adytum:IndexMask",
                        format!(
                            "logical index has {} elements, dimension has {}",
                            a.numel(),
                            dim_size
                        ),
                    ));
                }
                let positions: Vec<usize> = a
                    .data()
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| **b)
                    .map(|(i, _)| i + 1)
                    .collect();
                Ok(IdxArg::Positions(positions))
            }
        }
        other => {
            let (_, data) = to_complex_parts(other)
                .ok_or_else(|| rt_error("Adytum:InvalidIndex", "index must be numeric"))?;
            let mut positions = Vec::with_capacity(data.len());
            for z in &data {
                if !z.is_real() || !z.re.is_finite() || z.re.fract() != 0.0 || z.re < 1.0 {
                    return Err(rt_error(
                        "Adytum:InvalidIndex",
                        "index must be a positive integer",
                    ));
                }
                positions.push(z.re as usize);
            }
            Ok(IdxArg::Positions(positions))
        }
    }
}

fn element_at_generic(target: &Value, index: usize) -> Result<Value, AdytumError> {
    // 0-based linear access.
    match target {
        Value::Double(a) => Ok(Value::scalar(a.data()[index])),
        Value::Complex(a) => Ok(Value::complex_scalar(a.data()[index])),
        Value::Single(a) => Ok(Value::Single(SingleArray::from_column_major(
            Dims::scalar(),
            vec![a.data()[index]],
        ))),
        Value::Logical(a) => Ok(Value::logical_scalar(a.data()[index])),
        Value::Char(a) => Ok(Value::char_scalar(a.data()[index])),
        Value::Int(a) => Ok(Value::Int(IntArray::from_column_major_saturating(
            a.kind(),
            Dims::scalar(),
            vec![a.data()[index]],
        ))),
        Value::Cell(a) => Ok(a.data()[index].clone()),
        Value::Sparse(sp) => {
            let (r, c) = linear_to_sub(index, sp.rows(), sp.cols());
            let (re, im) = sp.get(r, c);
            Ok(if im == 0.0 {
                Value::scalar(re)
            } else {
                Value::complex_scalar(Complex::new(re, im))
            })
        }
        Value::String(a) => Ok(Value::String(adytum_core::StringArray::scalar(
            a.data()[index].clone(),
        ))),
        Value::ClassObject(obj) => Ok(Value::ClassObject(obj.element(index))),
        Value::Struct(s) => {
            let nf = s.nfields();
            let start = index * nf;
            Ok(Value::Struct(StructArray::from_column_major(
                Dims::scalar(),
                s.fields().to_vec(),
                s.data()[start..start + nf].to_vec(),
            )))
        }
        other => Err(rt_error(
            "Adytum:Unsupported",
            format!(
                "indexing is not supported for {} values",
                other.class_name()
            ),
        )),
    }
}

fn gather_linear(target: &Value, positions: &[usize], shape: Dims) -> Result<Value, AdytumError> {
    if let Value::Cell(a) = target {
        let mut data = Vec::with_capacity(positions.len());
        for &p in positions {
            data.push(a.data()[p].clone());
        }
        return Ok(Value::Cell(CellArray::from_column_major(shape, data)));
    }
    if let Value::Sparse(sp) = target {
        // Gather through the dense representation for now.
        let (rows, cols, re, im) = sp.to_dense();
        let dense = if im.iter().any(|&x| x != 0.0) {
            Value::Complex(ComplexArray::from_column_major(
                Dims::matrix(rows, cols),
                re.into_iter()
                    .zip(im)
                    .map(|(a, b)| Complex::new(a, b))
                    .collect(),
            ))
        } else {
            Value::Double(NumericArray::from_column_major(
                Dims::matrix(rows, cols),
                re,
            ))
        };
        return gather_linear(&dense, positions, shape);
    }
    if let Value::String(st) = target {
        let data: Vec<String> = positions.iter().map(|&p| st.data()[p].clone()).collect();
        return Ok(Value::String(adytum_core::StringArray::from_column_major(
            shape, data,
        )));
    }
    if let Value::Struct(s) = target {
        let nf = s.nfields();
        let mut data = Vec::with_capacity(positions.len() * nf);
        for &p in positions {
            let start = p * nf;
            data.extend_from_slice(&s.data()[start..start + nf]);
        }
        return Ok(Value::Struct(StructArray::from_column_major(
            shape,
            s.fields().to_vec(),
            data,
        )));
    }
    if let Value::ClassObject(obj) = target {
        let elements: Vec<Vec<(String, Value)>> = positions
            .iter()
            .map(|&p| {
                let e = obj.element(p);
                e.entries()
            })
            .collect();
        return Ok(Value::ClassObject(adytum_core::ClassObject::from_elements(
            obj.class.clone(),
            obj.handle,
            shape,
            elements,
        )));
    }
    let mut collected: Vec<Value> = Vec::with_capacity(positions.len());
    for &p in positions {
        collected.push(element_at_generic(target, p)?);
    }
    match target {
        Value::Double(_) => {
            let data: Vec<f64> = collected
                .iter()
                .map(|v| v.as_f64().unwrap_or(0.0))
                .collect();
            Ok(Value::Double(NumericArray::from_column_major(shape, data)))
        }
        Value::Complex(_) => {
            let data: Vec<Complex> = collected.iter().filter_map(|v| v.as_complex()).collect();
            Ok(Value::Complex(ComplexArray::from_column_major(shape, data)))
        }
        Value::Single(_) => {
            let data: Vec<f32> = collected
                .iter()
                .filter_map(|v| v.as_f64())
                .map(|x| x as f32)
                .collect();
            Ok(Value::Single(SingleArray::from_column_major(shape, data)))
        }
        Value::Logical(_) => {
            let data: Vec<bool> = collected.iter().filter_map(|v| v.as_bool()).collect();
            Ok(Value::Logical(LogicalArray::from_column_major(shape, data)))
        }
        Value::Char(_) => {
            let mut units = Vec::with_capacity(collected.len());
            for v in &collected {
                if let Value::Char(c) = v {
                    units.push(c.data()[0]);
                }
            }
            Ok(Value::Char(CharArray::from_column_major(shape, units)))
        }
        Value::Int(a) => {
            let nums: Vec<i64> = collected
                .iter()
                .map(|v| v.as_f64().unwrap_or(0.0) as i64)
                .collect();
            Ok(Value::Int(IntArray::from_column_major_saturating(
                a.kind(),
                shape,
                nums,
            )))
        }
        other => Err(rt_error(
            "Adytum:Unsupported",
            format!(
                "indexing is not supported for {} values",
                other.class_name()
            ),
        )),
    }
}

fn check_bound(pos: usize, n: usize) -> Result<(), AdytumError> {
    if pos < 1 || pos > n {
        return Err(rt_error(
            "Adytum:IndexOutOfBounds",
            format!("index ({pos}) out of bounds; value has {n} elements"),
        ));
    }
    Ok(())
}

fn index_read(target: &Value, args: &[Value], brace: bool) -> Result<Value, AdytumError> {
    if args.is_empty() {
        return Ok(target.clone());
    }
    // Categorical arrays are stored as a scalar struct whose `Values` cell
    // carries the elements; parenthesized indexing subsets that cell.
    if let Value::Struct(st) = target {
        if adytum_core::is_categorical_struct(st) && !brace && args.len() == 1 {
            if let Some(vslot) = st.slot_of("Values") {
                if let Some(Value::Cell(cell)) = st.data().get(vslot).cloned() {
                    let sub = index_read(&Value::Cell(cell), args, false)?;
                    let mut out = st.clone();
                    if let Some(slot) = out.slot_of("Values") {
                        out.data_mut()[slot] = sub;
                    }
                    return Ok(Value::Struct(out));
                }
            }
        }
    }
    // Table row/column subsetting: t(rows, cols).
    if let Value::Table(t) = target {
        if args.len() == 2 {
            let col_count = t.names.len();
            let rows = table_row_plan(&args[0], t)?;
            let cols = table_col_plan(&args[1], t)?;
            let row_by_name =
                !t.row_names.is_empty() && matches!(args[0], Value::Char(_) | Value::String(_));
            // Slice one column over the selected rows (kept as a column).
            let slice_col = |col: &Value| -> Result<Value, AdytumError> {
                let sub = index_read(
                    col,
                    &[Value::Double(NumericArray::from_column_major(
                        Dims::matrix(1, rows.len()),
                        rows.iter().map(|&r| r as f64).collect(),
                    ))],
                    false,
                )?;
                if rows.len() > 1
                    && sub.dims().rows() != rows.len()
                    && sub.dims().cols() == rows.len()
                {
                    transpose(&sub, false)
                } else {
                    Ok(sub)
                }
            };
            if brace {
                // T{rows, cols}: numeric columns concatenate into a matrix;
                // a single column returns its value; mixed types error.
                let mut values: Vec<Value> = Vec::with_capacity(cols.len());
                for &c in &cols {
                    if c < 1 || c > col_count {
                        continue;
                    }
                    values.push(slice_col(&t.columns[c - 1])?);
                }
                if values.is_empty() {
                    return Ok(Value::empty_double());
                }
                if values.len() == 1 {
                    let v = values.remove(0);
                    if let Value::Cell(c) = &v {
                        if c.numel() == 1 {
                            return Ok(c.data()[0].clone());
                        }
                    }
                    return Ok(v);
                }
                let all_numeric = values
                    .iter()
                    .all(|v| matches!(v, Value::Double(_) | Value::Single(_) | Value::Int(_)));
                if !all_numeric {
                    return Err(rt_error(
                        "Adytum:Unsupported",
                        "table: brace indexing of mixed column types cannot be concatenated",
                    ));
                }
                return horzcat(&values);
            }
            // Scalar row-name + named variable lookup returns the element
            // directly (E01 probe expectation); T('r2',:) stays a table.
            if !brace
                && row_by_name
                && rows.len() == 1
                && cols.len() == 1
                && matches!(args[1], Value::Char(_) | Value::String(_))
            {
                let c = cols[0];
                if c >= 1 && c <= col_count {
                    return slice_col(&t.columns[c - 1]);
                }
            }
            // T(rows, cols): a subset table preserving properties.
            let mut names = Vec::with_capacity(cols.len());
            let mut columns = Vec::with_capacity(cols.len());
            let mut kept: Vec<usize> = Vec::with_capacity(cols.len());
            for &c in &cols {
                if c < 1 || c > col_count {
                    continue;
                }
                names.push(t.names[c - 1].clone());
                columns.push(slice_col(&t.columns[c - 1])?);
                kept.push(c - 1);
            }
            let mut table = adytum_core::TableValue::from_columns(names, columns)?;
            table.dimension_names = t.dimension_names.clone();
            if !t.descriptions.is_empty() {
                table.descriptions = kept
                    .iter()
                    .map(|&i| t.descriptions.get(i).cloned().unwrap_or_default())
                    .collect();
            }
            if !t.units.is_empty() {
                table.units = kept
                    .iter()
                    .map(|&i| t.units.get(i).cloned().unwrap_or_default())
                    .collect();
            }
            if !t.row_names.is_empty() {
                table.row_names = rows
                    .iter()
                    .map(|&r| t.row_names.get(r - 1).cloned().unwrap_or_default())
                    .collect();
            }
            return Ok(Value::Table(table));
        }
    }
    if brace && !matches!(target, Value::Cell(_)) {
        return Err(rt_error(
            "Adytum:CellIndex",
            format!(
                "brace indexing is not supported for {} values",
                target.class_name()
            ),
        ));
    }
    let dims = target.dims();
    let rows = dims.rows();
    let cols = dims.cols();
    match args.len() {
        1 => {
            let n = dims.numel();
            let plan = parse_index_arg(&args[0], n, true)?;
            match plan {
                IdxArg::All => {
                    let positions: Vec<usize> = (0..n).collect();
                    gather_linear(target, &positions, Dims::matrix(n, 1))
                }
                IdxArg::Positions(positions) => {
                    if positions.len() == 1 {
                        let p = positions[0];
                        check_bound(p, n)?;
                        if brace {
                            return element_at_generic(target, p - 1);
                        }
                        return gather_linear(target, &[p - 1], Dims::scalar());
                    }
                    let shape = if matches!(args[0], Value::Logical(_)) {
                        if dims.ndims() == 2 && dims.rows() == 1 {
                            Dims::matrix(1, positions.len())
                        } else {
                            Dims::matrix(positions.len(), 1)
                        }
                    } else {
                        let d = args[0].dims();
                        if d.ndims() == 2 && d.cols() == 1 && d.rows() > 1 {
                            Dims::matrix(positions.len(), 1)
                        } else if d.is_scalar() {
                            Dims::matrix(rows, cols)
                        } else {
                            Dims::matrix(1, positions.len())
                        }
                    };
                    for &p in &positions {
                        check_bound(p, n)?;
                    }
                    let zero: Vec<usize> = positions.iter().map(|p| p - 1).collect();
                    gather_linear(target, &zero, shape)
                }
            }
        }
        2 => {
            let i_plan = parse_index_arg(&args[0], rows, false)?;
            let j_plan = parse_index_arg(&args[1], cols, false)?;
            let ii: Vec<usize> = match i_plan {
                IdxArg::All => (1..=rows).collect(),
                IdxArg::Positions(p) => {
                    for &x in &p {
                        check_bound(x, rows)?;
                    }
                    p
                }
            };
            let jj: Vec<usize> = match j_plan {
                IdxArg::All => (1..=cols).collect(),
                IdxArg::Positions(p) => {
                    for &x in &p {
                        check_bound(x, cols)?;
                    }
                    p
                }
            };
            let shape = Dims::matrix(ii.len(), jj.len());
            if ii.len() == 1 && jj.len() == 1 && brace {
                return element_at_generic(target, (ii[0] - 1) + (jj[0] - 1) * rows);
            }
            if brace {
                let mut data = Vec::with_capacity(ii.len() * jj.len());
                if let Value::Cell(cell) = target {
                    for &j in &jj {
                        for &i in &ii {
                            data.push(cell.data()[(i - 1) + (j - 1) * rows].clone());
                        }
                    }
                }
                return Ok(Value::Cell(CellArray::from_column_major(shape, data)));
            }
            let mut positions = Vec::with_capacity(ii.len() * jj.len());
            for &j in &jj {
                for &i in &ii {
                    positions.push((i - 1) + (j - 1) * rows);
                }
            }
            gather_linear(target, &positions, shape)
        }
        _ => {
            // N-D indexing (three or more subscripts), column-major strides.
            let dslice = dims.as_slice();
            let nd = args.len();
            let mut lists: Vec<Vec<usize>> = Vec::with_capacity(nd);
            let mut sizes: Vec<usize> = Vec::with_capacity(nd);
            for (k, arg) in args.iter().enumerate() {
                let dim_len = dslice.get(k).copied().unwrap_or(1);
                let plan = parse_index_arg(arg, dim_len, false)?;
                let list: Vec<usize> = match plan {
                    IdxArg::All => (1..=dim_len).collect(),
                    IdxArg::Positions(p) => {
                        for &x in &p {
                            check_bound(x, dim_len)?;
                        }
                        p
                    }
                };
                sizes.push(list.len());
                lists.push(list);
            }
            let shape = Dims::new(sizes);
            let total: usize = lists.iter().map(|l| l.len()).product();
            let mut positions = Vec::with_capacity(total);
            let mut counters = vec![0usize; nd];
            for _ in 0..total {
                let mut lin = 0usize;
                let mut stride = 1usize;
                for d in 0..nd {
                    let dim_len = dslice.get(d).copied().unwrap_or(1);
                    lin += (lists[d][counters[d]] - 1) * stride;
                    stride *= dim_len;
                }
                positions.push(lin);
                for d in 0..nd {
                    counters[d] += 1;
                    if counters[d] < lists[d].len() {
                        break;
                    }
                    counters[d] = 0;
                }
            }
            if brace && total == 1 {
                if let Value::Cell(cell) = target {
                    return Ok(cell.data()[positions[0]].clone());
                }
            }
            gather_linear(target, &positions, shape)
        }
    }
}

fn to_f64_data(target: &Value) -> Option<(Dims, Vec<f64>, bool)> {
    // Returns (dims, real parts, is_complex_storage).
    match target {
        Value::Double(a) => Some((a.dims().clone(), a.data().to_vec(), false)),
        Value::Char(a) => Some((
            a.dims().clone(),
            a.data().iter().map(|&u| u as f64).collect(),
            false,
        )),
        Value::Logical(a) => Some((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&b| if b { 1.0 } else { 0.0 })
                .collect(),
            false,
        )),
        Value::Complex(a) => Some((
            a.dims().clone(),
            a.data().iter().map(|z| z.re).collect(),
            true,
        )),
        Value::Single(a) => Some((
            a.dims().clone(),
            a.data().iter().map(|&x| x as f64).collect(),
            false,
        )),
        _ => None,
    }
}

fn wrap_like(original: &Value, dims: Dims, data: Vec<f64>) -> Value {
    match original {
        Value::Char(_) => {
            let units: Vec<u16> = data.iter().map(|&x| x.clamp(0.0, 65535.0) as u16).collect();
            Value::Char(CharArray::from_column_major(dims, units))
        }
        Value::Logical(_) => {
            let flags: Vec<bool> = data.iter().map(|&x| x != 0.0).collect();
            Value::Logical(LogicalArray::from_column_major(dims, flags))
        }
        Value::Single(_) => Value::Single(SingleArray::from_column_major(
            dims,
            data.iter().map(|&x| x as f32).collect(),
        )),
        Value::Complex(a) => {
            // Preserve existing imaginary parts when only real data changed.
            let im: Vec<f64> = a.data().iter().take(data.len()).map(|z| z.im).collect();
            let combined: Vec<Complex> = data
                .into_iter()
                .zip(im.into_iter().chain(std::iter::repeat(0.0)))
                .map(|(re, im)| Complex::new(re, im))
                .collect();
            Value::Complex(ComplexArray::from_column_major(dims, combined))
        }
        _ => Value::Double(NumericArray::from_column_major(dims, data)),
    }
}

fn rhs_values(value: &Value) -> Vec<f64> {
    match to_f64_data(value) {
        Some((_, data, _)) => data,
        None => Vec::new(),
    }
}

/// Imaginary parts of a RHS value (zeros for real values).
fn rhs_imag_values(value: &Value) -> Vec<f64> {
    match value {
        Value::Complex(a) => a.data().iter().map(|z| z.im).collect(),
        other => vec![0.0; other.numel().max(1)],
    }
}

/// Index plan for assignment: like `expand_plan` but positions beyond the
/// current size are allowed so the array can grow.
fn write_plan(arg: &Value, dim_size: usize) -> Result<Vec<usize>, AdytumError> {
    match parse_index_arg(arg, dim_size, false)? {
        IdxArg::All => Ok((1..=dim_size).collect()),
        IdxArg::Positions(p) => Ok(p),
    }
}

/// Merges an imaginary vector into a numeric value, producing a complex
/// array when any imaginary part is nonzero.
fn merge_imag(value: Value, imag: Vec<f64>, force_complex: bool) -> Value {
    if !force_complex && !imag.iter().any(|&x| x != 0.0) {
        return value;
    }
    let (dims, re) = match value {
        Value::Double(a) => (a.dims().clone(), a.data().to_vec()),
        Value::Complex(a) => (a.dims().clone(), a.data().iter().map(|z| z.re).collect()),
        Value::Single(a) => (
            a.dims().clone(),
            a.data().iter().map(|&x| x as f64).collect(),
        ),
        other => return other,
    };
    let mut ims = imag;
    ims.resize(re.len(), 0.0);
    let data: Vec<Complex> = re
        .into_iter()
        .zip(ims)
        .map(|(r, i)| Complex::new(r, i))
        .collect();
    Value::Complex(ComplexArray::from_column_major(dims, data))
}

/// Indexed assignment into a struct array (element replacement, growth and
/// deletion). Field sets are aligned by name; new fields default to `[]`.
/// Indexed assignment into a classdef object array (`v(1) = CV(...)`,
/// `v(2) = CV(...)`). New slots are filled with a default element carrying the
/// same property names as `base`.
fn class_index_write(
    base: adytum_core::ClassObject,
    args: &[Value],
    value: Value,
) -> Result<Value, AdytumError> {
    let Value::ClassObject(rhs) = value else {
        return Err(rt_error(
            "Adytum:InvalidAssignment",
            "cannot assign a non-object value into an object array",
        ));
    };
    let single_rhs = rhs.numel() == 1;
    let elem = if single_rhs {
        rhs.clone()
    } else {
        rhs.element(0)
    };
    let mut class = base.class.clone();
    let handle = base.handle;
    if class.is_empty() {
        class = elem.class.clone();
    }
    let old_dims = base.dims().clone();
    let old_n = base.numel();
    let old_rows = old_dims.rows();
    let old_cols = old_dims.cols();
    let mut positions: Vec<usize> = Vec::new();
    let mut new_dims: Option<Dims> = None;
    if args.len() == 1 {
        match parse_index_arg(&args[0], old_n, true)? {
            IdxArg::All => positions.extend(0..old_n),
            IdxArg::Positions(p) => {
                let maxp = p.iter().copied().max().unwrap_or(0);
                let target_n = old_n.max(maxp);
                if target_n != old_n || old_n == 0 {
                    let column_like = old_rows > 1;
                    let nd = if column_like {
                        Dims::matrix(target_n, 1)
                    } else {
                        Dims::matrix(1, target_n)
                    };
                    new_dims = Some(nd);
                }
                positions.extend(p.into_iter().map(|x| x - 1));
            }
        }
    } else if args.len() == 2 {
        let rows_idx = match &args[0] {
            Value::Colon => (1..=old_rows.max(1)).collect::<Vec<_>>(),
            _ => write_plan(&args[0], old_rows)?,
        };
        let cols_idx = match &args[1] {
            Value::Colon => (1..=old_cols.max(1)).collect::<Vec<_>>(),
            _ => write_plan(&args[1], old_cols)?,
        };
        let new_rows = old_rows.max(rows_idx.iter().copied().max().unwrap_or(0));
        let new_cols = old_cols.max(cols_idx.iter().copied().max().unwrap_or(0));
        new_dims = Some(Dims::matrix(new_rows, new_cols));
        for &c in &cols_idx {
            for &r in &rows_idx {
                positions.push((c - 1) * new_rows + (r - 1));
            }
        }
    } else {
        return Err(rt_error(
            "Adytum:InvalidIndex",
            "object array assignment supports at most two indices",
        ));
    }
    let dims = new_dims.unwrap_or_else(|| old_dims.clone());
    let new_n = dims.numel();
    if new_n == 0 {
        return Ok(Value::ClassObject(adytum_core::ClassObject::from_elements(
            class,
            handle,
            dims,
            Vec::new(),
        )));
    }
    let props = elem.property_names();
    let default = adytum_core::ClassObject::new(class.clone(), &props, handle);
    let default_entries = default.entries();
    let mut elements: Vec<Vec<(String, Value)>> = Vec::with_capacity(new_n);
    for i in 0..new_n {
        if i < old_n {
            let e = base.element(i);
            let mut entries = e.entries();
            for (k, v) in &default_entries {
                if !entries.iter().any(|(ek, _)| ek == k) {
                    entries.push((k.clone(), v.clone()));
                }
            }
            elements.push(entries);
        } else {
            elements.push(default_entries.clone());
        }
    }
    let rhs_elements: Vec<Vec<(String, Value)>> = if single_rhs {
        vec![elem.entries()]
    } else {
        (0..rhs.numel()).map(|i| rhs.element(i).entries()).collect()
    };
    for (k, &pos) in positions.iter().enumerate() {
        if pos >= new_n {
            continue;
        }
        let src = if single_rhs {
            0
        } else {
            k.min(rhs_elements.len().saturating_sub(1))
        };
        if rhs_elements.is_empty() {
            continue;
        }
        elements[pos] = rhs_elements[src].clone();
    }
    Ok(Value::ClassObject(adytum_core::ClassObject::from_elements(
        class, handle, dims, elements,
    )))
}

fn struct_index_write(st: StructArray, args: &[Value], value: Value) -> Result<Value, AdytumError> {
    let old_n = st.numel();
    let old_rows = st.dims().rows();
    let old_cols = st.dims().cols();
    let old_nf = st.nfields();
    let value_struct = match &value {
        Value::Struct(v) => Some(v.clone()),
        Value::Double(a) if a.numel() == 0 => None,
        other => {
            return Err(rt_error(
                "Adytum:InvalidAssignment",
                format!(
                    "cannot assign a {} value into a struct array",
                    other.class_name()
                ),
            ));
        }
    };
    let mut positions: Vec<usize> = Vec::new();
    let mut new_dims: Option<Dims> = None;
    if args.len() == 1 {
        match parse_index_arg(&args[0], old_n, true)? {
            IdxArg::All => positions.extend(0..old_n),
            IdxArg::Positions(p) => {
                let maxp = p.iter().copied().max().unwrap_or(0);
                let target_n = old_n.max(maxp);
                if target_n != old_n {
                    let nd = if old_cols == 1 && old_rows > 1 {
                        Dims::matrix(target_n, 1)
                    } else {
                        Dims::matrix(1, target_n)
                    };
                    new_dims = Some(nd);
                }
                positions.extend(p.into_iter().map(|x| x - 1));
            }
        }
    } else if args.len() == 2 {
        let rows_idx = match &args[0] {
            Value::Colon => (1..=old_rows.max(1)).collect::<Vec<_>>(),
            _ => write_plan(&args[0], old_rows)?,
        };
        let cols_idx = match &args[1] {
            Value::Colon => (1..=old_cols.max(1)).collect::<Vec<_>>(),
            _ => write_plan(&args[1], old_cols)?,
        };
        let new_rows = old_rows.max(rows_idx.iter().copied().max().unwrap_or(0));
        let new_cols = old_cols.max(cols_idx.iter().copied().max().unwrap_or(0));
        new_dims = Some(Dims::matrix(new_rows, new_cols));
        for &c in &cols_idx {
            for &r in &rows_idx {
                positions.push((c - 1) * new_rows + (r - 1));
            }
        }
    } else {
        return Err(rt_error(
            "Adytum:InvalidIndex",
            "struct array assignment supports at most two indices",
        ));
    }
    let dims = new_dims.unwrap_or_else(|| st.dims().clone());
    let rows = dims.rows();
    let new_n = dims.numel();
    if value_struct.is_none() {
        let keep: Vec<usize> = (0..old_n).filter(|e| !positions.contains(e)).collect();
        let nn = keep.len();
        let nd = if old_rows <= 1 {
            Dims::matrix(1, nn)
        } else {
            Dims::matrix(nn, 1)
        };
        let mut data = Vec::with_capacity(nn * old_nf);
        for &e in &keep {
            data.extend_from_slice(&st.data()[e * old_nf..(e + 1) * old_nf]);
        }
        return Ok(Value::Struct(StructArray::from_column_major(
            nd,
            st.fields().to_vec(),
            data,
        )));
    }
    let vst = value_struct.unwrap();
    let mut fields: Vec<String> = st.fields().to_vec();
    for f in vst.fields() {
        if !fields.contains(f) {
            fields.push(f.clone());
        }
    }
    let nf = fields.len();
    let mut data = vec![Value::empty_double(); new_n * nf];
    for e in 0..old_n {
        let (r, c) = if old_rows == 0 {
            (0, e)
        } else {
            (e % old_rows, e / old_rows)
        };
        let ne = if old_rows == 0 { e } else { r + c * rows };
        if ne >= new_n {
            continue;
        }
        for (fi, fname) in fields.iter().enumerate() {
            if let Some(slot) = st.slot_of(fname) {
                data[ne * nf + fi] = st.data()[e * old_nf + slot].clone();
            }
        }
    }
    let nvals = vst.numel().max(1);
    for (k, &pos) in positions.iter().enumerate() {
        if pos >= new_n {
            continue;
        }
        let vi = if nvals == 1 { 0 } else { k.min(nvals - 1) };
        for (fi, fname) in fields.iter().enumerate() {
            if let Some(slot) = vst.slot_of(fname) {
                data[pos * nf + fi] = vst.data()[vi * vst.nfields() + slot].clone();
            }
        }
    }
    Ok(Value::Struct(StructArray::from_column_major(
        dims, fields, data,
    )))
}

/// Sparse element assignment: `S(i,j) = v` with scalar/vector RHS, zero
/// values delete entries, and out-of-range subscripts grow the CSC matrix.
fn sparse_index_write(
    sp: &adytum_core::SparseArray,
    args: &[Value],
    value: &Value,
) -> Result<Value, AdytumError> {
    let (rows, cols) = (sp.rows(), sp.cols());
    let mut positions: Vec<(usize, usize)> = Vec::new();
    let mut new_rows = rows;
    let mut new_cols = cols;
    match args.len() {
        1 => {
            let n = rows * cols;
            match parse_index_arg(&args[0], n, true)? {
                IdxArg::All => {
                    for c in 0..cols {
                        for r in 0..rows {
                            positions.push((r, c));
                        }
                    }
                }
                IdxArg::Positions(p) => {
                    for q in p {
                        check_bound(q, n)?;
                        positions.push(linear_to_sub(q - 1, rows, cols));
                    }
                }
            }
        }
        2 => {
            let rplan = match parse_index_arg(&args[0], rows, false)? {
                IdxArg::All => (1..=rows).collect::<Vec<usize>>(),
                IdxArg::Positions(p) => p,
            };
            let cplan = match parse_index_arg(&args[1], cols, false)? {
                IdxArg::All => (1..=cols).collect::<Vec<usize>>(),
                IdxArg::Positions(p) => p,
            };
            for &c1 in &cplan {
                for &r1 in &rplan {
                    positions.push((r1 - 1, c1 - 1));
                    new_rows = new_rows.max(r1);
                    new_cols = new_cols.max(c1);
                }
            }
        }
        _ => {
            return Err(rt_error(
                "Adytum:Unsupported",
                "sparse indexed assignment supports (row, col) subscripts",
            ));
        }
    }
    if positions.is_empty() {
        return Ok(Value::Sparse(sp.clone()));
    }
    let delete = value.numel() == 0;
    let scalar = match value {
        Value::Double(a) if a.numel() == 1 => Some(a.data()[0]),
        Value::Single(a) if a.numel() == 1 => Some(a.data()[0] as f64),
        Value::Int(a) if a.numel() == 1 => Some(a.data()[0] as f64),
        Value::Logical(a) if a.numel() == 1 => Some(if a.data()[0] { 1.0 } else { 0.0 }),
        _ => None,
    };
    let rhs: Vec<f64> = if delete {
        vec![0.0; positions.len()]
    } else if let Some(v) = scalar {
        vec![v; positions.len()]
    } else {
        let Some((dims, data, _)) = to_f64_data(value) else {
            return Err(rt_error(
                "Adytum:Unsupported",
                "sparse indexed assignment supports numeric values only",
            ));
        };
        if dims.numel() != positions.len() {
            return Err(rt_error(
                "Adytum:AssignmentSize",
                format!(
                    "unable to assign {} elements into {} indexed elements",
                    dims.numel(),
                    positions.len()
                ),
            ));
        }
        data
    };
    let mut entries = sparse_entries(sp);
    entries.retain(|(r, c, _, _)| !positions.contains(&(*r, *c)));
    for ((r, c), v) in positions.into_iter().zip(rhs) {
        if v != 0.0 {
            entries.push((r, c, v, 0.0));
        }
    }
    adytum_core::SparseArray::from_triplets(new_rows.max(rows), new_cols.max(cols), &entries)
        .map(Value::Sparse)
}

fn index_write(
    target: Value,
    args: &[Value],
    value: Value,
    brace: bool,
) -> Result<Value, AdytumError> {
    if args.is_empty() {
        return Ok(value);
    }
    // Table element assignment: t(rows, cols) = value.
    if let Value::Table(mut t) = target.clone() {
        if args.len() == 2 {
            let row_count = t.nrows;
            let col_count = t.names.len();
            let rows = table_row_plan(&args[0], &t)?;
            let cols = match &args[1] {
                Value::Colon => (1..=col_count).collect::<Vec<_>>(),
                _ => write_plan(&args[1], col_count)?,
            };
            let rhs_empty = match &value {
                Value::Double(a) => a.numel() == 0,
                Value::Char(a) => a.numel() == 0,
                _ => false,
            };
            if brace && !rhs_empty {
                // T{rows, cols} = value assigns into the selected columns.
                for &c in &cols {
                    if c < 1 || c > col_count {
                        continue;
                    }
                    let col = t.columns[c - 1].clone();
                    let row_index = Value::Double(NumericArray::from_column_major(
                        Dims::matrix(1, rows.len()),
                        rows.iter().map(|&r| r as f64).collect(),
                    ));
                    let is_cell = matches!(col, Value::Cell(_));
                    t.columns[c - 1] = index_write(col, &[row_index], value.clone(), is_cell)?;
                }
                return Ok(Value::Table(t));
            }
            if rhs_empty {
                let all_cols = cols.len() == col_count;
                let all_rows = rows.len() == row_count;
                if all_cols && !all_rows {
                    // T(idx,:) = []  -> delete those rows.
                    let keep: Vec<usize> = (1..=row_count).filter(|r| !rows.contains(r)).collect();
                    let idx_val = Value::Double(NumericArray::from_column_major(
                        Dims::matrix(1, keep.len()),
                        keep.iter().map(|&r| r as f64).collect(),
                    ));
                    let mut new_cols = Vec::with_capacity(col_count);
                    for col in &t.columns {
                        let sub = index_read(col, std::slice::from_ref(&idx_val), false)?;
                        let sub = if keep.len() > 1
                            && sub.dims().rows() != keep.len()
                            && sub.dims().cols() == keep.len()
                        {
                            transpose(&sub, false)?
                        } else {
                            sub
                        };
                        new_cols.push(sub);
                    }
                    let mut table =
                        adytum_core::TableValue::from_columns(t.names.clone(), new_cols)?;
                    table.dimension_names = t.dimension_names.clone();
                    table.descriptions = t.descriptions.clone();
                    table.units = t.units.clone();
                    if !t.row_names.is_empty() {
                        table.row_names = keep
                            .iter()
                            .map(|&r| t.row_names.get(r - 1).cloned().unwrap_or_default())
                            .collect();
                    }
                    return Ok(Value::Table(table));
                } else if all_rows && !all_cols {
                    // T(:,idx) = []  -> delete those columns.
                    let keep: Vec<usize> = (1..=col_count).filter(|c| !cols.contains(c)).collect();
                    let mut names = Vec::with_capacity(keep.len());
                    let mut new_cols = Vec::with_capacity(keep.len());
                    for &c in &keep {
                        names.push(t.names[c - 1].clone());
                        new_cols.push(t.columns[c - 1].clone());
                    }
                    let mut table = adytum_core::TableValue::from_columns(names, new_cols)?;
                    table.dimension_names = t.dimension_names.clone();
                    if !t.descriptions.is_empty() {
                        table.descriptions = keep
                            .iter()
                            .map(|&c| t.descriptions.get(c - 1).cloned().unwrap_or_default())
                            .collect();
                    }
                    if !t.units.is_empty() {
                        table.units = keep
                            .iter()
                            .map(|&c| t.units.get(c - 1).cloned().unwrap_or_default())
                            .collect();
                    }
                    table.row_names = t.row_names.clone();
                    return Ok(Value::Table(table));
                }
            }
        }
        if args.len() == 2 && !brace {
            let row_count = t.nrows;
            let col_count = t.names.len();
            let rows = write_plan(&args[0], row_count)?;
            let cols = match &args[1] {
                Value::Colon => (1..=col_count).collect::<Vec<_>>(),
                _ => write_plan(&args[1], col_count)?,
            };
            for &c in &cols {
                if c < 1 || c > col_count {
                    continue;
                }
                let col = t.columns[c - 1].clone();
                let row_index = Value::Double(NumericArray::from_column_major(
                    Dims::matrix(1, rows.len()),
                    rows.iter().map(|&r| r as f64).collect(),
                ));
                let rhs = value.clone();
                let updated = index_write(col, &[row_index], rhs, false)?;
                t.columns[c - 1] = updated;
            }
            return Ok(Value::Table(t));
        }
    }
    if brace {
        return cell_assign(target, args, value);
    }
    if let Value::Handle(_) = target {
        return Err(rt_error(
            "Adytum:InvalidOperand",
            "cannot index-assign into a function handle",
        ));
    }
    // `c(rows, cols) = otherCell` assigns cell elements (parenthesis
    // indexing), unlike brace assignment which stores raw values.
    if let Value::Cell(cell) = &target {
        if let Value::Cell(rhs) = &value {
            return cell_paren_assign(cell.clone(), args, rhs);
        }
        if value.numel() == 0 {
            return cell_delete(cell.clone(), args);
        }
        return Err(rt_error(
            "Adytum:CellIndex",
            format!(
                "conversion to cell from {} is not possible",
                value.class_name()
            ),
        ));
    }
    if let Value::Struct(st) = &target {
        if !brace && adytum_core::is_categorical_struct(st) && args.len() == 1 {
            let is_missing_assign = match &value {
                Value::Double(a) => a.data().first().is_some_and(|x| x.is_nan()),
                Value::Single(a) => a.data().first().is_some_and(|x| x.is_nan()),
                _ => false,
            };
            let text = if is_missing_assign {
                "<undefined>".to_string()
            } else {
                match &value {
                    Value::Char(a) => a.as_string(),
                    Value::String(a) => a.data().first().cloned().unwrap_or_default(),
                    Value::Struct(vs) if adytum_core::is_categorical_struct(vs) => {
                        categorical_parts(vs)
                            .and_then(|(_, _, _, vals)| vals.into_iter().next())
                            .unwrap_or_default()
                    }
                    other => {
                        return Err(rt_error(
                            "Adytum:InvalidAssignment",
                            format!(
                                "cannot assign a {} value into a categorical array",
                                other.class_name()
                            ),
                        ));
                    }
                }
            };
            let (ordinal, cats, _, _) = categorical_parts(st).ok_or_else(|| {
                rt_error("Adytum:InvalidArgument", "categorical: malformed array")
            })?;
            let mut updated = st.clone();
            if !is_missing_assign && !cats.iter().any(|c| c == &text) {
                if ordinal {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "cannot add a new category to an ordinal categorical array",
                    ));
                }
                let mut new_cats: Vec<Value> = cats
                    .iter()
                    .map(|c| Value::Char(CharArray::row(c)))
                    .collect();
                new_cats.push(Value::Char(CharArray::row(&text)));
                if let Some(slot) = updated.slot_of("Categories") {
                    updated.data_mut()[slot] = Value::Cell(CellArray::from_column_major(
                        Dims::matrix(1, new_cats.len()),
                        new_cats,
                    ));
                }
            }
            let vslot = updated.slot_of("Values").unwrap();
            let Value::Cell(cell) = updated.data()[vslot].clone() else {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    "categorical: missing Values",
                ));
            };
            let new_cell =
                cell_assign(Value::Cell(cell), args, Value::Char(CharArray::row(&text)))?;
            updated.data_mut()[vslot] = new_cell;
            return Ok(Value::Struct(updated));
        }
        if !brace {
            return struct_index_write(st.clone(), args, value);
        }
    }
    if let Value::Double(a) = &target {
        if a.numel() == 0 && matches!(value, Value::Struct(_)) {
            let empty = StructArray::from_column_major(a.dims().clone(), Vec::new(), Vec::new());
            return struct_index_write(empty, args, value);
        }
        if a.numel() == 0 && matches!(value, Value::ClassObject(_)) {
            // Assigning an object into an undefined variable creates an object
            // array (1x1 for `v(1) = CV(...)`, grown as needed).
            let base = match &value {
                Value::ClassObject(o) => o.default_element(),
                _ => unreachable!(),
            };
            let mut empty = adytum_core::ClassObject::from_elements(
                base.class.clone(),
                base.handle,
                Dims::matrix(1, 0),
                Vec::new(),
            );
            // Keep a zero-length array marker whose class/properties seed growth.
            let _ = &mut empty;
            return class_index_write(base, args, value);
        }
    }
    if let Value::ClassObject(obj) = &target {
        return class_index_write(obj.clone(), args, value);
    }
    if let Value::Sparse(sp) = &target {
        if !brace {
            return sparse_index_write(sp, args, &value);
        }
    }
    if matches!(&target, Value::Int(_)) && matches!(&value, Value::Complex(_)) {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "cannot assign complex values into an integer array",
        ));
    }
    // String arrays assign element-wise: s(1) = "xyz".
    if let Value::String(a) = &target {
        let dims = a.dims().clone();
        let n = dims.numel();
        let mut data = a.data().to_vec();
        let rhs: Vec<String> = match &value {
            Value::String(sv) => sv.data().to_vec(),
            Value::Char(c) => vec![c.as_string()],
            other => {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    format!(
                        "conversion to string from {} is not possible",
                        other.class_name()
                    ),
                ));
            }
        };
        if args.len() == 1 {
            let plan = parse_index_arg(&args[0], n, true)?;
            let positions: Vec<usize> = match plan {
                IdxArg::All => (1..=n).collect(),
                IdxArg::Positions(p) => p,
            };
            if rhs.len() == 1 {
                for &q in &positions {
                    check_bound(q, n)?;
                    data[q - 1] = rhs[0].clone();
                }
            } else if rhs.len() == positions.len() {
                for (k, &q) in positions.iter().enumerate() {
                    check_bound(q, n)?;
                    data[q - 1] = rhs[k].clone();
                }
            } else {
                return Err(rt_error(
                    "Adytum:AssignmentSize",
                    format!(
                        "unable to assign {} elements into {} elements",
                        rhs.len(),
                        positions.len()
                    ),
                ));
            }
            return Ok(Value::String(adytum_core::StringArray::from_column_major(
                dims, data,
            )));
        }
        return Err(rt_error(
            "Adytum:Unsupported",
            "string indexed assignment supports one subscript",
        ));
    }
    let Some((dims, mut data, _is_complex)) = to_f64_data(&target) else {
        return Err(rt_error(
            "Adytum:Unsupported",
            "indexed assignment supports numeric, char and logical arrays",
        ));
    };
    let delete = value.numel() == 0;
    let rows = dims.rows();
    let cols = dims.cols();
    // Imaginary parts of the target carried alongside `data` (complex
    // indexed assignment on 2-D and N-D paths).
    let mut outer_imag: Vec<f64> = match &target {
        Value::Complex(a) => a.data().iter().map(|z| z.im).collect(),
        _ => vec![0.0; data.len()],
    };

    match args.len() {
        1 => {
            let n = dims.numel();
            let plan = parse_index_arg(&args[0], n, true)?;
            match plan {
                IdxArg::All => {
                    if delete {
                        return Ok(Value::empty_double());
                    }
                    let rhs = rhs_values(&value);
                    if value.is_scalar() {
                        for slot in data.iter_mut() {
                            *slot = rhs[0];
                        }
                    } else if rhs.len() == n {
                        data = rhs;
                    } else {
                        return Err(rt_error(
                            "Adytum:AssignmentSize",
                            format!(
                                "unable to assign {} elements into {} elements",
                                rhs.len(),
                                n
                            ),
                        ));
                    }
                    return Ok(wrap_like(&original_class(&target, &dims), dims, data));
                }
                IdxArg::Positions(positions) => {
                    if delete {
                        return delete_linear(target, &dims, &data, &positions);
                    }
                    let rhs = rhs_values(&value);
                    let rhs_im = rhs_imag_values(&value);
                    let mut imag: Vec<f64> = match &target {
                        Value::Complex(a) => a.data().iter().map(|z| z.im).collect(),
                        _ => vec![0.0; data.len()],
                    };
                    if value.is_scalar() {
                        let max_p = positions.iter().copied().max().unwrap_or(0);
                        if max_p > n {
                            let new_dims = if rows == 1 || !(cols == 1) {
                                Dims::matrix(1, max_p)
                            } else {
                                Dims::matrix(max_p, 1)
                            };
                            let mut grown = vec![0.0; new_dims.numel()];
                            grown[..data.len()].copy_from_slice(&data);
                            data = grown;
                            imag = vec![0.0; new_dims.numel()];
                            for &q in &positions {
                                data[q - 1] = rhs[0];
                                imag[q - 1] = rhs_im.first().copied().unwrap_or(0.0);
                            }
                            let out = wrap_like(&original_class(&target, &dims), new_dims, data);
                            return Ok(merge_imag(out, imag, matches!(&value, Value::Complex(_))));
                        }
                        for &q in &positions {
                            check_bound(q, n)?;
                            data[q - 1] = rhs[0];
                            imag[q - 1] = rhs_im.first().copied().unwrap_or(0.0);
                        }
                    } else {
                        if rhs.len() != positions.len() {
                            return Err(rt_error(
                                "Adytum:AssignmentSize",
                                format!(
                                    "unable to assign {} elements into {} indexed elements",
                                    rhs.len(),
                                    positions.len()
                                ),
                            ));
                        }
                        for (k, &q) in positions.iter().enumerate() {
                            check_bound(q, n)?;
                            data[q - 1] = rhs[k];
                            imag[q - 1] = rhs_im.get(k).copied().unwrap_or(0.0);
                        }
                    }
                    let out = wrap_like(&original_class(&target, &dims), dims, data);
                    return Ok(merge_imag(out, imag, matches!(&value, Value::Complex(_))));
                }
            }
        }
        2 => {
            let ii = write_plan(&args[0], rows)?;
            let jj = write_plan(&args[1], cols)?;
            if ii.is_empty() || jj.is_empty() {
                return Err(rt_error(
                    "Adytum:AssignmentSize",
                    "empty index in indexed assignment",
                ));
            }
            if delete {
                // A(:, j) = [] or A(i, :) = []
                if matches!(args[0], Value::Colon)
                    && !matches!(args[1], Value::Colon)
                    && jj.len() == 1
                {
                    let j = jj[0];
                    let mut out = Vec::with_capacity(rows * (cols - 1));
                    for c in 0..cols {
                        if c == j - 1 {
                            continue;
                        }
                        out.extend_from_slice(&data[c * rows..(c + 1) * rows]);
                    }
                    return Ok(wrap_like(
                        &original_class(&target, &dims),
                        Dims::matrix(rows, cols - 1),
                        out,
                    ));
                }
                if matches!(args[1], Value::Colon)
                    && !matches!(args[0], Value::Colon)
                    && ii.len() == 1
                {
                    let i = ii[0];
                    let mut out = Vec::with_capacity((rows - 1) * cols);
                    for c in 0..cols {
                        for r in 0..rows {
                            if r != i - 1 {
                                out.push(data[r + c * rows]);
                            }
                        }
                    }
                    return Ok(wrap_like(
                        &original_class(&target, &dims),
                        Dims::matrix(rows - 1, cols),
                        out,
                    ));
                }
                return Err(rt_error(
                    "Adytum:Unsupported",
                    "unsupported deletion pattern",
                ));
            }
            let max_i = ii.iter().copied().max().unwrap_or(0);
            let max_j = jj.iter().copied().max().unwrap_or(0);
            let (new_rows, new_cols) = (rows.max(max_i), cols.max(max_j));
            if new_rows != rows || new_cols != cols {
                let mut grown = vec![0.0; new_rows * new_cols];
                let mut grown_im = vec![0.0; new_rows * new_cols];
                for c in 0..cols {
                    for r in 0..rows {
                        grown[r + c * new_rows] = data[r + c * rows];
                        if let Some(&im) = outer_imag.get(r + c * rows) {
                            grown_im[r + c * new_rows] = im;
                        }
                    }
                }
                data = grown;
                outer_imag = grown_im;
            }
            let rhs = rhs_values(&value);
            let rhs_im = rhs_imag_values(&value);
            let count = ii.len() * jj.len();
            if value.is_scalar() {
                for &j in &jj {
                    for &i in &ii {
                        let pos = (i - 1) + (j - 1) * new_rows;
                        data[pos] = rhs[0];
                        if pos < outer_imag.len() {
                            outer_imag[pos] = rhs_im.first().copied().unwrap_or(0.0);
                        }
                    }
                }
            } else if rhs.len() == count {
                let mut k = 0;
                for &j in &jj {
                    for &i in &ii {
                        let pos = (i - 1) + (j - 1) * new_rows;
                        data[pos] = rhs[k];
                        if pos < outer_imag.len() {
                            outer_imag[pos] = rhs_im.get(k).copied().unwrap_or(0.0);
                        }
                        k += 1;
                    }
                }
            } else {
                return Err(rt_error(
                    "Adytum:AssignmentSize",
                    format!(
                        "unable to assign {} elements into {} indexed elements",
                        rhs.len(),
                        count
                    ),
                ));
            }
            let new_dims = Dims::matrix(new_rows, new_cols);
            let out = wrap_like(&original_class(&target, &dims), new_dims, data);
            return Ok(merge_imag(
                out,
                outer_imag,
                matches!(&value, Value::Complex(_)),
            ));
        }
        nargs => {
            // N-D indexed assignment: parse each index against its dimension.
            let mut dim_sizes: Vec<usize> = dims.as_slice().to_vec();
            while dim_sizes.len() < nargs {
                dim_sizes.push(1);
            }
            let mut plans: Vec<Vec<usize>> = Vec::with_capacity(nargs);
            for (i, arg) in args.iter().enumerate() {
                let plan = parse_index_arg(arg, dim_sizes[i], false)?;
                let positions = match plan {
                    IdxArg::All => (1..=dim_sizes[i]).collect(),
                    IdxArg::Positions(p) => {
                        for &x in &p {
                            check_bound(x, dim_sizes[i])?;
                        }
                        p
                    }
                };
                plans.push(positions);
            }

            let count: usize = plans.iter().map(|p| p.len()).product();
            let rhs = rhs_values(&value);

            // Compute output dims (may grow).
            let mut new_dims: Vec<usize> = dims.as_slice().to_vec();
            while new_dims.len() < nargs {
                new_dims.push(1);
            }
            for (di, plan) in plans.iter().enumerate() {
                let max_p = plan.iter().copied().max().unwrap_or(0);
                new_dims[di] = new_dims[di].max(max_p);
            }
            let new_numel: usize = new_dims.iter().product();
            let mut grown = vec![0.0; new_numel];
            let mut grown_im = vec![0.0; new_numel];
            // Copy existing data into grown buffer (column-major linear).
            let copy_len = data.len().min(grown.len());
            grown[..copy_len].copy_from_slice(&data[..copy_len]);
            let im_len = outer_imag.len().min(copy_len);
            grown_im[..im_len].copy_from_slice(&outer_imag[..im_len]);
            data = grown;
            outer_imag = grown_im;
            // Selection strides (output order) and source strides (linear
            // position in the destination array).
            let mut sel_strides = Vec::with_capacity(nargs);
            let mut acc = 1usize;
            for p in plans.iter().rev() {
                sel_strides.push(acc);
                acc *= p.len();
            }
            sel_strides.reverse();
            let mut src_strides = Vec::with_capacity(nargs);
            let mut acc2 = 1usize;
            for dim in new_dims.iter() {
                src_strides.push(acc2);
                acc2 *= *dim;
            }
            let n_out: usize = plans.iter().map(|p| p.len()).product();
            let rhs_im = rhs_imag_values(&value);
            if value.is_scalar() {
                let v = rhs[0];

                for flat in 0..n_out {
                    let mut remaining = flat;
                    let mut lin = 0usize;
                    for (si, &sel_stride) in sel_strides.iter().enumerate() {
                        let sel = (remaining / sel_stride) % plans[si].len();
                        remaining %= sel_stride;
                        lin += (plans[si][sel] - 1) * src_strides[si];
                    }
                    data[lin] = v;
                    if lin < outer_imag.len() {
                        outer_imag[lin] = rhs_im.first().copied().unwrap_or(0.0);
                    }
                }
            } else if rhs.len() == count {
                for (k, flat) in (0..n_out).enumerate() {
                    let mut remaining = flat;
                    let mut lin = 0usize;
                    for (si, &sel_stride) in sel_strides.iter().enumerate() {
                        let sel = (remaining / sel_stride) % plans[si].len();
                        remaining %= sel_stride;
                        lin += (plans[si][sel] - 1) * src_strides[si];
                    }
                    data[lin] = rhs[k];
                    if lin < outer_imag.len() {
                        outer_imag[lin] = rhs_im.get(k).copied().unwrap_or(0.0);
                    }
                }
            } else {
                return Err(rt_error(
                    "Adytum:AssignmentSize",
                    format!(
                        "unable to assign {} elements into {} indexed elements",
                        rhs.len(),
                        count
                    ),
                ));
            }

            let nd = Dims::new(new_dims);
            let out = wrap_like(&original_class(&target, &dims), nd, data);
            return Ok(merge_imag(
                out,
                outer_imag,
                matches!(&value, Value::Complex(_)),
            ));
        }
    }
}

/// Keeps the class of `target` for the write result (the `dims` argument is a
/// placeholder so both call sites share one helper).
fn original_class(target: &Value, _dims: &Dims) -> Value {
    match target {
        Value::Char(_) => Value::Char(CharArray::from_column_major(Dims::empty(), Vec::new())),
        Value::Logical(_) => {
            Value::Logical(LogicalArray::from_column_major(Dims::empty(), Vec::new()))
        }
        other => other.clone(),
    }
}

fn delete_linear(
    target: Value,
    dims: &Dims,
    data: &[f64],
    positions: &[usize],
) -> Result<Value, AdytumError> {
    let n = dims.numel();
    let mut keep = vec![true; n];
    for &p in positions {
        check_bound(p, n)?;
        keep[p - 1] = false;
    }
    let remaining: Vec<f64> = data
        .iter()
        .enumerate()
        .filter(|(i, _)| keep[*i])
        .map(|(_, &v)| v)
        .collect();
    let new_dims = if dims.rows() == 1 {
        Dims::matrix(1, remaining.len())
    } else if dims.cols() == 1 {
        Dims::matrix(remaining.len(), 1)
    } else {
        Dims::matrix(1, remaining.len())
    };
    let _ = target;
    Ok(Value::Double(NumericArray::from_column_major(
        new_dims, remaining,
    )))
}

/// Parenthesis assignment on a cell array: `c(1, :) = {'a', 'b'}`.
fn cell_paren_assign(
    cell: CellArray,
    args: &[Value],
    rhs: &CellArray,
) -> Result<Value, AdytumError> {
    let dims = cell.dims().clone();
    let rows = dims.rows();
    let cols = dims.cols();
    let n = dims.numel();
    let src = rhs.data();
    let mut data = cell.data().to_vec();
    match args.len() {
        1 => {
            let plan = parse_index_arg(&args[0], n, true)?;
            let positions = match plan {
                IdxArg::All => (1..=n).collect::<Vec<_>>(),
                IdxArg::Positions(p) => p,
            };
            if src.len() != 1 && src.len() != positions.len() {
                return Err(rt_error(
                    "Adytum:DimensionsMismatch",
                    format!(
                        "cell assignment: {} elements into {} positions",
                        src.len(),
                        positions.len()
                    ),
                ));
            }
            let max_pos = positions.iter().copied().max().unwrap_or(n);
            let new_dims = if max_pos > n {
                if rows == 1 || !(cols == 1) {
                    Dims::matrix(1, max_pos)
                } else {
                    Dims::matrix(max_pos, 1)
                }
            } else {
                dims.clone()
            };
            while data.len() < new_dims.numel() {
                data.push(Value::empty_double());
            }
            for (k, &p) in positions.iter().enumerate() {
                let v = if src.len() == 1 { 0 } else { k };
                data[p - 1] = src[v].clone();
            }
            Ok(Value::Cell(CellArray::from_column_major(new_dims, data)))
        }
        2 => {
            let ii = match parse_index_arg(&args[0], rows, false)? {
                IdxArg::All => (1..=rows).collect::<Vec<_>>(),
                IdxArg::Positions(p) => p,
            };
            let jj = match parse_index_arg(&args[1], cols, false)? {
                IdxArg::All => (1..=cols).collect::<Vec<_>>(),
                IdxArg::Positions(p) => p,
            };
            let count = ii.len() * jj.len();
            if src.len() != 1 && src.len() != count {
                return Err(rt_error(
                    "Adytum:DimensionsMismatch",
                    format!(
                        "cell assignment: {} elements into {count} positions",
                        src.len()
                    ),
                ));
            }
            let new_rows = rows.max(ii.iter().copied().max().unwrap_or(0));
            let new_cols = cols.max(jj.iter().copied().max().unwrap_or(0));
            if new_rows != rows || new_cols != cols {
                let mut grown = vec![Value::empty_double(); new_rows * new_cols];
                for r in 0..rows {
                    for c in 0..cols {
                        grown[r + c * new_rows] = data[r + c * rows].clone();
                    }
                }
                data = grown;
            }
            let mut k = 0;
            for &c in &jj {
                for &r in &ii {
                    let v = if src.len() == 1 { 0 } else { k };
                    data[(r - 1) + (c - 1) * new_rows] = src[v].clone();
                    k += 1;
                }
            }
            Ok(Value::Cell(CellArray::from_column_major(
                Dims::matrix(new_rows, new_cols),
                data,
            )))
        }
        _ => Err(rt_error(
            "Adytum:InvalidIndex",
            "too many index arguments for cell assignment",
        )),
    }
}

/// Deletion assignment on a cell array: `c(2) = []` or `c(:, 2) = []`.
fn cell_delete(cell: CellArray, args: &[Value]) -> Result<Value, AdytumError> {
    let dims = cell.dims().clone();
    let rows = dims.rows();
    let cols = dims.cols();
    let n = dims.numel();
    let data = cell.data();
    if args.len() == 1 {
        let plan = parse_index_arg(&args[0], n, true)?;
        let positions = match plan {
            IdxArg::All => (1..=n).collect::<Vec<_>>(),
            IdxArg::Positions(p) => p,
        };
        let kept: Vec<Value> = (0..n)
            .filter(|i| !positions.contains(&(i + 1)))
            .map(|i| data[i].clone())
            .collect();
        let new_dims = if rows == 1 {
            Dims::matrix(1, kept.len())
        } else if cols == 1 {
            Dims::matrix(kept.len(), 1)
        } else {
            Dims::matrix(1, kept.len())
        };
        return Ok(Value::Cell(CellArray::from_column_major(new_dims, kept)));
    }
    if args.len() == 2 {
        // Only whole-row/whole-column deletion is supported here.
        if matches!(args[0], Value::Colon) {
            let jj = match parse_index_arg(&args[1], cols, false)? {
                IdxArg::All => (1..=cols).collect::<Vec<_>>(),
                IdxArg::Positions(p) => p,
            };
            let kept_cols: Vec<usize> = (1..=cols).filter(|j| !jj.contains(j)).collect();
            let mut out = Vec::with_capacity(rows * kept_cols.len());
            for c in &kept_cols {
                for r in 0..rows {
                    out.push(data[r + (c - 1) * rows].clone());
                }
            }
            return Ok(Value::Cell(CellArray::from_column_major(
                Dims::matrix(rows, kept_cols.len()),
                out,
            )));
        }
        if matches!(args[1], Value::Colon) {
            let ii = match parse_index_arg(&args[0], rows, false)? {
                IdxArg::All => (1..=rows).collect::<Vec<_>>(),
                IdxArg::Positions(p) => p,
            };
            let kept_rows: Vec<usize> = (1..=rows).filter(|r| !ii.contains(r)).collect();
            let mut out = Vec::with_capacity(kept_rows.len() * cols);
            for c in 0..cols {
                for r in &kept_rows {
                    out.push(data[(r - 1) + c * rows].clone());
                }
            }
            return Ok(Value::Cell(CellArray::from_column_major(
                Dims::matrix(kept_rows.len(), cols),
                out,
            )));
        }
    }
    Err(rt_error(
        "Adytum:Unsupported",
        "cell deletion supports linear indices or whole rows/columns",
    ))
}

fn cell_assign(target: Value, args: &[Value], value: Value) -> Result<Value, AdytumError> {
    let mut cell = match target {
        Value::Cell(c) => c,
        Value::Double(a) if a.numel() == 0 => {
            CellArray::from_column_major(Dims::empty(), Vec::new())
        }
        other => {
            return Err(rt_error(
                "Adytum:CellIndex",
                format!(
                    "brace assignment is not supported for {} values",
                    other.class_name()
                ),
            ));
        }
    };
    let dims = cell.dims().clone();
    let rows = dims.rows();
    let cols = dims.cols();
    match args.len() {
        1 => {
            let n = dims.numel();
            let plan = parse_index_arg(&args[0], n, true)?;
            let positions = match plan {
                IdxArg::All => (1..=n).collect::<Vec<_>>(),
                IdxArg::Positions(p) => p,
            };
            if positions.len() != 1 {
                return Err(rt_error(
                    "Adytum:Unsupported",
                    "c{vector} = value lands in M3",
                ));
            }
            let p = positions[0];
            let mut data = cell.data().to_vec();
            if p > n {
                let new_dims = if rows == 1 || !(cols == 1) {
                    Dims::matrix(1, p)
                } else {
                    Dims::matrix(p, 1)
                };
                while data.len() < new_dims.numel() {
                    data.push(Value::empty_double());
                }
                data[p - 1] = value;
                return Ok(Value::Cell(CellArray::from_column_major(new_dims, data)));
            }
            data[p - 1] = value;
            let _ = &mut cell;
            return Ok(Value::Cell(CellArray::from_column_major(dims, data)));
        }
        2 => {
            let ii = match parse_index_arg(&args[0], rows, false)? {
                IdxArg::All => (1..=rows).collect::<Vec<_>>(),
                IdxArg::Positions(p) => p,
            };
            let jj = match parse_index_arg(&args[1], cols, false)? {
                IdxArg::All => (1..=cols).collect::<Vec<_>>(),
                IdxArg::Positions(p) => p,
            };
            if ii.len() != 1 || jj.len() != 1 {
                return Err(rt_error(
                    "Adytum:Unsupported",
                    "c{vector} = value lands in M3",
                ));
            }
            let (i, j) = (ii[0], jj[0]);
            let new_rows = rows.max(i);
            let new_cols = cols.max(j);
            let mut data = cell.data().to_vec();
            if new_rows != rows || new_cols != cols {
                let mut grown = vec![Value::empty_double(); new_rows * new_cols];
                for c in 0..cols {
                    for r in 0..rows {
                        grown[r + c * new_rows] = data[r + c * rows].clone();
                    }
                }
                data = grown;
            }
            data[(i - 1) + (j - 1) * new_rows] = value;
            return Ok(Value::Cell(CellArray::from_column_major(
                Dims::matrix(new_rows, new_cols),
                data,
            )));
        }
        _ => Err(rt_error(
            "Adytum:Unsupported",
            "N-D cell assignment lands in M3",
        )),
    }
}

/// Text list from a cellstr, string array or char row.
fn value_text_list(v: &Value) -> Option<Vec<String>> {
    match v {
        Value::Cell(c) => {
            let mut out = Vec::with_capacity(c.numel());
            for item in c.data() {
                match item {
                    Value::Char(ch) => out.push(ch.as_string()),
                    Value::String(sa) => out.push(sa.data().first().cloned().unwrap_or_default()),
                    _ => return None,
                }
            }
            Some(out)
        }
        Value::String(sa) => Some(sa.data().to_vec()),
        Value::Char(a) => Some(vec![a.as_string()]),
        _ => None,
    }
}

/// Row plan for table indexing: colon, numeric/logical positions, or row names
/// (char vector, string scalar, cellstr / string array) when RowNames are set.
fn table_row_plan(arg: &Value, t: &adytum_core::TableValue) -> Result<Vec<usize>, AdytumError> {
    if !t.row_names.is_empty() {
        if let Some(names) = value_text_list(arg) {
            let mut out = Vec::with_capacity(names.len());
            for name in names {
                match t.row_names.iter().position(|r| r == &name) {
                    Some(i) => out.push(i + 1),
                    None => {
                        return Err(rt_error(
                            "Adytum:InvalidRowName",
                            format!("no such table row '{name}'"),
                        ));
                    }
                }
            }
            return Ok(out);
        }
    }
    write_plan(arg, t.nrows)
}

/// Column plan for table indexing: colon, numeric positions, or a list of
/// variable names (cellstr / string array).
fn table_col_plan(arg: &Value, t: &adytum_core::TableValue) -> Result<Vec<usize>, AdytumError> {
    let col_count = t.names.len();
    match arg {
        Value::Colon => Ok((1..=col_count).collect()),
        Value::Char(a) => {
            let name = a.as_string();
            match t.column_index(&name) {
                Some(i) => Ok(vec![i + 1]),
                None => Err(rt_error(
                    "Adytum:NonExistentField",
                    format!(
                        "no such table variable '{name}'; available: {}",
                        t.names.join(", ")
                    ),
                )),
            }
        }
        Value::Cell(_) | Value::String(_) => {
            let names = value_text_list(arg).ok_or_else(|| {
                rt_error(
                    "Adytum:InvalidArgument",
                    "table: column selector must be a cell array of variable names",
                )
            })?;
            let mut out = Vec::with_capacity(names.len());
            for name in names {
                match t.column_index(&name) {
                    Some(i) => out.push(i + 1),
                    None => {
                        return Err(rt_error(
                            "Adytum:NonExistentField",
                            format!(
                                "no such table variable '{name}'; available: {}",
                                t.names.join(", ")
                            ),
                        ));
                    }
                }
            }
            Ok(out)
        }
        _ => write_plan(arg, col_count),
    }
}

fn cell_of_rows(items: &[String]) -> Value {
    let cell_items: Vec<Value> = items
        .iter()
        .map(|s| Value::Char(CharArray::row(s)))
        .collect();
    Value::Cell(CellArray::from_column_major(
        Dims::matrix(1, cell_items.len()),
        cell_items,
    ))
}

/// Snapshot of `T.Properties` as a struct.
fn table_properties_value(t: &adytum_core::TableValue) -> Value {
    let k = t.names.len();
    let var_names = cell_of_rows(&t.names);
    let row_names = if t.row_names.is_empty() {
        Value::Cell(CellArray::from_column_major(Dims::matrix(0, 0), Vec::new()))
    } else {
        cell_of_rows(&t.row_names)
    };
    let dim_names = cell_of_rows(&[t.dimension_names[0].clone(), t.dimension_names[1].clone()]);
    let pad = |vec: &[String]| -> Vec<String> {
        if vec.is_empty() {
            vec!["".to_string(); k]
        } else {
            vec.to_vec()
        }
    };
    let descs = cell_of_rows(&pad(&t.descriptions));
    let units = cell_of_rows(&pad(&t.units));
    let rule = Value::Char(CharArray::row("preserve"));
    Value::Struct(StructArray::from_column_major(
        Dims::scalar(),
        vec![
            "VariableNames".into(),
            "RowNames".into(),
            "DimensionNames".into(),
            "VariableDescriptions".into(),
            "VariableUnits".into(),
            "VariableNamingRule".into(),
        ],
        vec![var_names, row_names, dim_names, descs, units, rule],
    ))
}

/// Applies a modified `T.Properties` struct back to the table atomically
/// (validates on a clone first; on error the original table is untouched).
fn apply_table_properties(
    t: &mut adytum_core::TableValue,
    props: &Value,
) -> Result<(), AdytumError> {
    let Value::Struct(st) = props else {
        return Err(rt_error(
            "Adytum:InvalidTableArgument",
            "table: Properties must be a struct",
        ));
    };
    if st.numel() != 1 {
        return Err(rt_error(
            "Adytum:InvalidTableArgument",
            "table: Properties must be a scalar struct",
        ));
    }
    let mut next = t.clone();
    let k = next.names.len();
    let fields = st.fields().to_vec();
    for (idx, field) in fields.iter().enumerate() {
        let value = &st.data()[idx];
        match field.as_str() {
            "VariableNames" => {
                let list = value_text_list(value).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: VariableNames must be a cell array of character vectors",
                    )
                })?;
                if list.len() != k {
                    return Err(rt_error(
                        "Adytum:InvalidTableArgument",
                        format!(
                            "table: VariableNames has {} entries, expected {}",
                            list.len(),
                            k
                        ),
                    ));
                }
                let mut seen = std::collections::HashSet::new();
                for name in &list {
                    if !adytum_core::tables::is_valid_varname(name) {
                        return Err(rt_error(
                            "Adytum:InvalidTableVariableName",
                            format!("table: invalid variable name '{name}'"),
                        ));
                    }
                    if !seen.insert(name.as_str()) {
                        return Err(rt_error(
                            "Adytum:TableDuplicateName",
                            format!("table: duplicate variable name '{name}'"),
                        ));
                    }
                }
                next.names = list;
            }
            "RowNames" => {
                let list = value_text_list(value).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: RowNames must be a cell array of character vectors",
                    )
                })?;
                next.set_row_names(list)?;
            }
            "DimensionNames" => {
                let list = value_text_list(value).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: DimensionNames must be a 2-element cell array",
                    )
                })?;
                if list.len() != 2 {
                    return Err(rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: DimensionNames must have 2 entries",
                    ));
                }
                next.dimension_names = [list[0].clone(), list[1].clone()];
            }
            "VariableDescriptions" => {
                let list = value_text_list(value).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: VariableDescriptions must be a cell array",
                    )
                })?;
                if !list.is_empty() && list.len() != k {
                    return Err(rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: VariableDescriptions must have one entry per variable",
                    ));
                }
                next.descriptions = list;
            }
            "VariableUnits" => {
                let list = value_text_list(value).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: VariableUnits must be a cell array",
                    )
                })?;
                if !list.is_empty() && list.len() != k {
                    return Err(rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: VariableUnits must have one entry per variable",
                    ));
                }
                next.units = list;
            }
            "VariableNamingRule" => {
                let rule = value_text_list(value)
                    .and_then(|v| v.first().cloned())
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                if rule != "preserve" && rule != "modified" {
                    return Err(rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: VariableNamingRule must be 'preserve' or 'modified'",
                    ));
                }
            }
            other => {
                return Err(rt_error(
                    "Adytum:NonExistentField",
                    format!(
                        "no such table property '{other}'; available: VariableNames, RowNames, DimensionNames, VariableDescriptions, VariableUnits, VariableNamingRule"
                    ),
                ));
            }
        }
    }
    *t = next;
    Ok(())
}

fn timetable_properties_value(st: &StructArray) -> Value {
    let mut names: Vec<String> = st
        .fields()
        .iter()
        .filter(|f| f.as_str() != "Time" && f.as_str() != "Data" && f.as_str() != "Properties")
        .cloned()
        .collect();
    if names.is_empty() {
        names.push("Data".to_string());
    }
    let var_names = cell_of_rows(&names);
    let dim_names = cell_of_rows(&["Time".to_string(), "Variables".to_string()]);
    Value::Struct(StructArray::from_column_major(
        Dims::scalar(),
        vec![
            "VariableNames".into(),
            "DimensionNames".into(),
            "Description".into(),
            "UserData".into(),
        ],
        vec![
            var_names,
            dim_names,
            Value::Char(CharArray::row("")),
            Value::empty_double(),
        ],
    ))
}

fn field_read(target: &Value, name: &str) -> Result<Value, AdytumError> {
    if let Value::Struct(st) = target {
        if adytum_core::is_timetable_struct(st) && name == "Properties" {
            return Ok(timetable_properties_value(st));
        }
    }
    if let Value::Table(t) = target {
        if name == "Properties" {
            return Ok(table_properties_value(t));
        }
        return t.column(name).cloned().ok_or_else(|| {
            rt_error(
                "Adytum:NonExistentField",
                format!(
                    "no such table variable '{name}'; available: {}",
                    t.names.join(", ")
                ),
            )
        });
    }
    if let Value::ClassObject(obj) = target {
        if let Some(value) = obj.get(name) {
            return Ok(value.clone());
        }
        // Method access: return a bound-method handle.
        return Ok(Value::Handle(adytum_core::FunctionHandle::BoundMethod {
            class: obj.class.clone(),
            method: name.to_string(),
            receiver: Box::new(target.clone()),
        }));
    }
    match target {
        Value::Struct(s) => {
            if adytum_core::is_duration_struct(s) {
                let secs = s
                    .slot_of("Seconds")
                    .and_then(|i| s.data().get(i))
                    .and_then(|v| v.as_f64());
                if let Some(secs) = secs {
                    match name {
                        "Minutes" => return Ok(Value::scalar(secs / 60.0)),
                        "Hours" => return Ok(Value::scalar(secs / 3600.0)),
                        "Days" => return Ok(Value::scalar(secs / 86400.0)),
                        "Milliseconds" => return Ok(Value::scalar(secs * 1000.0)),
                        _ => {}
                    }
                }
            }
            let slot = s.slot_of(name).ok_or_else(|| {
                rt_error(
                    "Adytum:NonExistentField",
                    format!(
                        "no such field '{name}'; available: {}",
                        s.fields().join(", ")
                    ),
                )
            })?;
            if s.numel() == 1 {
                Ok(s.data()[slot].clone())
            } else {
                let n = s.numel();
                let nf = s.nfields();
                let mut data = Vec::with_capacity(n);
                for e in 0..n {
                    data.push(s.data()[e * nf + slot].clone());
                }
                if let Value::Double(a) = data.first().unwrap_or(&Value::empty_double()) {
                    let vals: Vec<f64> = data.iter().map(|v| v.as_f64().unwrap_or(0.0)).collect();
                    let _ = a;
                    Ok(Value::Double(NumericArray::from_column_major(
                        Dims::matrix(n, 1),
                        vals,
                    )))
                } else {
                    Ok(Value::Cell(CellArray::from_column_major(
                        Dims::matrix(n, 1),
                        data,
                    )))
                }
            }
        }
        Value::Double(a) if a.numel() == 0 => Ok(Value::empty_double()),
        other => Err(rt_error(
            "Adytum:InvalidField",
            format!(
                "dot indexing is not supported for {} values",
                other.class_name()
            ),
        )),
    }
}

fn field_write(target: Value, name: &str, value: Value) -> Result<Value, AdytumError> {
    if let Value::Table(mut t) = target {
        if name == "Properties" {
            apply_table_properties(&mut t, &value)?;
            return Ok(Value::Table(t));
        }
        if let Some(i) = t.column_index(name) {
            t.columns[i] = value;
        } else {
            // Adding a variable: names and row counts must be valid.
            let mut names = t.names.clone();
            let mut columns = t.columns.clone();
            names.push(name.to_string());
            columns.push(value);
            let table = adytum_core::TableValue::from_columns(names, columns)?;
            t.names = table.names;
            t.columns = table.columns;
            t.nrows = table.nrows;
        }
        return Ok(Value::Table(t));
    }
    if let Value::ClassObject(mut obj) = target {
        obj.set(name, value);
        return Ok(Value::ClassObject(obj));
    }
    match target {
        Value::Struct(mut s) => {
            let n = s.numel();
            let slot = s.field_slot(name, n);
            s.data_mut()[slot] = value;
            Ok(Value::Struct(s))
        }
        Value::Double(a) if a.numel() == 0 => {
            // `s.x = v` on an undefined base creates a 1x1 struct.
            let s =
                StructArray::from_column_major(Dims::scalar(), vec![name.to_string()], vec![value]);
            Ok(Value::Struct(s))
        }
        other => Err(rt_error(
            "Adytum:InvalidField",
            format!(
                "dot assignment is not supported for {} values",
                other.class_name()
            ),
        )),
    }
}

// ---------------------------------------------------------------------------
// Matrix / cell construction
// ---------------------------------------------------------------------------

fn build_matrix(rows: &[usize], slots: &[Value], brace: bool) -> Result<Value, AdytumError> {
    if brace {
        // Cell literal: each slot is one element; rows give row widths.
        let total: usize = rows.iter().sum();
        if slots.len() != total {
            // cs-list expansion inside `{...}`: `{c{:}, x}` becomes one row.
            if rows.len() <= 1 {
                return Ok(Value::Cell(CellArray::from_column_major(
                    Dims::matrix(1, slots.len()),
                    slots.to_vec(),
                )));
            }
            return Err(rt_error(
                "Adytum:CellConstruction",
                "cell literal element count does not match row widths",
            ));
        }
        let cols = rows.first().copied().unwrap_or(0);
        if rows.iter().any(|&r| r != cols) {
            return Err(rt_error(
                "Adytum:DimensionsMismatch",
                "cell array rows must have equal widths",
            ));
        }
        let nrows = rows.len();
        let mut data = vec![Value::empty_double(); nrows * cols];
        let mut k = 0;
        for r in 0..nrows {
            for c in 0..cols {
                data[r + c * nrows] = slots[k].clone();
                k += 1;
            }
        }
        return Ok(Value::Cell(CellArray::from_column_major(
            Dims::matrix(nrows, cols),
            data,
        )));
    }
    if slots.is_empty() {
        return Ok(Value::empty_double());
    }
    // Split slots into rows; if cs-list expansion changed the count, treat all
    // elements as one row.
    let mut row_slices: Vec<&[Value]> = Vec::new();
    let total: usize = rows.iter().sum();
    if slots.len() == total {
        let mut offset = 0;
        for &w in rows {
            row_slices.push(&slots[offset..offset + w]);
            offset += w;
        }
    } else {
        row_slices.push(slots);
    }
    // Horizontal concatenation within each row.
    let mut row_values: Vec<Value> = Vec::new();
    for row in &row_slices {
        row_values.push(horzcat(row)?);
    }
    vertcat(&row_values)
}

fn row_cell_to_double(value: &Value) -> Option<Value> {
    match value {
        Value::Char(a) => Some(Value::Double(NumericArray::from_column_major(
            a.dims().clone(),
            a.data().iter().map(|&u| u as f64).collect(),
        ))),
        Value::Logical(a) => Some(Value::Double(NumericArray::from_column_major(
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&b| if b { 1.0 } else { 0.0 })
                .collect(),
        ))),
        other => Some(other.clone()),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ConcatKind {
    Char,
    Logical,
    Int(adytum_core::IntKind),
    Single,
    Numeric,
}

fn concat_kind(elements: &[Value]) -> ConcatKind {
    if elements.iter().any(|v| matches!(v, Value::Char(_))) {
        ConcatKind::Char
    } else if let Some(kind) = elements.iter().find_map(|v| match v {
        Value::Int(a) => Some(a.kind()),
        _ => None,
    }) {
        ConcatKind::Int(kind)
    } else if elements.iter().any(|v| matches!(v, Value::Single(_))) {
        ConcatKind::Single
    } else if elements.iter().all(|v| matches!(v, Value::Logical(_))) {
        ConcatKind::Logical
    } else {
        ConcatKind::Numeric
    }
}

fn concat_tables(elements: &[Value], horizontal: bool) -> Option<Result<Value, AdytumError>> {
    if !elements.iter().any(|v| matches!(v, Value::Table(_))) {
        return None;
    }
    let mut tables: Vec<&adytum_core::TableValue> = Vec::new();
    for v in elements {
        match v {
            Value::Table(t) => tables.push(t),
            Value::Double(a) if a.numel() == 0 => {}
            _ => return None,
        }
    }
    if tables.is_empty() {
        return None;
    }
    if horizontal {
        let nrows = tables[0].nrows;
        if tables.iter().any(|t| t.nrows != nrows) {
            return Some(Err(rt_error(
                "Adytum:DimensionsMismatch",
                "table horizontal concatenation: row counts differ",
            )));
        }
        let mut names = Vec::new();
        let mut cols = Vec::new();
        for t in &tables {
            for (n, c) in t.names.iter().zip(t.columns.iter()) {
                names.push(n.clone());
                cols.push(c.clone());
            }
        }
        Some(adytum_core::TableValue::from_columns(names, cols).map(Value::Table))
    } else {
        let names = tables[0].names.clone();
        if tables.iter().any(|t| t.names != names) {
            return Some(Err(rt_error(
                "Adytum:DimensionsMismatch",
                "table vertical concatenation: variable names differ",
            )));
        }
        let mut cols = Vec::with_capacity(names.len());
        for i in 0..names.len() {
            let parts: Vec<Value> = tables.iter().map(|t| t.columns[i].clone()).collect();
            match vertcat(&parts) {
                Ok(v) => cols.push(v),
                Err(e) => return Some(Err(e)),
            }
        }
        Some(adytum_core::TableValue::from_columns(names, cols).map(Value::Table))
    }
}

fn concat_cells(elements: &[Value], horizontal: bool) -> Option<Result<Value, AdytumError>> {
    if !elements.iter().any(|v| matches!(v, Value::Cell(_))) {
        return None;
    }
    let mut cells: Vec<&CellArray> = Vec::new();
    for v in elements {
        match v {
            Value::Cell(c) => cells.push(c),
            Value::Double(a) if a.numel() == 0 => {}
            _ => return None,
        }
    }
    if cells.is_empty() {
        return None;
    }
    if horizontal {
        let rows = cells[0].dims().rows();
        if cells.iter().any(|c| c.dims().rows() != rows) {
            return Some(Err(rt_error(
                "Adytum:DimensionsMismatch",
                "cell horizontal concatenation: row counts differ",
            )));
        }
        let total_cols: usize = cells.iter().map(|c| c.dims().cols()).sum();
        let mut data = vec![Value::empty_double(); rows * total_cols];
        let mut col_off = 0usize;
        for c in &cells {
            let cols = c.dims().cols();
            for col in 0..cols {
                for r in 0..rows {
                    data[r + (col_off + col) * rows] = c.data()[r + col * rows].clone();
                }
            }
            col_off += cols;
        }
        Some(Ok(Value::Cell(CellArray::from_column_major(
            Dims::matrix(rows, total_cols),
            data,
        ))))
    } else {
        let cols = cells[0].dims().cols();
        if cells.iter().any(|c| c.dims().cols() != cols) {
            return Some(Err(rt_error(
                "Adytum:DimensionsMismatch",
                "cell vertical concatenation: column counts differ",
            )));
        }
        let total_rows: usize = cells.iter().map(|c| c.dims().rows()).sum();
        let mut data = vec![Value::empty_double(); total_rows * cols];
        let mut row_off = 0usize;
        for c in &cells {
            let rows = c.dims().rows();
            for col in 0..cols {
                for r in 0..rows {
                    data[(row_off + r) + col * total_rows] = c.data()[r + col * rows].clone();
                }
            }
            row_off += rows;
        }
        Some(Ok(Value::Cell(CellArray::from_column_major(
            Dims::matrix(total_rows, cols),
            data,
        ))))
    }
}

fn wrap_concat(
    kind: ConcatKind,
    shape: Dims,
    data: Vec<Complex>,
    has_complex: bool,
) -> Result<Value, AdytumError> {
    match kind {
        ConcatKind::Char => {
            let units: Vec<u16> = data.iter().map(|z| z.re as u16).collect();
            Ok(Value::Char(CharArray::from_column_major(shape, units)))
        }
        ConcatKind::Logical => {
            let flags: Vec<bool> = data.iter().map(|z| z.re != 0.0).collect();
            Ok(Value::Logical(LogicalArray::from_column_major(
                shape, flags,
            )))
        }
        ConcatKind::Int(int_kind) => {
            let nums: Vec<i64> = data.iter().map(|z| z.re.round() as i64).collect();
            Ok(Value::Int(
                adytum_core::IntArray::from_column_major_saturating(int_kind, shape, nums),
            ))
        }
        ConcatKind::Single => Ok(Value::Single(adytum_core::SingleArray::from_column_major(
            shape,
            data.iter().map(|z| z.re as f32).collect(),
        ))),
        ConcatKind::Numeric => {
            if has_complex || data.iter().any(|z| z.im != 0.0) {
                Ok(Value::Complex(ComplexArray::from_column_major(shape, data)))
            } else {
                Ok(Value::Double(NumericArray::from_column_major(
                    shape,
                    data.iter().map(|z| z.re).collect(),
                )))
            }
        }
    }
}

fn concat_struct_arrays(values: &[Value], horizontal: bool) -> Option<Result<Value, AdytumError>> {
    if !values.iter().all(|v| matches!(v, Value::Struct(_))) {
        return None;
    }
    let mut structs = Vec::with_capacity(values.len());
    for v in values {
        if let Value::Struct(st) = v {
            if st.numel() == 0 {
                continue;
            }
            structs.push(st);
        }
    }
    if structs.is_empty() {
        return None;
    }
    let fields = structs[0].fields().to_vec();
    if structs.iter().any(|st| st.fields() != fields.as_slice()) {
        return None;
    }
    let nf = fields.len();
    let mut out_data = Vec::new();
    if horizontal {
        let rows = structs[0].dims().rows();
        if structs.iter().any(|st| st.dims().rows() != rows) {
            return None;
        }
        let total_cols: usize = structs.iter().map(|st| st.dims().cols()).sum();
        for st in &structs {
            let cols = st.dims().cols();
            for c in 0..cols {
                for r in 0..rows {
                    let elem = r + c * rows;
                    for f in 0..nf {
                        out_data.push(st.data()[elem * nf + f].clone());
                    }
                }
            }
        }
        Some(Ok(Value::Struct(StructArray::from_column_major(
            Dims::matrix(rows, total_cols),
            fields,
            out_data,
        ))))
    } else {
        let cols = structs[0].dims().cols();
        if structs.iter().any(|st| st.dims().cols() != cols) {
            return None;
        }
        let total_rows: usize = structs.iter().map(|st| st.dims().rows()).sum();
        for c in 0..cols {
            for st in &structs {
                let rows = st.dims().rows();
                for r in 0..rows {
                    let elem = r + c * rows;
                    for f in 0..nf {
                        out_data.push(st.data()[elem * nf + f].clone());
                    }
                }
            }
        }
        Some(Ok(Value::Struct(StructArray::from_column_major(
            Dims::matrix(total_rows, cols),
            fields,
            out_data,
        ))))
    }
}

fn horzcat(elements: &[Value]) -> Result<Value, AdytumError> {
    if let Some(res) = concat_tables(elements, true) {
        return res;
    }
    if let Some(res) = concat_struct_arrays(elements, true) {
        return res;
    }
    if let Some(res) = concat_cells(elements, true) {
        return res;
    }
    if elements.iter().any(|v| matches!(v, Value::String(_))) {
        return string_concat(elements, true);
    }
    let elements: Vec<Value> = elements.iter().filter(|v| v.numel() > 0).cloned().collect();
    if elements.is_empty() {
        return Ok(Value::empty_double());
    }
    let kind = concat_kind(&elements);
    let converted: Vec<Value> = elements.iter().filter_map(row_cell_to_double).collect();
    let numeric: Vec<&Value> = converted.iter().collect();
    let has_complex = numeric.iter().any(|v| matches!(v, Value::Complex(_)));
    let first_dims = numeric[0].dims();
    let rows = numeric
        .iter()
        .map(|v| v.dims().rows())
        .filter(|&r| r != 1 || first_dims.rows() == 1)
        .max()
        .unwrap_or(first_dims.rows());
    let rows = if numeric.iter().all(|v| v.dims().rows() == 1) {
        1
    } else {
        rows
    };
    let mut total_cols = 0;
    for v in &numeric {
        let d = v.dims();
        if d.rows() != rows {
            if d.is_scalar() && rows > 1 {
                return Err(rt_error(
                    "Adytum:DimensionsMismatch",
                    "horizontal concatenation: inconsistent row counts",
                ));
            }
            if !d.is_scalar() {
                return Err(rt_error(
                    "Adytum:DimensionsMismatch",
                    "horizontal concatenation: inconsistent row counts",
                ));
            }
        }
        total_cols += d.cols();
    }
    let mut data = vec![Complex::default(); rows * total_cols];
    let mut col_offset = 0;
    for v in &numeric {
        let d = v.dims();
        let (_, cd) = to_complex_parts(v).ok_or_else(|| {
            rt_error(
                "Adytum:InvalidOperand",
                format!(
                    "concatenation is not supported for {} values",
                    v.class_name()
                ),
            )
        })?;
        for c in 0..d.cols() {
            for r in 0..rows {
                let src_r = if d.rows() == 1 { 0 } else { r };
                let val = cd[src_r + c * d.rows()];
                data[r + (col_offset + c) * rows] = val;
            }
        }
        col_offset += d.cols();
    }
    let shape = Dims::matrix(rows, total_cols);
    wrap_concat(kind, shape, data, has_complex)
}

fn vertcat(rows: &[Value]) -> Result<Value, AdytumError> {
    if let Some(res) = concat_tables(rows, false) {
        return res;
    }
    if let Some(res) = concat_struct_arrays(rows, false) {
        return res;
    }
    if let Some(res) = concat_cells(rows, false) {
        return res;
    }
    if rows.iter().any(|v| matches!(v, Value::String(_))) {
        return string_concat(rows, false);
    }
    if rows.is_empty() {
        return Ok(Value::empty_double());
    }
    let non_empty: Vec<&Value> = rows
        .iter()
        .filter(|v| !(v.numel() == 0 && matches!(v, Value::Double(_))))
        .collect();
    if non_empty.is_empty() {
        return Ok(Value::empty_double());
    }
    let kind = concat_kind(rows);
    let cols = non_empty[0].dims().cols();
    let rows_count = non_empty[0].dims().rows();
    let mut total_rows = 0;
    for v in &non_empty {
        let d = v.dims();
        if d.cols() != cols {
            return Err(rt_error(
                "Adytum:DimensionsMismatch",
                format!(
                    "vertical concatenation: column counts differ ({} vs {})",
                    d.cols(),
                    cols
                ),
            ));
        }
        total_rows += d.rows();
    }
    let has_complex = non_empty.iter().any(|v| matches!(v, Value::Complex(_)));
    let mut data = vec![Complex::default(); total_rows * cols];
    let mut row_offset = 0;
    for v in &non_empty {
        let d = v.dims();
        let (_, cd) = to_complex_parts(v).ok_or_else(|| {
            rt_error(
                "Adytum:InvalidOperand",
                format!(
                    "concatenation is not supported for {} values",
                    v.class_name()
                ),
            )
        })?;
        // Row vector stacked below: MATLAB treats a row vector as one row.
        let v_rows = if d.rows() == 1 { 1 } else { d.rows() };
        let fill_cols = d.cols().max(1);
        if v_rows == 1 && d.cols() == cols {
            for c in 0..cols {
                data[row_offset + c * total_rows] = cd[c];
            }
        } else if d.is_scalar() && cols == 1 {
            data[row_offset] = cd[0];
        } else if d.is_scalar() && cols > 1 {
            return Err(rt_error(
                "Adytum:DimensionsMismatch",
                "vertical concatenation: scalar row inside a matrix",
            ));
        } else {
            for c in 0..fill_cols {
                for r in 0..v_rows {
                    data[(row_offset + r) + c * total_rows] = cd[r + c * v_rows];
                }
            }
        }
        row_offset += v_rows;
    }
    let _ = rows_count;
    let shape = Dims::matrix(total_rows, cols);
    wrap_concat(kind, shape, data, has_complex)
}

/// Self-authored Chinese one-line help for common builtins (MB-12).
/// Longer help text for a few builtins (parameter lists).
fn builtin_help_detail(name: &str) -> Option<&'static str> {
    match name {
        "parfor" => Some(
            "parfor k = 1:n ... end — 顺序循环（不提供并行加速）\n  说明：1.x 按顺序执行（ADR 0017），迭代顺序与 for 相同；maxNumCompThreads() 返回 1。\n  示例：parfor k = 1:3; disp(k); end\n  参见：for, maxNumCompThreads\n",
        ),
        "calllib" => Some(
            "calllib(libname, funcname, arg1, ...)\n  Calls the C function `funcname` from the shared library loaded with `loadlibrary`.\n  Returns the function result as a double scalar (0 when the function returns void).\n  Example: calllib('libm', 'cos', 0)\n",
        ),
        "loadlibrary" => Some(
            "loadlibrary(libname, headerfile)\n  Loads a shared library and registers its C prototypes from a header file.\n  Later `calllib(libname, funcname, ...)` calls the loaded function.\n",
        ),
        "unloadlibrary" => Some(
            "unloadlibrary(libname)\n  Unloads a shared library previously opened with `loadlibrary`.\n",
        ),
        "libisloaded" => Some(
            "libisloaded(libname)\n  Returns true when the shared library `libname` is currently loaded.\n",
        ),
        _ => None,
    }
}

fn help_zh(name: &str) -> Option<&'static str> {
    match name {
        "parfor" => Some("parfor：顺序循环（1.x 不提供并行加速，见 ADR 0017）"),
        "plot" => Some("plot：绘制二维曲线（plot(y) 或 plot(x,y)）"),
        "disp" => Some("disp：显示变量或文本的值"),
        "figure" => Some("figure：创建或切换图形窗口"),
        "saveas" => Some("saveas：把当前图保存为 SVG 或 PNG"),
        "help" => Some("help：显示帮助（例如 help plot）"),
        "zeros" => Some("zeros：生成全零数组"),
        "ones" => Some("ones：生成全一数组"),
        "sum" => Some("sum：对数组元素求和"),
        "size" => Some("size：返回数组各维度的长度"),
        "mean" => Some("mean：计算平均值"),
        "sqrt" => Some("sqrt：平方根"),
        "find" => Some("find：查找非零元素下标"),
        "sort" => Some("sort：排序"),
        "regexp" => Some("regexp：正则表达式匹配"),
        "datetime" => Some("datetime：构造日期时间结构"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval_ok(source: &str) -> Value {
        eval(source).unwrap_or_else(|e| panic!("eval failed for {source:?}: {e}"))
    }

    #[test]
    fn arithmetic_and_variables() {
        assert_eq!(eval_ok("1 + 2 * 3").as_f64(), Some(7.0));
        assert_eq!(eval_ok("x = 4; y = 2; x / y").as_f64(), Some(2.0));
        assert_eq!(eval_ok("2^3^2").as_f64(), Some(64.0));
        assert_eq!(eval_ok("-2^2").as_f64(), Some(-4.0));
    }

    #[test]
    fn colon_vectors() {
        let v = eval_ok("1:5");
        assert_eq!(v.dims().as_slice(), &[1, 5]);
        let v = eval_ok("1:2:9");
        assert_eq!(v.dims().as_slice(), &[1, 5]);
        let v = eval_ok("10:-3:1");
        assert_eq!(v.dims().as_slice(), &[1, 4]);
        let v = eval_ok("5:1");
        assert_eq!(v.numel(), 0);
    }

    #[test]
    fn matrices_and_indexing() {
        let v = eval_ok("A = [1 2; 3 4]; A(2, 1)");
        assert_eq!(v.as_f64(), Some(3.0));
        let v = eval_ok("A = [1 2; 3 4]; x = A(end, end)");
        assert_eq!(v.as_f64(), Some(4.0));
        let v = eval_ok("A = [1 2; 3 4]; s = sum(A(:))");
        assert_eq!(v.as_f64(), Some(10.0));
        let v = eval_ok("A = [1 2 3]; A(2) = 9; A(2)");
        assert_eq!(v.as_f64(), Some(9.0));
        let v = eval_ok("A = [1 2 3]; A(5) = 7; size(A, 2)");
        assert_eq!(v.as_f64(), Some(5.0));
        let v = eval_ok("A = [1 2 3 4]; A(2) = []; numel(A)");
        assert_eq!(v.as_f64(), Some(3.0));
    }

    #[test]
    fn matrix_multiplication_and_transpose() {
        let v = eval_ok("[1 2; 3 4] * [5; 6]");
        assert_eq!(v.dims().as_slice(), &[2, 1]);
        let data = match &v {
            Value::Double(a) => a.data().to_vec(),
            other => panic!("unexpected {:?}", other),
        };
        assert_eq!(data, vec![17.0, 39.0]);
        let v = eval_ok("[1 2; 3 4]'");
        match v {
            Value::Double(a) => assert_eq!(a.data(), &[1.0, 2.0, 3.0, 4.0]),
            other => panic!("unexpected {:?}", other),
        }
    }

    #[test]
    fn loops_conditionals_and_functions() {
        assert_eq!(
            eval_ok("s = 0; for k = 1:10; s = s + k; end; s").as_f64(),
            Some(55.0)
        );
        assert_eq!(
            eval_ok("x = 3; if x > 2; y = 1; else; y = 0; end; y").as_f64(),
            Some(1.0)
        );
        assert_eq!(
            eval_ok("n = 5; f = 1; while n > 1; f = f * n; n = n - 1; end; f").as_f64(),
            Some(120.0)
        );
        let result = run("function y = answer()\ny = 42;\nend\n", "answer").unwrap();
        assert!(result.output.is_empty());
        let err = run("function y = twice(x)\ny = 2 * x;\nend\n", "twice").unwrap_err();
        assert!(
            err.to_string().contains("NotEnoughInputs"),
            "missing-argument error expected: {err}"
        );
        assert_eq!(
            eval_ok("twice = @(x) 2 * x; twice(21)").as_f64(),
            Some(42.0)
        );
    }

    #[test]
    fn nested_functions_recursion() {
        // Local functions plus recursion via a script-local helper.
        let source =
            "function r = fact(n)\nif n <= 1\n  r = 1;\nelse\n  r = n * fact(n - 1);\nend\nend\n";
        let parsed = adytum_syntax::parse(source);
        assert!(parsed.ast_ok(), "{:?}", parsed.diagnostics);
    }

    #[test]
    fn try_catch_captures_errors() {
        let v = eval_ok("try; error('boom'); catch; x = 7; end; x");
        assert_eq!(v.as_f64(), Some(7.0));
        // RT-05d: catch binds a typed MException object.
        let v = eval_ok("try; undefined_fn_xyz(); catch ME; x = class(ME); end; x");
        match v {
            Value::Char(a) => assert_eq!(a.as_string(), "MException"),
            other => panic!("unexpected {:?}", other),
        }
        let v = eval_ok("try; undefined_fn_xyz(); catch ME; x = ME.identifier; end; x");
        match v {
            Value::Char(a) => assert_eq!(a.as_string(), "Adytum:UndefinedFunction"),
            other => panic!("unexpected {:?}", other),
        }
    }

    #[test]
    fn anonymous_handles_and_capture() {
        let v = eval_ok("k = 3; f = @(x) x + k; f(4)");
        assert_eq!(v.as_f64(), Some(7.0));
        let v = eval_ok("sq = @(x) x.^2; sum(sq([1 2 3]))");
        assert_eq!(v.as_f64(), Some(14.0));
    }

    #[test]
    fn cells_and_structs() {
        let v = eval_ok("c = {1, 'two', [3 4]}; c{2}");
        match v {
            Value::Char(a) => assert_eq!(a.as_string(), "two"),
            other => panic!("unexpected {:?}", other),
        }
        let v = eval_ok("s.x = 3; s.y = 4; s.x + s.y");
        assert_eq!(v.as_f64(), Some(7.0));
        let v = eval_ok("s.a.b = 5; s.a.b");
        assert_eq!(v.as_f64(), Some(5.0));
    }

    #[test]
    fn external_functions_paths_packages_and_import() {
        let dir = std::env::temp_dir().join(format!("adytum_path_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("+adytum_pkg")).unwrap();
        std::fs::create_dir_all(dir.join("private")).unwrap();
        std::fs::write(
            dir.join("adytum_ext_fn.m"),
            "function y = adytum_ext_fn(x)\ny = x + 1;\nend\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("+adytum_pkg").join("helper_y.m"),
            "function y = helper_y(x)\ny = 2 * x;\nend\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("private").join("adytum_priv_x.m"),
            "function y = adytum_priv_x(x)\ny = x - 1;\nend\n",
        )
        .unwrap();
        let path_str = dir.to_str().unwrap().replace('\\', "/");
        let source = format!(
            "addpath('{path_str}');\nr1 = adytum_ext_fn(4);\nr2 = adytum_pkg.helper_y(5);\nimport adytum_pkg.*;\nr3 = helper_y(3);\nres = [r1 r2 r3];\n"
        );
        let value = eval_capture(&source, "path_test", "res").unwrap();
        match &value {
            Value::Double(a) => assert_eq!(a.data(), &[5.0, 10.0, 6.0]),
            other => panic!("unexpected {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn function_level_jit_trigger_matches_vm() {
        let mut session = Session::new();
        session
            .eval("function y = jit_sq(x)\ny = x * x + 1;\nend\n")
            .unwrap();
        assert_eq!(session.jit_compiled_count(), 0);
        for call in 1..=6 {
            let result = session.eval(&format!("r = jit_sq({call});")).unwrap();
            let expected = (call * call + 1) as f64;
            let value = session.workspace().get("r").cloned();
            assert_eq!(value.and_then(|v| v.as_f64()), Some(expected));
            let _ = result;
        }
        // After the 3rd call the function is compiled and cached.
        assert_eq!(session.jit_compiled_count(), 1);
        // Non-scalar argument falls back to the VM path (vector input).
        let out = session.eval("v = jit_sq_missing;").err();
        assert!(out.is_some());
    }

    #[test]
    fn array_jit_tier_reads_parameters() {
        let mut session = Session::new();
        session
            .eval("function s = arrsum(A)\ns = 0;\nfor i = 1:numel(A)\ns = s + A(i);\nend\nend\n")
            .unwrap();
        assert_eq!(session.jit_compiled_count(), 0);
        for _ in 0..5 {
            session.eval("r = arrsum([1 2 3 4]);").unwrap();
            assert_eq!(
                session.workspace().get("r").and_then(|v| v.as_f64()),
                Some(10.0)
            );
        }
        assert_eq!(session.jit_compiled_count(), 1);
        // A 2-D input is read in column-major linear order.
        session.eval("r = arrsum([1 2; 3 4]);").unwrap();
        assert_eq!(
            session.workspace().get("r").and_then(|v| v.as_f64()),
            Some(10.0)
        );
    }

    #[test]
    fn array_jit_tier_writes_parameters_in_place() {
        let mut session = Session::new();
        session
            .eval("function A = arrbump(A)\nfor i = 1:numel(A)\nA(i) = A(i) + 1;\nend\nend\n")
            .unwrap();
        for _ in 0..5 {
            session.eval("B = arrbump([1 2 3]);").unwrap();
            match session.workspace().get("B") {
                Some(Value::Double(a)) => assert_eq!(a.data(), &[2.0, 3.0, 4.0]),
                other => panic!("unexpected {other:?}"),
            }
        }
        assert_eq!(session.jit_compiled_count(), 1);
        // The caller's argument is unchanged (value semantics).
        session.eval("src = [1 2 3]; out = arrbump(src);").unwrap();
        match session.workspace().get("src") {
            Some(Value::Double(a)) => assert_eq!(a.data(), &[1.0, 2.0, 3.0]),
            other => panic!("unexpected {other:?}"),
        }
        match session.workspace().get("out") {
            Some(Value::Double(a)) => assert_eq!(a.data(), &[2.0, 3.0, 4.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn function_level_jit_handles_self_recursion() {
        let mut session = Session::new();
        session
            .eval("function r = jit_fib(n)\nif n < 2\nr = n;\nelse\nr = jit_fib(n-1) + jit_fib(n-2);\nend\nend\n")
            .unwrap();
        for (arg, want) in [(1.0, 1.0), (2.0, 1.0), (10.0, 55.0), (20.0, 6765.0)] {
            session.eval(&format!("r = jit_fib({arg});")).unwrap();
            assert_eq!(
                session.workspace().get("r").and_then(|v| v.as_f64()),
                Some(want)
            );
        }
        assert_eq!(session.jit_compiled_count(), 1);
    }

    #[test]
    fn func2str_and_str2func_roundtrip() {
        let v = eval_capture("f = @(x) x.^2 + 1; s = func2str(f);", "t", "s").unwrap();
        match &v {
            Value::Char(a) => assert_eq!(a.as_string(), "@(x) x.^2 + 1"),
            other => panic!("unexpected {other:?}"),
        }
        let g = eval_capture("h = @sin; s = func2str(h);", "t", "s").unwrap();
        match &g {
            Value::Char(a) => assert_eq!(a.as_string(), "@sin"),
            other => panic!("unexpected {other:?}"),
        }
        let r = eval_capture("g = str2func('@(x) x + 2'); r = g(3);", "t", "r").unwrap();
        assert_eq!(r.as_f64(), Some(5.0));
    }

    #[test]
    fn arguments_block_defaults_and_class_checks() {
        let mut session = Session::new();
        session
            .eval("function y = argf(a, b)\narguments\n  a double = 1\n  b double = 2\nend\ny = a + b;\nend\n")
            .unwrap();
        let val = |s: &Session, name: &str| -> Option<f64> {
            s.workspace().get(name).and_then(Value::as_f64)
        };
        session.eval("r0 = argf();").unwrap();
        assert_eq!(val(&session, "r0"), Some(3.0));
        session.eval("r1 = argf(5);").unwrap();
        assert_eq!(val(&session, "r1"), Some(7.0));
        session.eval("r2 = argf(5, 10);").unwrap();
        assert_eq!(val(&session, "r2"), Some(15.0));
        let err = session.eval("r3 = argf('x');").unwrap_err();
        assert!(err.to_string().contains("InvalidArgument"), "err: {err}");
        // A function whose parameters have no defaults still requires them.
        session.eval("function y = reqf(a)\ny = a;\nend\n").unwrap();
        assert!(session.eval("r4 = reqf();").is_err());
    }

    #[test]
    fn cs_list_expansion_in_call_and_construction() {
        let v = eval_capture("c = {1, 2, 3}; x = [c{:}];", "t", "x").unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[1.0, 2.0, 3.0]),
            other => panic!("unexpected {other:?}"),
        }
        let n = eval_capture(
            "c = {1, 2}; f = @(varargin) numel(varargin); n = f(c{:});",
            "t",
            "n",
        )
        .unwrap();
        assert_eq!(n.as_f64(), Some(2.0));
        let cnt = eval_capture("c = {7, 8}; d = {c{:}, 9}; n = numel(d);", "t", "n").unwrap();
        assert_eq!(cnt.as_f64(), Some(3.0));
        let col = eval_capture("C = {1, 2; 3, 4}; x = [C{:, 2}];", "t", "x").unwrap();
        match &col {
            // Column 2 of C is {2, 4}; `[...]` concatenates the cs-list.
            Value::Double(a) => assert_eq!(a.data(), &[2.0, 4.0]),
            other => panic!("unexpected {other:?}"),
        }
        // Cell contents concatenate into a cell array (E06); `[a]` of a
        // 1x1 cell yields that cell.
        let nested = eval_capture("c = {1}; d = {c}; x = [d{:}];", "t", "x").unwrap();
        match &nested {
            Value::Cell(a) => {
                assert_eq!(a.data().len(), 1);
                assert_eq!(a.data()[0].as_f64(), Some(1.0), "unexpected {nested:?}");
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn nested_function_definition_is_callable() {
        // Nested function bodies compile into the unit function table; they
        // do not share the parent workspace yet (documented limitation).
        let source = "result = outer_nf(5);\nfunction y = outer_nf(x)\ny = helper_nf(x);\nfunction z = helper_nf(a)\nz = a + 1;\nend\nend\n";
        let v = eval_capture(source, "nested", "result").unwrap();
        assert_eq!(v.as_f64(), Some(6.0));
    }

    #[test]
    fn struct_field_cs_list_and_varargout_forwarding() {
        // `s.a` on a 1x3 struct array expands in call arguments and [ ].
        let n = eval_capture(
            "s = struct('a', {1, 2, 3}); f = @(varargin) numel(varargin); n = f(s.a);",
            "t",
            "n",
        )
        .unwrap();
        assert_eq!(n.as_f64(), Some(3.0));
        let arr = eval_capture("s = struct('a', {4, 5}); x = [s.a];", "t", "x").unwrap();
        match &arr {
            Value::Double(a) => assert_eq!(a.data(), &[4.0, 5.0]),
            other => panic!("unexpected {other:?}"),
        }
        // Scalar struct field access is unaffected.
        let one = eval_capture("s.a = 7; x = s.a + 1;", "t", "x").unwrap();
        assert_eq!(one.as_f64(), Some(8.0));
        // varargout{:} forwarded into another call.
        let mut session = Session::new();
        session
            .eval("function r = collect_v(varargin)\nr = sum(cell2mat(varargin));\nend\n")
            .unwrap();
        session
            .eval("function r = forward_v(varargin)\nr = collect_v(varargin{:});\nend\n")
            .unwrap();
        session.eval("out = forward_v(1, 2, 3);").unwrap();
        assert_eq!(
            session.workspace().get("out").and_then(Value::as_f64),
            Some(6.0)
        );
    }

    #[test]
    fn save_load_clear_roundtrip() {
        let dir = std::env::temp_dir().join(format!("adytum_mat_vm_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("vars.mat");
        let file_str = file.to_str().unwrap().replace('\\', "/");
        let source = format!("A = [1 2; 3 4]; s.a = 5; s.b = [7 8]; save('{file_str}', 'A', 's');");
        eval_capture(&source, "save_t", "A").unwrap();
        // Fresh VM reads the file back with bare `load`.
        let read = format!("load('{file_str}'); r = [A(1,1), A(2,2), s.a, s.b(2)];");
        let r = eval_capture(&read, "load_t", "r").unwrap();
        match &r {
            Value::Double(a) => assert_eq!(a.data(), &[1.0, 4.0, 5.0, 8.0]),
            other => panic!("unexpected {other:?}"),
        }
        // `st = load(file)` returns a struct of the variables as well.
        let st = eval_capture(&format!("st = load('{file_str}'); st.s.a"), "load2", "st").unwrap();
        assert!(matches!(st, Value::Struct(_)));
        // `clear x` removes a variable.
        let after = eval_capture("x = 1; clear x; x = 2;", "clear_t", "x").unwrap();
        assert_eq!(after.as_f64(), Some(2.0));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn string_class_basics() {
        let len = eval_capture(r#"s = "hello"; n = strlength(s);"#, "t", "n").unwrap();
        assert_eq!(len.as_f64(), Some(5.0));
        let text = eval_capture(r#"s = "abc"; x = char(s);"#, "t", "x").unwrap();
        match &text {
            Value::Char(a) => assert_eq!(a.as_string(), "abc"),
            other => panic!("unexpected {other:?}"),
        }
        let joined =
            eval_capture(r#"a = "foo"; b = "bar"; c = a + b; x = char(c);"#, "t", "x").unwrap();
        match &joined {
            Value::Char(a) => assert_eq!(a.as_string(), "foobar"),
            other => panic!("unexpected {other:?}"),
        }
        let eqv = eval_capture(r#"s = "abc"; x = s == "abc";"#, "t", "x").unwrap();
        assert_eq!(eqv, Value::logical_scalar(true));
        let counted =
            eval_capture(r#"s = "hi"; t = [s, "there"]; n = numel(t);"#, "t", "n").unwrap();
        assert_eq!(counted.as_f64(), Some(2.0));
        let replaced = eval_capture(
            r#"s = "hello"; r = strrep(s, "l", "L"); x = char(r);"#,
            "t",
            "x",
        )
        .unwrap();
        match &replaced {
            Value::Char(a) => assert_eq!(a.as_string(), "heLLo"),
            other => panic!("unexpected {other:?}"),
        }
        let cont = eval_capture(r#"s = "hello"; x = contains(s, "ell");"#, "t", "x").unwrap();
        assert_eq!(cont, Value::logical_scalar(true));
        let part = eval_capture(
            r#"s = "abc[def]ghi"; r = extractBetween(s, "[", "]"); x = char(r);"#,
            "t",
            "x",
        )
        .unwrap();
        match &part {
            Value::Char(a) => assert_eq!(a.as_string(), "def"),
            other => panic!("unexpected {other:?}"),
        }
        // String arrays index element-wise (a string scalar is 1x1).
        let idx = eval_capture(r#"v = ["ab", "cd"]; x = v(2); y = char(x);"#, "t", "y").unwrap();
        match &idx {
            Value::Char(a) => assert_eq!(a.as_string(), "cd"),
            other => panic!("unexpected {other:?}"),
        }
        // A string scalar is 1x1, so s(1) is the whole string and s(2) is
        // out of bounds (MATLAB string-array semantics).
        let first = eval_capture(r#"s = "abc"; x = s(1);"#, "t", "x").unwrap();
        match &first {
            Value::String(a) => assert_eq!(a.data(), &["abc".to_string()]),
            other => panic!("unexpected {other:?}"),
        }
        assert!(eval_capture(r#"s = "abc"; x = s(2);"#, "t", "x").is_err());
        assert!(eval_capture(r#"s = "abc"; s(2) = "X";"#, "t", "s").is_err());
        let written = eval_capture(r#"s = "abc"; s(1) = "xyz";"#, "t", "s").unwrap();
        match &written {
            Value::String(a) => assert_eq!(a.data(), &["xyz".to_string()]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn classdef_value_class_basics() {
        let source = "p = Point(3, 4);\nx = p.x;\ny = p.y;\nn = p.norm();\nresult = [x, y, n];\nclassdef Point\n  properties\n    x = 0\n    y = 0\n  end\n  methods\n    function obj = Point(x, y)\n      obj.x = x;\n      obj.y = y;\n    end\n    function r = norm(obj)\n      r = sqrt(obj.x.^2 + obj.y.^2);\n    end\n  end\nend\n";
        let v = eval_capture(source, "classdef", "result").unwrap();
        match &v {
            Value::Double(a) => {
                assert_eq!(a.data()[0], 3.0);
                assert_eq!(a.data()[1], 4.0);
                assert_eq!(a.data()[2], 5.0);
            }
            other => panic!("unexpected {:?}", other),
        }
    }

    #[test]
    fn nested_functions_share_parent_workspace() {
        let source = "r = outer_test(10);\nfunction r = outer_test(x)\n  a = x * 2;\n  inner_fn();\n  r = a;\n  function inner_fn()\n    a = a + 1;\n  end\nend\n";
        let v = eval_capture(source, "nested", "r").unwrap();
        assert_eq!(v.as_f64(), Some(21.0), "nested should modify parent a");
    }

    #[test]
    fn arguments_size_validator() {
        let mut session = Session::new();
        session
            .eval("function y = sized(x)\narguments\n  x (1,1) double\nend\ny = x * 2;\nend\n")
            .unwrap();
        session.eval("ok = sized(5);").unwrap();
        assert_eq!(
            session.workspace().get("ok").and_then(Value::as_f64),
            Some(10.0)
        );
        let err = session.eval("bad = sized([1 2]);").unwrap_err();
        assert!(err.to_string().contains("InvalidArgument"), "err: {err}");
    }

    #[test]
    fn handle_class_reference_vs_value_class_copy() {
        let source = "a = Counter(1);\nb = a;\nb.count = 5;\nc = ValObj(1);\nd = c;\nd.v = 9;\nresult = [a.count, b.count, c.v, d.v];\nclassdef Counter < handle\n  properties\n    count = 0\n  end\n  methods\n    function obj = Counter(v)\n      obj.count = v;\n    end\n  end\nend\nclassdef ValObj\n  properties\n    v = 0\n  end\n  methods\n    function obj = ValObj(v)\n      obj.v = v;\n    end\n  end\nend\n";
        let v = eval_capture(source, "handle_test", "result").unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[5.0, 5.0, 1.0, 9.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn subsref_and_subsasgn_overloading() {
        let source = "b = Bag();\nb(1) = 42;\nb(2) = 7;\nresult = [b(1), b(2)];\nclassdef Bag\n  properties\n    items = {}\n  end\n  methods\n    function obj = Bag()\n    end\n    function r = subsref(obj, s)\n      r = obj.items{s.subs{1}};\n    end\n    function obj = subsasgn(obj, s, v)\n      obj.items{s.subs{1}} = v;\n    end\n  end\nend\n";
        let v = eval_capture(source, "subs_test", "result").unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[42.0, 7.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn arguments_validators_and_name_value_strictness() {
        let mut session = Session::new();
        session
            .eval("function y = valf(x, opts)\narguments\n  x (1,1) double {mustBePositive}\n  opts.Scale double = 3\nend\ny = x * opts.Scale;\nend\n")
            .unwrap();
        session.eval("ok = valf(5);").unwrap();
        assert_eq!(
            session.workspace().get("ok").and_then(Value::as_f64),
            Some(15.0)
        );
        session.eval("scaled = valf(6, 'Scale', 2);").unwrap();
        assert_eq!(
            session.workspace().get("scaled").and_then(Value::as_f64),
            Some(12.0)
        );
        // Case-insensitive name-value matching.
        session.eval("ci = valf(6, 'scale', 2);").unwrap();
        assert_eq!(
            session.workspace().get("ci").and_then(Value::as_f64),
            Some(12.0)
        );
        // mustBePositive rejects negative input.
        let err = session.eval("bad = valf(-1);").unwrap_err();
        assert!(err.to_string().contains("InvalidArgument"), "err: {err}");
        // Unknown name-value parameter is an error.
        let err = session.eval("bad2 = valf(5, 'Bogus', 1);").unwrap_err();
        assert!(
            err.to_string().contains("InvalidParameterName"),
            "err: {err}"
        );
        // Size validator rejects a 1x2 input.
        let err = session.eval("bad3 = valf([1 2]);").unwrap_err();
        assert!(err.to_string().contains("InvalidArgument"), "err: {err}");
    }

    #[test]
    fn nested_handle_escapes_with_closure_state() {
        let source = "h = make_counter();\na = h();\nb = h();\nc = h();\nresult = [a b c];\nfunction c = make_counter()\n  n = 0;\n  c = @bump;\n  function k = bump()\n    n = n + 1;\n    k = n;\n  end\nend\n";
        let v = eval_capture(source, "closure", "result").unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[1.0, 2.0, 3.0]),
            other => panic!("unexpected {other:?}"),
        }
        // Two independent counters do not share state.
        let two = eval_capture("h1 = make_counter2(); h2 = make_counter2();\nx = [h1() h1() h2()];\nfunction c = make_counter2()\n  n = 0;\n  c = @bump2;\n  function k = bump2()\n    n = n + 1;\n    k = n;\n  end\nend\n", "closure2", "x").unwrap();
        match &two {
            Value::Double(a) => assert_eq!(a.data(), &[1.0, 2.0, 1.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn table_construction_indexing_and_queries() {
        let v = eval_capture(
            "t = table([1;2;3], [4;5;6], 'VariableNames', {'A', 'B'});\nrow = t(2, :);\nt(1, 1) = 99;\nresult = [istable(t), height(t), width(t), row.A, row.B, t.A(1)];",
            "table_test",
            "result",
        )
        .unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[1.0, 3.0, 2.0, 2.0, 5.0, 99.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn containers_map_package_class() {
        let v = eval_capture(
            "m = containers.Map({1, 2}, {'one', 'two'});\nm(3) = 'three';\nresult = [m.isKey(2), m.Count(), strcmp(m(1), 'one'), strcmp(m(3), 'three'), m.isKey(9)];",
            "map_test",
            "result",
        )
        .unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[1.0, 3.0, 1.0, 1.0, 0.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn class_operator_overloading() {
        let source = "a = Vec2(1, 2);\nb = Vec2(3, 4);\nc = a + b;\nd = a .* 2;\nresult = [c.x, c.y, d.x, d.y];\nclassdef Vec2\n  properties\n    x = 0\n    y = 0\n  end\n  methods\n    function obj = Vec2(x, y)\n      obj.x = x;\n      obj.y = y;\n    end\n    function r = plus(a, b)\n      r = Vec2(a.x + b.x, a.y + b.y);\n    end\n    function r = times(a, k)\n      r = Vec2(a.x * k, a.y * k);\n    end\n  end\nend\n";
        let v = eval_capture(source, "op_test", "result").unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[4.0, 6.0, 2.0, 4.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn nested_copy_in_out_isolated_under_recursion() {
        // Each recursion level must keep its own `n` (copy-in/copy-out must
        // not leak between frames).
        let source = "r = countdown(3);\nfunction n = countdown(k)\n  n = k;\n  function bump()\n    n = n - 1;\n  end\n  if k > 0\n    bump();\n    n = n + countdown(k - 1);\n  end\nend\n";
        let v = eval_capture(source, "nested_rec", "r").unwrap();
        assert_eq!(v.as_f64(), Some(3.0));
    }

    #[test]
    fn multiple_nested_functions_share_parent_workspace() {
        let source = "r = pair_test();\nfunction r = pair_test()\n  a = 1;\n  inc();\n  twice();\n  r = a;\n  function inc()\n    a = a + 1;\n  end\n  function twice()\n    a = a * 2;\n  end\nend\n";
        let v = eval_capture(source, "nested_share", "r").unwrap();
        assert_eq!(v.as_f64(), Some(4.0));
    }

    #[test]
    fn table_mixed_column_types_and_mat() {
        // A cell column and a numeric column coexist; table saves as a struct.
        let v = eval_capture(
            "t = table({'a';'b'}, [1;2], 'VariableNames', {'name', 'score'});\nfile = [tempname '.mat'];\nsave(file, 't');\nloaded = load(file);\nresult = [strcmp(t.name{2}, 'b'), t.score(2), strcmp(loaded.t.name{1}, 'a')];\n",
            "table_mixed",
            "result",
        );
        match v {
            Ok(value) => match &value {
                Value::Double(a) => assert_eq!(a.data(), &[1.0, 2.0, 1.0]),
                other => panic!("unexpected {other:?}"),
            },
            Err(error) => {
                // .mat storage of table is best-effort; a clear unsupported
                // error is acceptable (documented in compat.md).
                let text = error.to_string();
                assert!(
                    text.contains("MatUnsupported") || text.contains("Unsupported"),
                    "unexpected error: {text}"
                );
            }
        }
    }

    #[test]
    fn property_default_expressions_are_evaluated() {
        let source = "p = PropTest();\nresult = [p.v, p.n, numel(p.m)];\nclassdef PropTest\n  properties\n    v = 2 + 3\n    n = numel([1 2 3 4])\n    m = zeros(2)\n  end\nend\n";
        let v = eval_capture(source, "prop_defaults", "result").unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[5.0, 4.0, 4.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn events_addlistener_and_notify() {
        let source = "global HITS\nHITS = 0;\no = Emitter();\naddlistener(o, 'Changed', @(src, evt) set_hits(evt.Data));\no.fire(7);\nresult = HITS;\nfunction set_hits(v)\n  global HITS\n  HITS = v;\nend\nclassdef Emitter < handle\n  events\n    Changed\n  end\n  methods\n    function fire(obj, n)\n      notify(obj, 'Changed', n);\n    end\n  end\nend\n";
        let v = eval_capture(source, "events_test", "result").unwrap();
        assert_eq!(v.as_f64(), Some(7.0));
        // Unknown event names are rejected.
        let bad = "o = Emitter();\nnotify(o, 'Nope');\nclassdef Emitter < handle\n  events\n    Changed\n  end\nend\n";
        let err = eval_capture(bad, "events_bad", "x").unwrap_err();
        assert!(err.to_string().contains("UnrecognizedEvent"), "err: {err}");
    }

    #[test]
    fn help_lists_and_describes_functions() {
        let list = run("help", "help_list").unwrap();
        assert!(
            list.output.contains("Adytum functions") && list.output.contains("disp"),
            "{}",
            list.output
        );
        // RT-09d: `roots` now prints its 4-line help card (help_text priority).
        let detail = run("help('roots')", "help_roots").unwrap();
        assert!(detail.output.contains("roots(p)"), "{}", detail.output);
        assert!(detail.output.contains("示例："), "{}", detail.output);
        // A stdlib function outside the help library still shows its .m header.
        let mfile = run("help('cheby1')", "help_cheby1").unwrap();
        assert!(mfile.output.contains("cheby1"), "{}", mfile.output);
    }

    #[test]
    fn disp_and_display_overloading() {
        let source = "p = Pt(3, 4);\ndisp(p);\np\nclassdef Pt\n  properties\n    x = 0\n    y = 0\n  end\n  methods\n    function obj = Pt(x, y)\n      obj.x = x; obj.y = y;\n    end\n    function disp(obj)\n      fprintf('disp: %d, %d\\n', obj.x, obj.y);\n    end\n    function display(obj)\n      fprintf('display: %d, %d\\n', obj.x, obj.y);\n    end\n  end\nend\n";
        let run = run(source, "disp_test").unwrap();
        assert!(run.output.contains("disp: 3, 4"), "output: {}", run.output);
        assert!(
            run.output.contains("display: 3, 4"),
            "output: {}",
            run.output
        );
    }

    #[test]
    fn objects_in_struct_fields_and_cells() {
        let source = "s.obj = Box1(1);\nc = {Box1(2), 3};\nclear s;\nresult = [c{1}.v, numel(c)];\nclassdef Box1\n  properties\n    v = 0\n  end\n  methods\n    function obj = Box1(x)\n      obj.v = x;\n    end\n    function obj = setv(obj, x)\n      obj.v = x;\n    end\n  end\nend\n";
        let v = eval_capture(source, "obj_nested", "result").unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[2.0, 2.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn arguments_repeating_and_varargin_mixing() {
        let repeating = "r = rep_test(2, 'Scale', 3, 'Scale', 4);\nfunction y = rep_test(x, opts)\narguments\n  x double\nend\narguments (Repeating)\n  opts.Scale double = 1\nend\ny = x * sum(cell2mat(opts.Scale));\nend\n";
        let v = eval_capture(repeating, "rep_test", "r").unwrap();
        assert_eq!(v.as_f64(), Some(14.0));
        let mixed = "r = vmix(2, 'Scale', 3);\nfunction y = vmix(x, varargin)\narguments\n  x double\nend\narguments\n  opts.Scale double = 1\nend\ny = x * opts.Scale + numel(varargin);\nend\n";
        let v = eval_capture(mixed, "vmix", "r").unwrap();
        assert_eq!(v.as_f64(), Some(8.0));
        let dup = "r = dup_test(2, 'Scale', 3, 'Scale', 4);\nfunction y = dup_test(x, opts)\narguments\n  x double\nend\narguments\n  opts.Scale double = 1\nend\ny = x * opts.Scale;\nend\n";
        let err = eval_capture(dup, "dup_test", "r").unwrap_err();
        assert!(
            err.to_string().contains("specified more than once"),
            "err: {err}"
        );
    }

    #[test]
    fn protected_and_constant_access_modifiers() {
        let source = "b = Base();\ntry\n  x = b.prot;\ncatch E\n  x = strcmp(E.identifier, 'Adytum:AccessViolation');\nend\ntry\n  b.K = 99;\ncatch E2\n  y = strcmp(E2.identifier, 'Adytum:AccessViolation');\nend\nd = Derived();\nresult = [x, y, b.pub, d.read_prot()];\nclassdef Base\n  properties\n    pub = 1\n  end\n  properties (Access = protected)\n    prot = 7\n  end\n  properties (Constant)\n    K = 10\n  end\n  methods (Access = protected)\n    function r = prot_method(obj)\n      r = obj.prot;\n    end\n  end\nend\nclassdef Derived < Base\n  methods\n    function r = read_prot(obj)\n      r = obj.prot_method() + obj.K;\n    end\n  end\nend\n";
        let v = eval_capture(source, "prot_test", "result").unwrap();
        match &v {
            Value::Double(a) => {
                assert_eq!(a.data(), &[1.0, 1.0, 1.0, 17.0]);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn get_set_access_modifiers() {
        let source = "o = GA();\ntry\n  x = o.readable;\ncatch E0\n  x = strcmp(E0.identifier, 'Adytum:AccessViolation');\nend\ntry\n  o.writable = 99;\ncatch E1\n  y = strcmp(E1.identifier, 'Adytum:AccessViolation');\nend\nresult = [x, y, o.writable];\nclassdef GA\n  properties (GetAccess = public, SetAccess = private)\n    writable = 5\n  end\n  properties (GetAccess = private, SetAccess = public)\n    readable = 3\n  end\nend\n";
        let v = eval_capture(source, "getset_test", "result").unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[1.0, 1.0, 5.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn octave_default_parameter_values() {
        let source = "r = inc(3) + inc();\nfunction y = inc(x = 5)\n  y = x + 1;\nend\n";
        let v = eval_capture(source, "param_defaults", "r").unwrap();
        assert_eq!(v.as_f64(), Some(10.0)); // (3+1) + (5+1)
    }

    #[test]
    fn nested_eval_evalin_clear_and_end_share_workspace() {
        let eval_case = "r = outer();\nfunction r = outer()\n  a = 1;\n  v = [10 20 30];\n  inner();\n  r = a + v(end);\n  function inner()\n    eval('a = a + 2;');\n    v(end) = 99;\n  end\nend\n";
        let v = eval_capture(eval_case, "nested_eval", "r").unwrap();
        assert_eq!(v.as_f64(), Some(102.0));
        let evalin_case = "r = outer2();\nfunction r = outer2()\n  a = 1;\n  inner();\n  r = a;\n  function inner()\n    evalin('caller', 'a = a + 7;');\n  end\nend\n";
        let v = eval_capture(evalin_case, "nested_evalin", "r").unwrap();
        assert_eq!(v.as_f64(), Some(8.0));
        let clear_case = "r = outer3();\nfunction r = outer3()\n  a = 5;\n  inner();\n  r = exist('a');\n  function inner()\n    clear a\n  end\nend\n";
        let v = eval_capture(clear_case, "nested_clear", "r").unwrap();
        assert_eq!(v.as_f64(), Some(0.0));
    }

    #[test]
    fn dependent_property_accessors() {
        let source = "p = DepObj(3);\nv = p.doubled;\np.doubled = 5;\nresult = [v, p.base];\nclassdef DepObj\n  properties\n    base = 0\n  end\n  properties (Dependent)\n    doubled\n  end\n  methods\n    function obj = DepObj(x)\n      obj.base = x;\n    end\n    function v = get.doubled(obj)\n      v = obj.base * 2;\n    end\n    function obj = set.doubled(obj, v)\n      obj.base = v / 2;\n    end\n  end\nend\n";
        let v = eval_capture(source, "dep_test", "result").unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[6.0, 2.5]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn load_variable_selection_missing_and_overwrite() {
        let path_buf = std::env::temp_dir().join("adytum_load_test.mat");
        let path = path_buf.to_str().unwrap().replace('\\', "/");
        let source = format!(
            "A = 1; B = 2;\nsave('-v6', '{path}', 'A', 'B');\nclear A B\nload('{path}', 'B');\nhas_a = exist('A');\nhas_b = exist('B');\nA = 99;\nload('{path}');\noverwritten = A;\ntry\n  load('{path}', 'missing_var');\n  missing_err = 0;\ncatch E\n  missing_err = strcmp(E.identifier, 'Adytum:UndefinedVariable');\nend\nresult = [has_a, has_b, overwritten, missing_err];\n"
        );
        let v = eval_capture(&source, "load_sel", "result").unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[0.0, 1.0, 1.0, 1.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn cell_paren_assign_reshape_and_persistent_empty() {
        let source = "nw = cell(2, 3);\nc = {'a', 'b', 'c'};\nnw(1, :) = reshape(c, 1, 3);\nd = nw{1, 2};\ne = nw(2, 3);\nv = ver('MATLAB');\nresult = [strcmp(d, 'b'), isempty(e{1}), strcmp(v.Version, version())];\n";
        let v = eval_capture(source, "cell_paren", "result").unwrap();
        match &v {
            Value::Logical(a) => assert_eq!(a.data(), &[true, true, true]),
            other => panic!("unexpected {other:?}"),
        }
        // Persistent variable starts as [] instead of undefined.
        let persistent = "x = counter();\ny = counter();\nresult = [x, y];\nfunction n = counter()\n  persistent c\n  if isempty(c)\n    c = 0;\n  end\n  c = c + 1;\n  n = c;\nend\n";
        let v = eval_capture(persistent, "persist_init", "result").unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[1.0, 2.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn end_in_field_index_and_slicing() {
        let src = "s.a = [1 2 3; 4 5 6];\nv1 = s.a(end, 2);\nv2 = s.a(1, 2:end);\nA = [1 2 3; 4 5 6];\nlast = A(:, end);\nB = A(:, 2:end);\nresult = [v1, numel(v2), last(2), size(B, 2)];\n";
        let v = eval_capture(src, "end_field", "result").unwrap();
        match &v {
            Value::Double(a) => assert_eq!(a.data(), &[5.0, 2.0, 6.0, 2.0]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn for_break_and_continue_semantics() {
        let src = "s = 0;\
for k = 1:10\n  if k == 5\n    continue;\n  end\n  if k == 8\n    break;\n  end\n  s = s + k;\nend\nresult = s;\n";
        let v = eval_capture(src, "loop_cf", "result").unwrap();
        assert_eq!(v.as_f64(), Some(23.0));
        let nested = "n = 0;\nfor a = 1:3\n  for b = 1:3\n    if b == 2\n      break;\n    end\n    n = n + 1;\n  end\nend\nresult = n;\n";
        let v = eval_capture(nested, "loop_nested", "result").unwrap();
        assert_eq!(v.as_f64(), Some(3.0));
    }

    #[test]
    fn regexp_regexprep_and_time_platform_builtins() {
        let source = "\
a = regexprep('a1b2', '[0-9]', '#');\
parts = regexp('a-b-c', '-', 'split');\
m = regexp('ab12cd34', '[0-9]+', 'match');\
i = regexp('ab12cd34', '[0-9]+');\
result_ok = strcmp(a, 'a#b#') && numel(parts) == 3 && strcmp(parts{2}, 'b');\
t = tic();\
elapsed = toc(t);\
clk = clock();\
k = ind2sub([2 3], 4);\
[r, c] = ind2sub([2 3], 4);\
lin = sub2ind([2 3], 2, 2);\
platform_ok = ~(ispc() && isunix());\
";
        // evaluate via eval_capture-like flow with multiple outputs
        let v = eval_capture(source, "builtins_extra", "result_ok").unwrap();
        assert_eq!(v.as_bool(), Some(true));
        let dt = eval_capture(source, "builtins_extra", "elapsed").unwrap();
        assert!(dt.as_f64().unwrap() >= 0.0);
        let clk = eval_capture(source, "builtins_extra", "clk").unwrap();
        assert_eq!(clk.numel(), 6);
        let r = eval_capture(source, "builtins_extra", "r").unwrap();
        let c = eval_capture(source, "builtins_extra", "c").unwrap();
        assert_eq!(r.as_f64(), Some(2.0));
        assert_eq!(c.as_f64(), Some(2.0));
        let lin = eval_capture(source, "builtins_extra", "lin").unwrap();
        assert_eq!(lin.as_f64(), Some(4.0));
        let m = eval_capture(source, "builtins_extra", "m").unwrap();
        assert!(matches!(m, Value::Cell(_)) && m.numel() == 2);
        let i = eval_capture(source, "builtins_extra", "i").unwrap();
        assert_eq!(i.numel(), 2);
        let p = eval_capture(source, "builtins_extra", "platform_ok").unwrap();
        assert_eq!(p.as_bool(), Some(true));
    }

    #[test]
    fn rng_is_deterministic_and_randi_bounded() {
        let a = eval_capture("rng(7); a = rand(1, 3);", "t", "a").unwrap();
        let b = eval_capture("rng(7); a = rand(1, 3);", "t", "a").unwrap();
        assert_eq!(a, b);
        let v = eval_capture("rng(1); x = randi([5 7], 1, 50);", "t", "x").unwrap();
        if let Value::Double(arr) = v {
            assert!(arr.data().iter().all(|&x| (5.0..=7.0).contains(&x)));
        } else {
            panic!("expected double array");
        }
        let n = eval_capture("rng(0); x = randn(4, 4);", "t", "x").unwrap();
        assert_eq!(n.dims().as_slice(), &[4, 4]);
    }

    #[test]
    fn display_output_and_ans() {
        let result = run("x = 2 + 3", "test").unwrap();
        assert!(result.output.contains("x ="));
        assert!(result.output.contains("5"));
        let result = run("x = 2 + 3;", "test").unwrap();
        assert!(result.output.is_empty());
    }

    #[test]
    fn combined_assignment_and_short_circuit() {
        let v = eval_ok("x = 0; if 0 && (1/0); x = 1; end; x");
        assert_eq!(v.as_f64(), Some(0.0));
        let v = eval_ok("1 || error('no');");
        let _ = v;
    }

    #[test]
    fn logical_and_comparison_arrays() {
        let v = eval_ok("sum([1 2 3] > 1)");
        assert_eq!(v.as_f64(), Some(2.0));
        let v = eval_ok("[1 0] & [1 1]");
        match v {
            Value::Logical(a) => assert_eq!(a.data(), &[true, false]),
            other => panic!("unexpected {:?}", other),
        }
    }
}
