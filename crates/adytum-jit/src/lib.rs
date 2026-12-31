//! Optional Cranelift JIT fast path for scalar Adytum bytecode (M5).
//!
//! Supported subset: `Const(Double scalar)`, `Load`, `Store`, `Pop`,
//! arithmetic and comparison `Bin` ops, `Un(Neg)`, `Jump`, `JumpIfFalse` and
//! `Halt` over scalar variables and up to four `f64` parameters. Branches and
//! while-style loops are translated with one Cranelift block per jump target.
//! `for` loops over a scalar range (`a:b` / `a:step:b` via `Bin(Colon)` /
//! `Colon3` feeding `LoopInit`) are lowered to a Cranelift counter with a
//! back-edge at `LoopNext`; empty ranges skip the body. Array operations and
//! `for` loops over non-scalar iterables stay on the VM.
//!
//! Eligibility is deliberately narrow: a function body made only of
//! `Const(Double scalar)`, `Load`, `Store`, `Bin(+ - * /)` (and the
//! element-wise aliases/comparisons), `Un(Neg)`, `Pop`, `Jump`,
//! `JumpIfFalse`, scalar-range `Colon`/`Colon3` feeding
//! `LoopInit`/`LoopNext`, and `Halt` over scalar variables
//! and up to four `f64` parameters. Loads must refer to a parameter or to a
//! variable assigned earlier in the same straight-line body; functions that
//! declare globals/persistents are rejected. Anything else returns
//! [`JitResult::NotEligible`] and the VM interpreter stays the reference path.
//!
//! This crate is the single place allowed to use `unsafe` (the JIT call
//! boundary transmutes the finalised code pointer into an `extern "C"`
//! function); everything else in the workspace keeps
//! `unsafe_code = "forbid"`.

mod arrays;
pub use arrays::{JitArrayFunction, JitSlot, compile_arrays};

use adytum_core::{AdytumError, Value, rt_error};
use adytum_ir::{BinOp, FunctionCode, Insn, UnOp};

use cranelift::codegen::ir::UserFuncName;
use cranelift::codegen::settings::Configurable;
use cranelift::prelude::{
    AbiParam, FunctionBuilder, FunctionBuilderContext, InstBuilder, Value as CValue, Variable,
    settings, types,
};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

/// A compiled straight-line function: `extern "C" fn(f64...) -> f64`.
pub struct JitFunction {
    // Keeps the executable memory mapped for as long as the function lives.
    #[allow(dead_code)]
    module: JITModule,
    ptr: *const u8,
    nparams: usize,
}

impl JitFunction {
    /// Number of `f64` parameters this compiled function expects.
    pub fn nparams(&self) -> usize {
        self.nparams
    }

    /// Executes the compiled code with the given scalar arguments and returns
    /// the output variable's value. Returns `None` when the argument count
    /// does not match or exceeds the 4-parameter ABI table.
    pub fn run_with(&self, args: &[f64]) -> Option<f64> {
        if args.len() != self.nparams || self.nparams > 4 {
            return None;
        }
        // SAFETY: `ptr` is a finalised function of signature
        // `fn(f64, ...) -> f64` with `nparams` parameters, owned by
        // `self.module`, which lives at least as long as `self`.
        unsafe {
            match self.nparams {
                0 => {
                    let f = std::mem::transmute::<*const u8, extern "C" fn() -> f64>(self.ptr);
                    Some(f())
                }
                1 => {
                    let f = std::mem::transmute::<*const u8, extern "C" fn(f64) -> f64>(self.ptr);
                    Some(f(args[0]))
                }
                2 => {
                    let f =
                        std::mem::transmute::<*const u8, extern "C" fn(f64, f64) -> f64>(self.ptr);
                    Some(f(args[0], args[1]))
                }
                3 => {
                    let f = std::mem::transmute::<*const u8, extern "C" fn(f64, f64, f64) -> f64>(
                        self.ptr,
                    );
                    Some(f(args[0], args[1], args[2]))
                }
                _ => {
                    let f = std::mem::transmute::<
                        *const u8,
                        extern "C" fn(f64, f64, f64, f64) -> f64,
                    >(self.ptr);
                    Some(f(args[0], args[1], args[2], args[3]))
                }
            }
        }
    }

    /// Executes a zero-argument compiled function (test/bench helper).
    pub fn run(&self) -> f64 {
        self.run_with(&[])
            .expect("compiled function expects no arguments")
    }
}

/// Outcome of a JIT compilation attempt.
#[allow(clippy::large_enum_variant)]
pub enum JitResult {
    /// Compiled; run it for the value.
    Compiled(JitFunction),
    /// Compiled array-capable tier; run it over [`JitSlot`]s.
    CompiledArrays(JitArrayFunction),
    /// Not eligible (fall back to the VM); the reason is for diagnostics.
    NotEligible(String),
}

extern "C" fn adytum_math_sin(x: f64) -> f64 {
    x.sin()
}
extern "C" fn adytum_math_cos(x: f64) -> f64 {
    x.cos()
}
extern "C" fn adytum_math_tan(x: f64) -> f64 {
    x.tan()
}
extern "C" fn adytum_math_asin(x: f64) -> f64 {
    x.asin()
}
extern "C" fn adytum_math_acos(x: f64) -> f64 {
    x.acos()
}
extern "C" fn adytum_math_atan(x: f64) -> f64 {
    x.atan()
}
extern "C" fn adytum_math_exp(x: f64) -> f64 {
    x.exp()
}
extern "C" fn adytum_math_log(x: f64) -> f64 {
    x.ln()
}
extern "C" fn adytum_math_log10(x: f64) -> f64 {
    x.log10()
}
extern "C" fn adytum_math_log2(x: f64) -> f64 {
    x.log2()
}
extern "C" fn adytum_math_sinh(x: f64) -> f64 {
    x.sinh()
}
extern "C" fn adytum_math_cosh(x: f64) -> f64 {
    x.cosh()
}
extern "C" fn adytum_math_tanh(x: f64) -> f64 {
    x.tanh()
}
extern "C" fn adytum_math_atan2(y: f64, x: f64) -> f64 {
    y.atan2(x)
}
extern "C" fn adytum_math_hypot(a: f64, b: f64) -> f64 {
    a.hypot(b)
}
extern "C" fn adytum_math_power(a: f64, b: f64) -> f64 {
    a.powf(b)
}

extern "C" fn adytum_math_round(x: f64) -> f64 {
    x.round()
}
extern "C" fn adytum_math_fix(x: f64) -> f64 {
    x.trunc()
}
extern "C" fn adytum_math_sign(x: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else if x.is_nan() {
        f64::NAN
    } else {
        x / x.abs()
    }
}
extern "C" fn adytum_math_mod(x: f64, y: f64) -> f64 {
    if y == 0.0 { x } else { x - (x / y).floor() * y }
}
extern "C" fn adytum_math_rem(x: f64, y: f64) -> f64 {
    if y == 0.0 { x } else { x - (x / y).trunc() * y }
}

extern "C" fn adytum_math_isnan(x: f64) -> f64 {
    if x.is_nan() { 1.0 } else { 0.0 }
}
extern "C" fn adytum_math_isinf(x: f64) -> f64 {
    if x.is_infinite() { 1.0 } else { 0.0 }
}
extern "C" fn adytum_math_isfinite(x: f64) -> f64 {
    if x.is_finite() { 1.0 } else { 0.0 }
}

const MATH_ONE_ARG: [(&str, extern "C" fn(f64) -> f64); 19] = [
    ("sin", adytum_math_sin),
    ("cos", adytum_math_cos),
    ("tan", adytum_math_tan),
    ("asin", adytum_math_asin),
    ("acos", adytum_math_acos),
    ("atan", adytum_math_atan),
    ("exp", adytum_math_exp),
    ("log", adytum_math_log),
    ("log10", adytum_math_log10),
    ("log2", adytum_math_log2),
    ("sinh", adytum_math_sinh),
    ("cosh", adytum_math_cosh),
    ("tanh", adytum_math_tanh),
    ("round", adytum_math_round),
    ("fix", adytum_math_fix),
    ("sign", adytum_math_sign),
    ("isnan", adytum_math_isnan),
    ("isinf", adytum_math_isinf),
    ("isfinite", adytum_math_isfinite),
];

const MATH_TWO_ARG: [(&str, extern "C" fn(f64, f64) -> f64); 5] = [
    ("atan2", adytum_math_atan2),
    ("hypot", adytum_math_hypot),
    ("power", adytum_math_power),
    ("mod", adytum_math_mod),
    ("rem", adytum_math_rem),
];

/// True when a `Call` is one of the supported scalar math builtins.
fn scalar_builtin_eligible(name: &str, nargs: usize, nout: usize) -> bool {
    if nout != 1 {
        return false;
    }
    match nargs {
        1 => {
            matches!(
                name,
                "abs"
                    | "sqrt"
                    | "floor"
                    | "ceil"
                    | "length"
                    | "numel"
                    | "sum"
                    | "prod"
                    | "mean"
                    | "any"
                    | "all"
            ) || MATH_ONE_ARG.iter().any(|(n, _)| *n == name)
        }
        2 => matches!(name, "min" | "max") || MATH_TWO_ARG.iter().any(|(n, _)| *n == name),
        _ => false,
    }
}

/// True when the instruction belongs to the straight-line scalar subset.
fn eligible_insn(insn: &Insn) -> Option<&'static str> {
    match insn {
        Insn::ArgNames(_) => None,
        Insn::Call { name, nargs, nout } if scalar_builtin_eligible(name, *nargs, *nout) => None,
        Insn::Const(Value::Double(a)) if a.numel() == 1 => None,
        Insn::Const(_) => Some("non-scalar constant"),
        Insn::Load(_) | Insn::Store(_) | Insn::Pop | Insn::Halt => None,
        Insn::Jump(_) | Insn::JumpIfFalse(_) => None,
        Insn::Bin(
            BinOp::Add
            | BinOp::Sub
            | BinOp::Mul
            | BinOp::ElemMul
            | BinOp::Div
            | BinOp::ElemDiv
            | BinOp::Lt
            | BinOp::Le
            | BinOp::Gt
            | BinOp::Ge
            | BinOp::Eq
            | BinOp::Ne
            | BinOp::And
            | BinOp::Or
            | BinOp::Colon,
        ) => None,
        Insn::Colon3 => None,
        Insn::LoopInit { .. } | Insn::LoopNext { .. } => None,
        Insn::Un(UnOp::Neg) | Insn::Un(UnOp::Not) | Insn::Un(UnOp::Plus) => None,
        _ => Some("instruction outside the scalar subset"),
    }
}

/// A JIT operand-stack entry: a scalar `f64` SSA value, or a `for`-range
/// `start:step:end` that only `LoopInit` consumes.
#[derive(Clone, Copy)]
enum StackVal {
    Scalar(CValue),
    Range {
        start: CValue,
        step: CValue,
        end: CValue,
    },
}

fn pop_scalar(stack: &mut Vec<StackVal>) -> Result<CValue, AdytumError> {
    match stack.pop() {
        Some(StackVal::Scalar(v)) => Ok(v),
        Some(StackVal::Range { .. }) => Err(rt_error("Adytum:Jit", "range value used as a scalar")),
        None => Err(rt_error("Adytum:Jit", "value stack underflow")),
    }
}

/// Compiles a straight-line scalar body, or reports why it is not eligible.
///
/// `out_var` names the variable read as the result (normally the first
/// declared output). Parameters become `f64` function arguments.
pub fn compile(func: &FunctionCode, out_var: &str) -> Result<JitResult, AdytumError> {
    if !func.globals.is_empty() || !func.persistents.is_empty() {
        return Ok(JitResult::NotEligible(
            "global/persistent declarations".into(),
        ));
    }
    if func.params.len() > 4 {
        return Ok(JitResult::NotEligible("more than 4 parameters".into()));
    }
    let mut vars: Vec<String> = func
        .params
        .iter()
        .filter(|p| p.as_str() != "~")
        .cloned()
        .collect();
    let mut available: Vec<String> = vars.clone();
    let self_call_ok = |name: &str, nargs: usize, nout: usize| -> bool {
        name == func.name
            && nargs == func.params.len()
            && nout == 1
            && func.outputs.len() == 1
            && !func.params.is_empty()
    };
    for insn in &func.code {
        if let Some(reason) = eligible_insn(insn) {
            let self_call = matches!(insn, Insn::Call { name, nargs, nout } if self_call_ok(name, *nargs, *nout));
            if !self_call {
                return Ok(JitResult::NotEligible(format!("{reason}: {insn:?}")));
            }
        }
        match insn {
            Insn::Load(name) => {
                if !available.contains(name) {
                    return Ok(JitResult::NotEligible(format!(
                        "load of '{name}' before any assignment (variable/function lookup)"
                    )));
                }
            }
            Insn::Store(name) => {
                if !vars.contains(name) {
                    vars.push(name.clone());
                }
                if !available.contains(name) {
                    available.push(name.clone());
                }
            }
            Insn::LoopInit { var, .. } => {
                if !vars.contains(var) {
                    vars.push(var.clone());
                }
                if !available.contains(var) {
                    available.push(var.clone());
                }
            }
            _ => {}
        }
    }
    // A colon range is only representable in the JIT when it is consumed
    // directly by a `for` loop header.
    for (i, insn) in func.code.iter().enumerate() {
        if matches!(insn, Insn::Bin(BinOp::Colon) | Insn::Colon3)
            && !matches!(func.code.get(i + 1), Some(Insn::LoopInit { .. }))
        {
            return Ok(JitResult::NotEligible(
                "colon range outside a for-loop header".into(),
            ));
        }
    }
    if vars.len() > 64 {
        return Ok(JitResult::NotEligible(
            "more than 64 scalar variables".into(),
        ));
    }
    if !out_var.is_empty() && !vars.iter().any(|v| v == out_var) {
        return Ok(JitResult::NotEligible(format!(
            "output variable '{out_var}' is not assigned in the straight-line body"
        )));
    }

    let mut flag_builder = settings::builder();
    flag_builder
        .set("use_colocated_libcalls", "false")
        .map_err(jit_err)?;
    flag_builder.set("is_pic", "false").map_err(jit_err)?;
    let isa_builder = cranelift_native::builder().map_err(|e| rt_error("Adytum:Jit", e))?;
    let isa = isa_builder
        .finish(settings::Flags::new(flag_builder))
        .map_err(jit_err)?;
    let frontend_config = isa.frontend_config();
    let mut jb = JITBuilder::with_isa(isa, default_libcall_names());
    for (name, f) in MATH_ONE_ARG {
        jb.symbol(format!("adytum_math_{name}"), f as *const () as *const u8);
    }
    for (name, f) in MATH_TWO_ARG {
        jb.symbol(format!("adytum_math_{name}"), f as *const () as *const u8);
    }
    let mut module = JITModule::new(jb);

    let mut sig = module.make_signature();
    for _ in 0..func.params.len() {
        sig.params.push(AbiParam::new(types::F64));
    }
    sig.returns.push(AbiParam::new(types::F64));
    let func_id = module
        .declare_function("adytum_jit_fn", Linkage::Export, &sig)
        .map_err(jit_err)?;

    let mut ctx = module.make_context();
    ctx.func.name = UserFuncName::user(0, func_id.as_u32());
    ctx.func.signature = sig;
    let self_ref = module.declare_func_in_func(func_id, &mut ctx.func);
    let mut math_refs: std::collections::HashMap<&'static str, cranelift::codegen::ir::FuncRef> =
        std::collections::HashMap::new();
    for (name, _) in MATH_ONE_ARG {
        let mut msig = module.make_signature();
        msig.params.push(AbiParam::new(types::F64));
        msig.returns.push(AbiParam::new(types::F64));
        let fid = module
            .declare_function(&format!("adytum_math_{name}"), Linkage::Import, &msig)
            .map_err(jit_err)?;
        let fref = module.declare_func_in_func(fid, &mut ctx.func);
        math_refs.insert(name, fref);
    }
    for (name, _) in MATH_TWO_ARG {
        let mut msig = module.make_signature();
        msig.params.push(AbiParam::new(types::F64));
        msig.params.push(AbiParam::new(types::F64));
        msig.returns.push(AbiParam::new(types::F64));
        let fid = module
            .declare_function(&format!("adytum_math_{name}"), Linkage::Import, &msig)
            .map_err(jit_err)?;
        let fref = module.declare_func_in_func(fid, &mut ctx.func);
        math_refs.insert(name, fref);
    }
    let mut fbc = FunctionBuilderContext::new();
    {
        let mut bcx = FunctionBuilder::new(&mut ctx.func, &mut fbc);
        let entry = bcx.create_block();
        bcx.append_block_params_for_function_params(entry);
        bcx.switch_to_block(entry);
        let entry_params = bcx.block_params(entry).to_vec();
        // Declare all variables up front: parameters bind to the ABI values,
        // every other variable starts as 0.0.
        let mut decls: Vec<(String, Variable)> = Vec::with_capacity(vars.len());
        for name in &vars {
            let var = bcx.declare_var(types::F64);
            let init = match func.params.iter().position(|p| p == name) {
                Some(idx) if idx < entry_params.len() => entry_params[idx],
                _ => bcx.ins().f64const(0.0),
            };
            bcx.def_var(var, init);
            decls.push((name.clone(), var));
        }
        // Block-per-target translation for branches and loops: create a
        // Cranelift block for every jump target, translate linearly, and seal
        // blocks after all edges are emitted. Variables carry state across
        // blocks; the operand stack is only valid within a basic block.
        let mut target_indices: std::collections::HashSet<usize> = std::collections::HashSet::new();
        for insn in &func.code {
            match insn {
                Insn::Jump(t) | Insn::JumpIfFalse(t) => {
                    target_indices.insert(*t);
                }
                Insn::LoopInit { exit, .. } => {
                    target_indices.insert(*exit);
                }
                Insn::LoopNext { target, .. } => {
                    target_indices.insert(*target);
                }
                _ => {}
            }
        }
        let var_of = |name: &str, decls: &[(String, Variable)]| -> Result<Variable, AdytumError> {
            decls
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, v)| *v)
                .ok_or_else(|| rt_error("Adytum:Jit", format!("unknown variable '{name}'")))
        };
        let mut blocks: std::collections::HashMap<usize, cranelift::prelude::Block> =
            std::collections::HashMap::new();
        blocks.insert(0, entry);
        // Pre-create blocks for every branch target so forward and backward
        // jumps alike land in a block that is filled when translation reaches it.
        for &target in &target_indices {
            blocks.entry(target).or_insert_with(|| bcx.create_block());
        }
        let mut stack: Vec<StackVal> = Vec::new();
        let mut terminated = false;
        // Per-`for`-loop state: the loop variable plus hidden limit/step
        // variables. `single` marks a scalar iterable (one iteration).
        struct LoopSlot {
            var: Variable,
            limit: Variable,
            step: Variable,
            single: bool,
        }
        let mut loop_slots: std::collections::HashMap<String, LoopSlot> =
            std::collections::HashMap::new();
        for (pc, insn) in func.code.iter().enumerate() {
            if pc != 0 {
                if let Some(&block) = blocks.get(&pc) {
                    if !terminated {
                        // Fall through into the block explicitly.
                        bcx.ins().jump(block, &[]);
                    }
                    bcx.switch_to_block(block);
                    stack.clear();
                    terminated = false;
                }
            }
            match insn {
                Insn::ArgNames(_) => {}
                Insn::Const(Value::Double(a)) => {
                    let c = bcx.ins().f64const(a.data()[0]);
                    stack.push(StackVal::Scalar(c));
                }
                Insn::Load(name) => {
                    let var = var_of(name, &decls)?;
                    let v = bcx.use_var(var);
                    stack.push(StackVal::Scalar(v));
                }
                Insn::Call { name, nargs, nout }
                    if scalar_builtin_eligible(name, *nargs, *nout) =>
                {
                    let r = match name.as_str() {
                        "abs" => {
                            let a = pop_scalar(&mut stack)?;
                            bcx.ins().fabs(a)
                        }
                        "sqrt" => {
                            let a = pop_scalar(&mut stack)?;
                            bcx.ins().sqrt(a)
                        }
                        "floor" => {
                            let a = pop_scalar(&mut stack)?;
                            bcx.ins().floor(a)
                        }
                        "ceil" => {
                            let a = pop_scalar(&mut stack)?;
                            bcx.ins().ceil(a)
                        }
                        "min" => {
                            let b = pop_scalar(&mut stack)?;
                            let a = pop_scalar(&mut stack)?;
                            bcx.ins().fmin(a, b)
                        }
                        "max" => {
                            let b = pop_scalar(&mut stack)?;
                            let a = pop_scalar(&mut stack)?;
                            bcx.ins().fmax(a, b)
                        }
                        "length" | "numel" => {
                            let _ = pop_scalar(&mut stack)?;
                            bcx.ins().f64const(1.0)
                        }
                        "sum" | "prod" | "mean" => pop_scalar(&mut stack)?,
                        "any" | "all" => {
                            let a = pop_scalar(&mut stack)?;
                            let zero = bcx.ins().f64const(0.0);
                            let nz = bcx
                                .ins()
                                .fcmp(cranelift::prelude::FloatCC::NotEqual, a, zero);
                            let w = bcx.ins().uextend(types::I32, nz);
                            bcx.ins().fcvt_from_uint(types::F64, w)
                        }
                        "atan2" | "hypot" | "power" | "mod" | "rem" => {
                            let b = pop_scalar(&mut stack)?;
                            let a = pop_scalar(&mut stack)?;
                            let fref = *math_refs.get(name.as_str()).ok_or_else(|| {
                                rt_error("Adytum:Jit", format!("missing math symbol {name}"))
                            })?;
                            let call = bcx.ins().call(fref, &[a, b]);
                            bcx.inst_results(call)[0]
                        }
                        _ => {
                            let a = pop_scalar(&mut stack)?;
                            let fref = *math_refs.get(name.as_str()).ok_or_else(|| {
                                rt_error("Adytum:Jit", format!("missing math symbol {name}"))
                            })?;
                            let call = bcx.ins().call(fref, &[a]);
                            bcx.inst_results(call)[0]
                        }
                    };
                    stack.push(StackVal::Scalar(r));
                }
                Insn::Call { name, nargs, nout }
                    if name == &func.name
                        && *nargs == func.params.len()
                        && *nout == 1
                        && func.outputs.len() == 1
                        && !func.params.is_empty() =>
                {
                    let mut call_args: Vec<CValue> = Vec::with_capacity(*nargs);
                    for _ in 0..*nargs {
                        call_args.push(pop_scalar(&mut stack)?);
                    }
                    call_args.reverse();
                    let call = bcx.ins().call(self_ref, &call_args);
                    let r = bcx.inst_results(call)[0];
                    stack.push(StackVal::Scalar(r));
                }
                Insn::Store(name) => {
                    let var = var_of(name, &decls)?;
                    let v = pop_scalar(&mut stack)?;
                    bcx.def_var(var, v);
                }
                Insn::Pop => {
                    stack.pop();
                }
                Insn::Bin(op) => {
                    let b = pop_scalar(&mut stack)?;
                    let a = pop_scalar(&mut stack)?;
                    if matches!(op, BinOp::Colon) {
                        let step = bcx.ins().f64const(1.0);
                        stack.push(StackVal::Range {
                            start: a,
                            step,
                            end: b,
                        });
                        continue;
                    }
                    if matches!(op, BinOp::And | BinOp::Or) {
                        let zero = bcx.ins().f64const(0.0);
                        let ta = bcx
                            .ins()
                            .fcmp(cranelift::prelude::FloatCC::NotEqual, a, zero);
                        let tb = bcx
                            .ins()
                            .fcmp(cranelift::prelude::FloatCC::NotEqual, b, zero);
                        let ai = bcx.ins().uextend(types::I32, ta);
                        let bi = bcx.ins().uextend(types::I32, tb);
                        let res = if matches!(op, BinOp::And) {
                            bcx.ins().band(ai, bi)
                        } else {
                            bcx.ins().bor(ai, bi)
                        };
                        let r = bcx.ins().fcvt_from_uint(types::F64, res);
                        stack.push(StackVal::Scalar(r));
                        continue;
                    }
                    let cc = match op {
                        BinOp::Lt => Some(cranelift::prelude::FloatCC::LessThan),
                        BinOp::Le => Some(cranelift::prelude::FloatCC::LessThanOrEqual),
                        BinOp::Gt => Some(cranelift::prelude::FloatCC::GreaterThan),
                        BinOp::Ge => Some(cranelift::prelude::FloatCC::GreaterThanOrEqual),
                        BinOp::Eq => Some(cranelift::prelude::FloatCC::Equal),
                        BinOp::Ne => Some(cranelift::prelude::FloatCC::NotEqual),
                        _ => None,
                    };
                    let r = match cc {
                        Some(cc) => {
                            let flag = bcx.ins().fcmp(cc, a, b);
                            let widened = bcx.ins().uextend(types::I32, flag);
                            bcx.ins().fcvt_from_uint(types::F64, widened)
                        }
                        None => match op {
                            BinOp::Add => bcx.ins().fadd(a, b),
                            BinOp::Sub => bcx.ins().fsub(a, b),
                            BinOp::Mul | BinOp::ElemMul => bcx.ins().fmul(a, b),
                            _ => bcx.ins().fdiv(a, b),
                        },
                    };
                    stack.push(StackVal::Scalar(r));
                }
                Insn::Colon3 => {
                    let end = pop_scalar(&mut stack)?;
                    let step = pop_scalar(&mut stack)?;
                    let start = pop_scalar(&mut stack)?;
                    stack.push(StackVal::Range { start, step, end });
                }
                Insn::Un(UnOp::Neg) => {
                    let v = pop_scalar(&mut stack)?;
                    let r = bcx.ins().fneg(v);
                    stack.push(StackVal::Scalar(r));
                }
                Insn::Un(UnOp::Plus) => {
                    let v = pop_scalar(&mut stack)?;
                    stack.push(StackVal::Scalar(v));
                }
                Insn::Un(UnOp::Not) => {
                    let v = pop_scalar(&mut stack)?;
                    let zero = bcx.ins().f64const(0.0);
                    let is_zero = bcx.ins().fcmp(cranelift::prelude::FloatCC::Equal, v, zero);
                    let widened = bcx.ins().uextend(types::I32, is_zero);
                    let r = bcx.ins().fcvt_from_uint(types::F64, widened);
                    stack.push(StackVal::Scalar(r));
                }
                Insn::LoopInit { var, exit } => {
                    if loop_slots.contains_key(var) {
                        return Ok(JitResult::NotEligible(format!(
                            "nested for-loops sharing variable '{var}'"
                        )));
                    }
                    let loop_var = var_of(var, &decls)?;
                    let item = stack
                        .pop()
                        .ok_or_else(|| rt_error("Adytum:Jit", "value stack underflow"))?;
                    match item {
                        StackVal::Range { start, step, end } => {
                            let limit = bcx.declare_var(types::F64);
                            let stepper = bcx.declare_var(types::F64);
                            bcx.def_var(limit, end);
                            bcx.def_var(stepper, step);
                            bcx.def_var(loop_var, start);
                            let zero = bcx.ins().f64const(0.0);
                            let pos = bcx.ins().fcmp(
                                cranelift::prelude::FloatCC::GreaterThan,
                                step,
                                zero,
                            );
                            let neg =
                                bcx.ins()
                                    .fcmp(cranelift::prelude::FloatCC::LessThan, step, zero);
                            let is_zero =
                                bcx.ins()
                                    .fcmp(cranelift::prelude::FloatCC::Equal, step, zero);
                            let gt = bcx.ins().fcmp(
                                cranelift::prelude::FloatCC::GreaterThan,
                                start,
                                end,
                            );
                            let lt =
                                bcx.ins()
                                    .fcmp(cranelift::prelude::FloatCC::LessThan, start, end);
                            let pos_i = bcx.ins().uextend(types::I32, pos);
                            let neg_i = bcx.ins().uextend(types::I32, neg);
                            let zero_i = bcx.ins().uextend(types::I32, is_zero);
                            let gt_i = bcx.ins().uextend(types::I32, gt);
                            let lt_i = bcx.ins().uextend(types::I32, lt);
                            let m1 = bcx.ins().band(pos_i, gt_i);
                            let m2 = bcx.ins().band(neg_i, lt_i);
                            let m12 = bcx.ins().bor(m1, m2);
                            let any = bcx.ins().bor(m12, zero_i);
                            let ic = bcx.ins().iconst(types::I32, 0);
                            let empty =
                                bcx.ins().icmp(cranelift::prelude::IntCC::NotEqual, any, ic);
                            let exit_block =
                                *blocks.entry(*exit).or_insert_with(|| bcx.create_block());
                            let cont = *blocks.entry(pc + 1).or_insert_with(|| bcx.create_block());
                            bcx.ins().brif(empty, exit_block, &[], cont, &[]);
                            terminated = true;
                            loop_slots.insert(
                                var.clone(),
                                LoopSlot {
                                    var: loop_var,
                                    limit,
                                    step: stepper,
                                    single: false,
                                },
                            );
                        }
                        StackVal::Scalar(v0) => {
                            bcx.def_var(loop_var, v0);
                            loop_slots.insert(
                                var.clone(),
                                LoopSlot {
                                    var: loop_var,
                                    limit: loop_var,
                                    step: loop_var,
                                    single: true,
                                },
                            );
                        }
                    }
                }
                Insn::LoopNext { var, target } => {
                    let Some(slot) = loop_slots.get(var) else {
                        return Ok(JitResult::NotEligible("LoopNext without LoopInit".into()));
                    };
                    if !slot.single {
                        let cur = bcx.use_var(slot.var);
                        let step = bcx.use_var(slot.step);
                        let limit = bcx.use_var(slot.limit);
                        let next = bcx.ins().fadd(cur, step);
                        bcx.def_var(slot.var, next);
                        let zero = bcx.ins().f64const(0.0);
                        let pos =
                            bcx.ins()
                                .fcmp(cranelift::prelude::FloatCC::GreaterThan, step, zero);
                        let le = bcx.ins().fcmp(
                            cranelift::prelude::FloatCC::LessThanOrEqual,
                            next,
                            limit,
                        );
                        let ge = bcx.ins().fcmp(
                            cranelift::prelude::FloatCC::GreaterThanOrEqual,
                            next,
                            limit,
                        );
                        let le_i = bcx.ins().uextend(types::I32, le);
                        let ge_i = bcx.ins().uextend(types::I32, ge);
                        let chosen = bcx.ins().select(pos, le_i, ge_i);
                        let zero_i = bcx.ins().iconst(types::I32, 0);
                        let cond =
                            bcx.ins()
                                .icmp(cranelift::prelude::IntCC::NotEqual, chosen, zero_i);
                        let body_block =
                            *blocks.entry(*target).or_insert_with(|| bcx.create_block());
                        let cont = *blocks.entry(pc + 1).or_insert_with(|| bcx.create_block());
                        bcx.ins().brif(cond, body_block, &[], cont, &[]);
                        terminated = true;
                    }
                }
                Insn::Jump(t) => {
                    let block = *blocks.entry(*t).or_insert_with(|| bcx.create_block());
                    bcx.ins().jump(block, &[]);
                    blocks.entry(pc + 1).or_insert_with(|| bcx.create_block());
                    terminated = true;
                }
                Insn::JumpIfFalse(t) => {
                    let cond = pop_scalar(&mut stack)?;
                    let zero = bcx.ins().f64const(0.0);
                    let is_false = bcx
                        .ins()
                        .fcmp(cranelift::prelude::FloatCC::Equal, cond, zero);
                    let false_block = *blocks.entry(*t).or_insert_with(|| bcx.create_block());
                    let next_block = *blocks.entry(pc + 1).or_insert_with(|| bcx.create_block());
                    bcx.ins().brif(is_false, false_block, &[], next_block, &[]);
                    terminated = true;
                }
                Insn::Halt => break,
                other => {
                    return Ok(JitResult::NotEligible(format!("instruction {other:?}")));
                }
            }
        }
        let out: CValue = if out_var.is_empty() {
            bcx.ins().f64const(0.0)
        } else {
            let ov = var_of(out_var, &decls)?;
            bcx.use_var(ov)
        };
        bcx.ins().return_(&[out]);
        bcx.seal_all_blocks();
        bcx.finalize(frontend_config);
    }
    module.define_function(func_id, &mut ctx).map_err(jit_err)?;
    module.clear_context(&mut ctx);
    module.finalize_definitions().map_err(jit_err)?;
    let ptr = module.get_finalized_function(func_id);
    Ok(JitResult::Compiled(JitFunction {
        module,
        ptr,
        nparams: func.params.len(),
    }))
}

/// Compiles a top-level script body in the scalar/control-flow subset.
/// Returns `None` when any instruction is outside the subset (calls, arrays,
/// commands, classdef, disp, try, global, ...); callers must fall back to
/// the VM in that case.
pub fn compile_script(main: &FunctionCode) -> Option<JitFunction> {
    if !main.outputs.is_empty() || !main.params.is_empty() {
        return None;
    }
    match compile(main, "") {
        Ok(JitResult::Compiled(f)) => Some(f),
        _ => None,
    }
}

fn jit_err<E: std::fmt::Display>(e: E) -> AdytumError {
    rt_error("Adytum:Jit", e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use adytum_core::{Dims, NumericArray};

    fn d(v: f64) -> Value {
        Value::Double(NumericArray::from_column_major(Dims::scalar(), vec![v]))
    }

    fn func(params: Vec<&str>, code: Vec<Insn>, outputs: Vec<&str>) -> FunctionCode {
        FunctionCode {
            name: "jit_test".into(),
            outputs: outputs.into_iter().map(str::to_string).collect(),
            params: params.into_iter().map(str::to_string).collect(),
            min_args: 0,
            code,
            is_function: true,
            globals: Vec::new(),
            persistents: Vec::new(),
            nested: false,
            name_values: Vec::new(),
            spans: Vec::new(),
        }
    }

    #[test]
    fn compiles_straight_line_arithmetic() {
        // x = (2 + 3) * 4
        let f = func(
            vec![],
            vec![
                Insn::Const(d(2.0)),
                Insn::Const(d(3.0)),
                Insn::Bin(BinOp::Add),
                Insn::Store("x".into()),
                Insn::Load("x".into()),
                Insn::Const(d(4.0)),
                Insn::Bin(BinOp::Mul),
                Insn::Store("x".into()),
                Insn::Halt,
            ],
            vec!["x"],
        );
        match compile(&f, "x").unwrap() {
            JitResult::Compiled(jf) => assert_eq!(jf.run(), 20.0),
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn compiles_each_output_of_multi_output_function() {
        // function [q, r] = f(a, b): q = a + b; r = a - b
        let f = func(
            vec!["a", "b"],
            vec![
                Insn::Load("a".into()),
                Insn::Load("b".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("q".into()),
                Insn::Load("a".into()),
                Insn::Load("b".into()),
                Insn::Bin(BinOp::Sub),
                Insn::Store("r".into()),
                Insn::Halt,
            ],
            vec!["q", "r"],
        );
        for (out, expected) in [("q", 7.0), ("r", 3.0)] {
            match compile(&f, out).unwrap() {
                JitResult::Compiled(jf) => assert_eq!(jf.run_with(&[5.0, 2.0]), Some(expected)),
                JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
                JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
            }
        }
    }

    #[test]
    fn compiles_with_parameters() {
        // function y = f(a, b): y = (a + b) * a
        let f = func(
            vec!["a", "b"],
            vec![
                Insn::Load("a".into()),
                Insn::Load("b".into()),
                Insn::Bin(BinOp::Add),
                Insn::Load("a".into()),
                Insn::Bin(BinOp::Mul),
                Insn::Store("y".into()),
                Insn::Halt,
            ],
            vec!["y"],
        );
        match compile(&f, "y").unwrap() {
            JitResult::Compiled(jf) => {
                assert_eq!(jf.nparams(), 2);
                assert_eq!(jf.run_with(&[2.0, 3.0]), Some(10.0));
                assert_eq!(jf.run_with(&[2.0]), None);
            }
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
        // Loading an unknown name must stay on the VM.
        let bad = func(
            vec![],
            vec![
                Insn::Load("mystery".into()),
                Insn::Store("y".into()),
                Insn::Halt,
            ],
            vec!["y"],
        );
        assert!(matches!(
            compile(&bad, "y").unwrap(),
            JitResult::NotEligible(_)
        ));
    }

    #[test]
    fn division_and_negation_follow_ieee() {
        let f = func(
            vec![],
            vec![
                Insn::Const(d(1.0)),
                Insn::Const(d(0.0)),
                Insn::Bin(BinOp::Div),
                Insn::Un(UnOp::Neg),
                Insn::Store("x".into()),
                Insn::Halt,
            ],
            vec!["x"],
        );
        match compile(&f, "x").unwrap() {
            JitResult::Compiled(jf) => assert_eq!(jf.run(), f64::NEG_INFINITY),
            JitResult::NotEligible(_) => panic!("should compile"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn compiles_while_loop() {
        // x = 0; k = 0; while k < 5; k = k + 1; x = x + k; end
        let f = func(
            vec![],
            vec![
                Insn::Const(d(0.0)),
                Insn::Store("x".into()),
                Insn::Const(d(0.0)),
                Insn::Store("k".into()),
                // loop head at pc = 4
                Insn::Load("k".into()),
                Insn::Const(d(5.0)),
                Insn::Bin(BinOp::Lt),
                Insn::JumpIfFalse(17),
                Insn::Load("k".into()),
                Insn::Const(d(1.0)),
                Insn::Bin(BinOp::Add),
                Insn::Store("k".into()),
                Insn::Load("x".into()),
                Insn::Load("k".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("x".into()),
                Insn::Jump(4),
                Insn::Halt,
            ],
            vec!["x"],
        );
        match compile(&f, "x").unwrap() {
            JitResult::Compiled(jf) => assert_eq!(jf.run(), 15.0),
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn compiles_logical_and_or_and_unary_plus() {
        // a = +(2 && 3) -> 1; b = (0 || 5) -> 1; c = a + b -> 2
        let f = func(
            vec![],
            vec![
                Insn::Const(d(2.0)),
                Insn::Const(d(3.0)),
                Insn::Bin(BinOp::And),
                Insn::Un(UnOp::Plus),
                Insn::Store("a".into()),
                Insn::Const(d(0.0)),
                Insn::Const(d(5.0)),
                Insn::Bin(BinOp::Or),
                Insn::Store("b".into()),
                Insn::Load("a".into()),
                Insn::Load("b".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("c".into()),
                Insn::Halt,
            ],
            vec!["c"],
        );
        match compile(&f, "c").unwrap() {
            JitResult::Compiled(jf) => assert_eq!(jf.run(), 2.0),
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn compiles_logical_not() {
        // x = ~0 -> 1; y = ~2 -> 0; z = x + y -> 1
        let f = func(
            vec![],
            vec![
                Insn::Const(d(0.0)),
                Insn::Un(UnOp::Not),
                Insn::Store("x".into()),
                Insn::Const(d(2.0)),
                Insn::Un(UnOp::Not),
                Insn::Store("y".into()),
                Insn::Load("x".into()),
                Insn::Load("y".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("z".into()),
                Insn::Halt,
            ],
            vec!["z"],
        );
        match compile(&f, "z").unwrap() {
            JitResult::Compiled(jf) => assert_eq!(jf.run(), 1.0),
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn compiles_scalar_builtin_calls() {
        // sqrt(16)+abs(-2)+floor(2.7)+ceil(1.2)+min(3,5)+max(1,4) = 17
        let call = |name: &str, nargs: usize| Insn::Call {
            name: name.to_string(),
            nargs,
            nout: 1,
        };
        let f = func(
            vec![],
            vec![
                Insn::Const(d(16.0)),
                call("sqrt", 1),
                Insn::Const(d(-2.0)),
                call("abs", 1),
                Insn::Bin(BinOp::Add),
                Insn::Const(d(2.7)),
                call("floor", 1),
                Insn::Bin(BinOp::Add),
                Insn::Const(d(1.2)),
                call("ceil", 1),
                Insn::Bin(BinOp::Add),
                Insn::Const(d(3.0)),
                Insn::Const(d(5.0)),
                call("min", 2),
                Insn::Bin(BinOp::Add),
                Insn::Const(d(1.0)),
                Insn::Const(d(4.0)),
                call("max", 2),
                Insn::Bin(BinOp::Add),
                Insn::Store("y".into()),
                Insn::Halt,
            ],
            vec!["y"],
        );
        match compile(&f, "y").unwrap() {
            JitResult::Compiled(jf) => assert_eq!(jf.run(), 17.0),
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn compiles_math_builtin_calls() {
        // sin(0)+cos(0)+exp(0)+log(1)+power(2,10)+hypot(3,4)+atan2(0,1)
        // = 0+1+1+0+1024+5+0 = 1031
        let call = |name: &str, nargs: usize| Insn::Call {
            name: name.to_string(),
            nargs,
            nout: 1,
        };
        let f = func(
            vec![],
            vec![
                Insn::Const(d(0.0)),
                call("sin", 1),
                Insn::Store("acc".into()),
                Insn::Const(d(0.0)),
                call("cos", 1),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Const(d(0.0)),
                call("exp", 1),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Const(d(1.0)),
                call("log", 1),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Const(d(2.0)),
                Insn::Const(d(10.0)),
                call("power", 2),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Const(d(3.0)),
                Insn::Const(d(4.0)),
                call("hypot", 2),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Const(d(0.0)),
                Insn::Const(d(1.0)),
                call("atan2", 2),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Halt,
            ],
            vec!["acc"],
        );
        match compile(&f, "acc").unwrap() {
            JitResult::Compiled(jf) => {
                let r = jf.run();
                assert!((r - 1031.0).abs() < 1e-9, "got {r}");
            }
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn compiles_rounding_and_remainder_builtins() {
        // round(2.5)=3, fix(-2.7)=-2, sign(-3)=-1, mod(7,3)=1, rem(-7,4)=-3
        // acc: 3, 1, 0, 1, -2
        let call = |name: &str, nargs: usize| Insn::Call {
            name: name.to_string(),
            nargs,
            nout: 1,
        };
        let f = func(
            vec![],
            vec![
                Insn::Const(d(2.5)),
                call("round", 1),
                Insn::Store("acc".into()),
                Insn::Const(d(-2.7)),
                call("fix", 1),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Const(d(-3.0)),
                call("sign", 1),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Const(d(7.0)),
                Insn::Const(d(3.0)),
                call("mod", 2),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Const(d(-7.0)),
                Insn::Const(d(4.0)),
                call("rem", 2),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Halt,
            ],
            vec!["acc"],
        );
        match compile(&f, "acc").unwrap() {
            JitResult::Compiled(jf) => {
                let r = jf.run();
                assert!((r - (-2.0)).abs() < 1e-9, "got {r}");
            }
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn compiles_isfinite_isnan_isinf() {
        // isnan(0/0) + isinf(1/0) + isfinite(5) = 1 + 1 + 1 = 3
        let call = |name: &str| Insn::Call {
            name: name.to_string(),
            nargs: 1,
            nout: 1,
        };
        let f = func(
            vec![],
            vec![
                Insn::Const(d(0.0)),
                Insn::Const(d(0.0)),
                Insn::Bin(BinOp::Div),
                call("isnan"),
                Insn::Store("acc".into()),
                Insn::Const(d(1.0)),
                Insn::Const(d(0.0)),
                Insn::Bin(BinOp::Div),
                call("isinf"),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Const(d(5.0)),
                call("isfinite"),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Halt,
            ],
            vec!["acc"],
        );
        match compile(&f, "acc").unwrap() {
            JitResult::Compiled(jf) => {
                let r = jf.run();
                assert!((r - 3.0).abs() < 1e-9, "got {r}");
            }
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn compiles_any_all_on_scalars() {
        // any(0)=0, any(3)=1, all(0)=0, all(5)=1 -> 0+1+0+1 = 2
        let call = |name: &str| Insn::Call {
            name: name.to_string(),
            nargs: 1,
            nout: 1,
        };
        let f = func(
            vec![],
            vec![
                Insn::Const(d(0.0)),
                call("any"),
                Insn::Store("acc".into()),
                Insn::Const(d(3.0)),
                call("any"),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Const(d(0.0)),
                call("all"),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Const(d(5.0)),
                call("all"),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Halt,
            ],
            vec!["acc"],
        );
        match compile(&f, "acc").unwrap() {
            JitResult::Compiled(jf) => {
                let r = jf.run();
                assert!((r - 2.0).abs() < 1e-9, "got {r}");
            }
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn compiles_scalar_reductions() {
        // sum(5) + prod(2) + mean(4) = 11
        let call = |name: &str| Insn::Call {
            name: name.to_string(),
            nargs: 1,
            nout: 1,
        };
        let f = func(
            vec![],
            vec![
                Insn::Const(d(5.0)),
                call("sum"),
                Insn::Store("acc".into()),
                Insn::Const(d(2.0)),
                call("prod"),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Const(d(4.0)),
                call("mean"),
                Insn::Load("acc".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("acc".into()),
                Insn::Halt,
            ],
            vec!["acc"],
        );
        match compile(&f, "acc").unwrap() {
            JitResult::Compiled(jf) => {
                let r = jf.run();
                assert!((r - 11.0).abs() < 1e-9, "got {r}");
            }
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn compiles_length_numel_on_scalars() {
        // length(5) + numel(7) = 2
        let call = |name: &str| Insn::Call {
            name: name.to_string(),
            nargs: 1,
            nout: 1,
        };
        let f = func(
            vec![],
            vec![
                Insn::Const(d(5.0)),
                call("length"),
                Insn::Const(d(7.0)),
                call("numel"),
                Insn::Bin(BinOp::Add),
                Insn::Store("y".into()),
                Insn::Halt,
            ],
            vec!["y"],
        );
        match compile(&f, "y").unwrap() {
            JitResult::Compiled(jf) => assert_eq!(jf.run(), 2.0),
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn compiles_for_range_loop() {
        // x = 0; for k = 1:5; x = x + k; end
        let f = func(
            vec![],
            vec![
                Insn::Const(d(0.0)),
                Insn::Store("x".into()),
                Insn::Const(d(1.0)),
                Insn::Const(d(5.0)),
                Insn::Bin(BinOp::Colon),
                Insn::LoopInit {
                    var: "k".into(),
                    exit: 11,
                },
                Insn::Load("x".into()),
                Insn::Load("k".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("x".into()),
                Insn::LoopNext {
                    var: "k".into(),
                    target: 6,
                },
                Insn::Halt,
            ],
            vec!["x"],
        );
        match compile(&f, "x").unwrap() {
            JitResult::Compiled(jf) => assert_eq!(jf.run(), 15.0),
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn compiles_for_range_with_negative_step() {
        // x = 0; for k = 5:-1:1; x = x + k; end
        let f = func(
            vec![],
            vec![
                Insn::Const(d(0.0)),
                Insn::Store("x".into()),
                Insn::Const(d(5.0)),
                Insn::Const(d(-1.0)),
                Insn::Const(d(1.0)),
                Insn::Colon3,
                Insn::LoopInit {
                    var: "k".into(),
                    exit: 11,
                },
                Insn::Load("x".into()),
                Insn::Load("k".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("x".into()),
                Insn::LoopNext {
                    var: "k".into(),
                    target: 7,
                },
                Insn::Halt,
            ],
            vec!["x"],
        );
        match compile(&f, "x").unwrap() {
            JitResult::Compiled(jf) => assert_eq!(jf.run(), 15.0),
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn for_range_empty_loop_is_skipped() {
        // x = 0; for k = 1:0; x = x + k; end
        let f = func(
            vec![],
            vec![
                Insn::Const(d(0.0)),
                Insn::Store("x".into()),
                Insn::Const(d(1.0)),
                Insn::Const(d(0.0)),
                Insn::Bin(BinOp::Colon),
                Insn::LoopInit {
                    var: "k".into(),
                    exit: 11,
                },
                Insn::Load("x".into()),
                Insn::Load("k".into()),
                Insn::Bin(BinOp::Add),
                Insn::Store("x".into()),
                Insn::LoopNext {
                    var: "k".into(),
                    target: 6,
                },
                Insn::Halt,
            ],
            vec!["x"],
        );
        match compile(&f, "x").unwrap() {
            JitResult::Compiled(jf) => assert_eq!(jf.run(), 0.0),
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn colon_range_outside_for_loop_falls_back() {
        // x = 1:5 (range assigned to a variable) must stay on the VM.
        let f = func(
            vec![],
            vec![
                Insn::Const(d(1.0)),
                Insn::Const(d(5.0)),
                Insn::Bin(BinOp::Colon),
                Insn::Store("x".into()),
                Insn::Halt,
            ],
            vec!["x"],
        );
        match compile(&f, "x").unwrap() {
            JitResult::NotEligible(_) => {}
            JitResult::Compiled(_) => panic!("range assignment should not compile"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }

    #[test]
    fn jit_for_range_matches_vm() {
        let cases: [(Vec<Insn>, &[f64]); 2] = [
            // x = 0; for k = 1:10; x = x + k; end
            (
                vec![
                    Insn::Const(d(0.0)),
                    Insn::Store("x".into()),
                    Insn::Const(d(1.0)),
                    Insn::Const(d(10.0)),
                    Insn::Bin(BinOp::Colon),
                    Insn::LoopInit {
                        var: "k".into(),
                        exit: 11,
                    },
                    Insn::Load("x".into()),
                    Insn::Load("k".into()),
                    Insn::Bin(BinOp::Add),
                    Insn::Store("x".into()),
                    Insn::LoopNext {
                        var: "k".into(),
                        target: 6,
                    },
                    Insn::Halt,
                ],
                &[55.0],
            ),
            // x = 0; for k = 3:3:12; x = x + k; end -> 3 + 6 + 9 + 12 = 30
            (
                vec![
                    Insn::Const(d(0.0)),
                    Insn::Store("x".into()),
                    Insn::Const(d(3.0)),
                    Insn::Const(d(3.0)),
                    Insn::Const(d(12.0)),
                    Insn::Colon3,
                    Insn::LoopInit {
                        var: "k".into(),
                        exit: 12,
                    },
                    Insn::Load("x".into()),
                    Insn::Load("k".into()),
                    Insn::Bin(BinOp::Add),
                    Insn::Store("x".into()),
                    Insn::LoopNext {
                        var: "k".into(),
                        target: 7,
                    },
                    Insn::Halt,
                ],
                &[30.0],
            ),
        ];
        for (code, expected) in cases {
            let f = func(vec![], code, vec!["x"]);
            match compile(&f, "x").unwrap() {
                JitResult::Compiled(jf) => assert_eq!(jf.run(), expected[0]),
                JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
                JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
            }
        }
    }

    #[test]
    fn jit_matches_reference_for_100_plus_generated_programs() {
        // Deterministic LCG generating straight-line scalar programs.
        struct Lcg(u64);
        impl Lcg {
            fn next(&mut self) -> u64 {
                self.0 = self
                    .0
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                self.0
            }
            fn below(&mut self, n: u64) -> u64 {
                (self.next() >> 33) % n
            }
        }
        let mut rng = Lcg(0x5eed_1234);
        let mut checked = 0;
        for _case in 0..120 {
            // Program: x = <random const>; then a chain of x = x op <const>.
            let mut code = vec![
                Insn::Const(d((rng.below(200) as f64) / 10.0 - 10.0)),
                Insn::Store("x".into()),
            ];
            let mut expected = match &code[0] {
                Insn::Const(Value::Double(a)) => a.data()[0],
                _ => unreachable!(),
            };
            let ops = 1 + rng.below(6) as usize;
            let mut exprs = Vec::new();
            for _ in 0..ops {
                let op = match rng.below(4) {
                    0 => BinOp::Add,
                    1 => BinOp::Sub,
                    2 => BinOp::Mul,
                    _ => BinOp::Div,
                };
                let c = (rng.below(100) as f64) / 4.0 + 0.25;
                code.push(Insn::Load("x".into()));
                code.push(Insn::Const(d(c)));
                code.push(Insn::Bin(op));
                code.push(Insn::Store("x".into()));
                expected = match op {
                    BinOp::Add => expected + c,
                    BinOp::Sub => expected - c,
                    BinOp::Mul => expected * c,
                    _ => expected / c,
                };
                exprs.push(op);
            }
            code.push(Insn::Halt);
            let f = func(vec![], code, vec!["x"]);
            if let JitResult::Compiled(jf) = compile(&f, "x").unwrap() {
                let got = jf.run();
                assert!(
                    (got - expected).abs() <= 1e-12 * expected.abs().max(1.0),
                    "case {_case}: jit {got} vs ref {expected} ops {exprs:?}"
                );
                checked += 1;
            }
        }
        assert!(checked >= 100, "only {checked} programs were JIT-compiled");
    }

    #[test]
    fn rejects_branches_and_non_scalars() {
        let f = func(vec![], vec![Insn::Jump(0), Insn::Halt], vec!["x"]);
        assert!(matches!(
            compile(&f, "x").unwrap(),
            JitResult::NotEligible(_)
        ));
        let f = func(
            vec![],
            vec![
                Insn::Const(Value::empty_double()),
                Insn::Store("x".into()),
                Insn::Halt,
            ],
            vec!["x"],
        );
        assert!(matches!(
            compile(&f, "x").unwrap(),
            JitResult::NotEligible(_)
        ));
    }

    #[test]
    fn rejects_globals() {
        let mut f = func(
            vec![],
            vec![Insn::Const(d(1.0)), Insn::Store("x".into()), Insn::Halt],
            vec!["x"],
        );
        f.globals.push("x".into());
        assert!(matches!(
            compile(&f, "x").unwrap(),
            JitResult::NotEligible(_)
        ));
    }

    #[test]
    fn compiles_self_recursive_fib() {
        let mut f = func(
            vec!["n"],
            vec![
                Insn::Load("n".into()),
                Insn::Const(d(2.0)),
                Insn::Bin(BinOp::Lt),
                Insn::JumpIfFalse(7),
                Insn::Load("n".into()),
                Insn::Store("r".into()),
                Insn::Jump(17),
                Insn::Load("n".into()),
                Insn::Const(d(1.0)),
                Insn::Bin(BinOp::Sub),
                Insn::Call {
                    name: "fib".into(),
                    nargs: 1,
                    nout: 1,
                },
                Insn::Load("n".into()),
                Insn::Const(d(2.0)),
                Insn::Bin(BinOp::Sub),
                Insn::Call {
                    name: "fib".into(),
                    nargs: 1,
                    nout: 1,
                },
                Insn::Bin(BinOp::Add),
                Insn::Store("r".into()),
                Insn::Halt,
            ],
            vec!["r"],
        );
        f.name = "fib".into();
        match compile(&f, "r").unwrap() {
            JitResult::Compiled(jf) => {
                assert_eq!(jf.run_with(&[10.0]).unwrap(), 55.0);
                assert_eq!(jf.run_with(&[20.0]).unwrap(), 6765.0);
            }
            JitResult::NotEligible(why) => panic!("unexpected fallback: {why}"),
            JitResult::CompiledArrays(_) => panic!("unexpected array tier"),
        }
    }
}
