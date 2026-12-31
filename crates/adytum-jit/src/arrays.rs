//! Array-capable JIT tier (A-15): real double arrays passed as slot pointers.
//!
//! Compiled entry signature: `extern "C" fn(*mut JitSlot) -> i64` returning
//! `0` on success and `1` when the code has to deopt (out-of-bounds index or
//! a wrong runtime kind); the VM then falls back to the interpreter.
//! `slots[0]` receives a scalar result and `slots[1 + i]` carries parameter
//! `i` (`kind = 0`: scalar in `scalar`; `kind = 1`: array in `ptr`/`len`).
//!
//! Supported subset: scalar constants, scalar variables, `IndexWriteVar`
//! (one linear index on a parameter), `CallOrIndex` index reads on array
//! parameters, `numel`/`length`, the scalar math builtins implemented as
//! Cranelift instructions, scalar-range `for` loops, branches and `Halt`.

use std::collections::HashMap;

use adytum_core::{AdytumError, Value, rt_error};
use adytum_ir::{BinOp, FunctionCode, Insn, UnOp};

use cranelift::codegen::ir::{Block, MemFlagsData, UserFuncName};
use cranelift::codegen::settings::Configurable;
use cranelift::prelude::{
    AbiParam, FunctionBuilder, FunctionBuilderContext, InstBuilder, IntCC, Value as CValue,
    Variable, settings, types,
};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

use crate::{JitResult, jit_err};

/// Byte size of one [`JitSlot`].
pub const SLOT_BYTES: i64 = 32;
const SCALAR_OFF: i32 = 8;
const PTR_OFF: i32 = 16;
const LEN_OFF: i32 = 24;

/// Runtime operand slot shared between the VM and the array JIT tier.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct JitSlot {
    /// 0 = scalar, 1 = array.
    pub kind: i64,
    /// Scalar payload (valid when `kind == 0`).
    pub scalar: f64,
    /// Array data pointer (valid when `kind == 1`).
    pub ptr: *mut f64,
    /// Array element count (valid when `kind == 1`).
    pub len: i64,
}

impl Default for JitSlot {
    fn default() -> Self {
        Self {
            kind: 0,
            scalar: 0.0,
            ptr: std::ptr::null_mut(),
            len: 0,
        }
    }
}

impl JitSlot {
    /// A scalar slot.
    pub fn scalar(v: f64) -> Self {
        Self {
            kind: 0,
            scalar: v,
            ..Self::default()
        }
    }

    /// An array slot over `ptr[..len]`.
    pub fn array(ptr: *mut f64, len: i64) -> Self {
        Self {
            kind: 1,
            scalar: 0.0,
            ptr,
            len,
        }
    }
}

/// A compiled array-capable function.
pub struct JitArrayFunction {
    // Keeps the executable memory mapped while the function lives.
    #[allow(dead_code)]
    module: JITModule,
    ptr: *const u8,
    params: Vec<String>,
    array_params: Vec<usize>,
    out_param: Option<usize>,
}

impl JitArrayFunction {
    /// Parameter names in slot order (`slots[1 + i]`).
    pub fn params(&self) -> &[String] {
        &self.params
    }

    /// Indices (into [`params`](Self::params)) that must be array slots.
    pub fn array_params(&self) -> &[usize] {
        &self.array_params
    }

    /// Parameter index of the output when the result is an array variable.
    pub fn out_param(&self) -> Option<usize> {
        self.out_param
    }

    /// Runs the compiled code over `slots`; returns `0` on success and a
    /// non-zero deopt code (caller falls back to the interpreter).
    pub fn run_slots(&self, slots: &mut [JitSlot]) -> i64 {
        // SAFETY: `ptr` is a finalised `extern "C" fn(*mut JitSlot) -> i64`
        // owned by `self.module`, which outlives `self`; `slots` is a valid
        // mutable slice for the call.
        unsafe {
            let f = std::mem::transmute::<*const u8, extern "C" fn(*mut JitSlot) -> i64>(self.ptr);
            f(slots.as_mut_ptr())
        }
    }
}

/// Operand-stack entry of the array translator.
#[derive(Clone, Copy)]
enum AVal {
    Scalar(CValue),
    Range {
        start: CValue,
        step: CValue,
        end: CValue,
    },
    /// Reference to an array parameter slot.
    Slot(usize),
}

fn pop_scalar(stack: &mut Vec<AVal>) -> Result<CValue, &'static str> {
    match stack.pop() {
        Some(AVal::Scalar(v)) => Ok(v),
        Some(AVal::Range { .. }) => Err("range value used as a scalar"),
        Some(AVal::Slot(_)) => Err("array value used as a scalar"),
        None => Err("value stack underflow"),
    }
}

/// Compiles an array-capable body, or reports why it is not eligible.
pub fn compile_arrays(func: &FunctionCode, out_var: &str) -> Result<JitResult, AdytumError> {
    if !func.globals.is_empty() || !func.persistents.is_empty() {
        return Ok(JitResult::NotEligible(
            "global/persistent declarations".into(),
        ));
    }
    if func.params.iter().any(|p| p == "~" || p == "varargin") {
        return Ok(JitResult::NotEligible(
            "unnamed or varargin parameter".into(),
        ));
    }
    if func.params.len() > 12 {
        return Ok(JitResult::NotEligible("more than 12 parameters".into()));
    }

    // Pass 1: array parameters are parameters that are indexed.
    let mut array_vars: Vec<String> = Vec::new();
    let note_array = |name: &str, list: &mut Vec<String>| -> bool {
        if !func.params.iter().any(|p| p == name) {
            return false;
        }
        if !list.iter().any(|n| n == name) {
            list.push(name.to_string());
        }
        true
    };
    for (i, insn) in func.code.iter().enumerate() {
        match insn {
            Insn::IndexWriteVar { name, brace, count } => {
                if *brace || *count != 1 {
                    return Ok(JitResult::NotEligible(
                        "multi-index or brace array write".into(),
                    ));
                }
                if !note_array(name, &mut array_vars) {
                    return Ok(JitResult::NotEligible(
                        "array write to a non-parameter".into(),
                    ));
                }
            }
            Insn::EndPushVar(name) => {
                if !note_array(name, &mut array_vars) {
                    return Ok(JitResult::NotEligible(
                        "end-context for a non-parameter".into(),
                    ));
                }
            }
            Insn::Load(name)
                if matches!(func.code.get(i + 1), Some(Insn::EndPush))
                    && !note_array(name, &mut array_vars) =>
            {
                return Ok(JitResult::NotEligible(
                    "indexing a non-parameter array".into(),
                ));
            }
            _ => {}
        }
    }
    if array_vars.is_empty() {
        return Ok(JitResult::NotEligible("no array variables".into()));
    }
    let mut array_idx: HashMap<&str, usize> = HashMap::new();
    for (i, n) in array_vars.iter().enumerate() {
        array_idx.insert(n.as_str(), i);
    }

    // Pass 2: instruction allow-list and scalar variable collection.
    let mut scalar_vars: Vec<String> = func
        .params
        .iter()
        .filter(|p| !array_vars.contains(p))
        .cloned()
        .collect();
    let mut available: Vec<String> = func.params.clone();
    for (i, insn) in func.code.iter().enumerate() {
        match insn {
            Insn::Const(Value::Double(a)) if a.numel() == 1 => {}
            Insn::Const(_) => {
                return Ok(JitResult::NotEligible("non-scalar constant".into()));
            }
            Insn::Load(name) | Insn::LoadOrEmpty(name) => {
                if !available.contains(name) {
                    return Ok(JitResult::NotEligible(format!(
                        "load of '{name}' before any assignment"
                    )));
                }
            }
            Insn::Store(name) => {
                if array_idx.contains_key(name.as_str()) {
                    return Ok(JitResult::NotEligible(format!(
                        "array variable '{name}' assigned in the body"
                    )));
                }
                if !scalar_vars.contains(name) {
                    scalar_vars.push(name.clone());
                }
                if !available.contains(name) {
                    available.push(name.clone());
                }
            }
            Insn::ArgNames(_) => {}
            Insn::StoreTemp(_) | Insn::LoadTemp(_) | Insn::Pop | Insn::EndPush | Insn::Halt => {}
            Insn::Jump(_) | Insn::JumpIfFalse(_) | Insn::LoopNext { .. } => {}
            Insn::EndPushVar(_) => {}
            Insn::Call { name, nargs, nout }
                if ((name == "numel" || name == "length") && *nargs == 1 && *nout <= 1)
                    || crate::scalar_builtin_eligible(name, *nargs, *nout) => {}
            Insn::Call { .. } => {
                return Ok(JitResult::NotEligible(
                    "call outside the array subset".into(),
                ));
            }
            Insn::CallOrIndex { nargs, nout } => {
                if *nargs != 1 || *nout > 1 {
                    return Ok(JitResult::NotEligible(
                        "only single-output single-index reads".into(),
                    ));
                }
            }
            Insn::IndexWriteVar { brace, count, .. } => {
                if *brace || *count != 1 {
                    return Ok(JitResult::NotEligible(
                        "only single linear array writes".into(),
                    ));
                }
            }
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
            ) => {}
            Insn::Bin(_) => {
                return Ok(JitResult::NotEligible(
                    "binop outside the array subset".into(),
                ));
            }
            Insn::Un(UnOp::Neg) | Insn::Un(UnOp::Not) | Insn::Un(UnOp::Plus) => {}
            Insn::Colon3 => {}
            Insn::LoopInit { var, .. } => {
                if !scalar_vars.contains(var) {
                    scalar_vars.push(var.clone());
                }
                if !available.contains(var) {
                    available.push(var.clone());
                }
            }
            other => {
                return Ok(JitResult::NotEligible(format!("instruction {other:?}")));
            }
        }
        let _ = i;
    }
    for (i, insn) in func.code.iter().enumerate() {
        if matches!(insn, Insn::Bin(BinOp::Colon) | Insn::Colon3)
            && !matches!(func.code.get(i + 1), Some(Insn::LoopInit { .. }))
        {
            return Ok(JitResult::NotEligible(
                "colon range outside a for-loop header".into(),
            ));
        }
    }
    if scalar_vars.len() > 64 {
        return Ok(JitResult::NotEligible(
            "more than 64 scalar variables".into(),
        ));
    }
    if !available.iter().any(|v| v == out_var) {
        return Ok(JitResult::NotEligible(format!(
            "output variable '{out_var}' is not assigned in the body"
        )));
    }
    let out_param = func.params.iter().position(|p| p == out_var);

    // Codegen.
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
    let jb = JITBuilder::with_isa(isa, default_libcall_names());
    let mut module = JITModule::new(jb);
    let mut sig = module.make_signature();
    sig.params.push(AbiParam::new(types::I64));
    sig.returns.push(AbiParam::new(types::I64));
    let func_id = module
        .declare_function("adytum_jit_array_fn", Linkage::Export, &sig)
        .map_err(jit_err)?;
    let mut ctx = module.make_context();
    ctx.func.name = UserFuncName::user(0, func_id.as_u32());
    ctx.func.signature = sig;
    let mut fbc = FunctionBuilderContext::new();
    {
        let mut bcx = FunctionBuilder::new(&mut ctx.func, &mut fbc);
        let entry = bcx.create_block();
        bcx.append_block_params_for_function_params(entry);
        bcx.switch_to_block(entry);
        let slot_ptr = bcx.block_params(entry)[0];
        let deopt_block = bcx.create_block();

        let mut decls: Vec<(String, Variable)> = Vec::with_capacity(scalar_vars.len());
        for name in &scalar_vars {
            let var = bcx.declare_var(types::F64);
            let init = match func.params.iter().position(|p| p == name) {
                Some(pi) => {
                    let addr = bcx.ins().iadd_imm_s(slot_ptr, (pi as i64 + 1) * SLOT_BYTES);
                    bcx.ins()
                        .load(types::F64, MemFlagsData::new(), addr, SCALAR_OFF)
                }
                None => bcx.ins().f64const(0.0),
            };
            bcx.def_var(var, init);
            decls.push((name.clone(), var));
        }
        let var_of = |name: &str, decls: &[(String, Variable)]| -> Result<Variable, AdytumError> {
            decls
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, v)| *v)
                .ok_or_else(|| rt_error("Adytum:Jit", format!("unknown variable '{name}'")))
        };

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
        let mut blocks: HashMap<usize, Block> = HashMap::new();
        blocks.insert(0, entry);
        for &target in &target_indices {
            blocks.entry(target).or_insert_with(|| bcx.create_block());
        }

        let mut stack: Vec<AVal> = Vec::new();
        let mut terminated = false;
        let mut temps: HashMap<usize, Variable> = HashMap::new();
        struct LoopSlot {
            var: Variable,
            limit: Variable,
            step: Variable,
            single: bool,
        }
        let mut loop_slots: HashMap<String, LoopSlot> = HashMap::new();

        macro_rules! ps {
            ($stack:expr) => {
                match pop_scalar(&mut $stack) {
                    Ok(v) => v,
                    Err(why) => return Ok(JitResult::NotEligible(why.into())),
                }
            };
        }

        for (pc, insn) in func.code.iter().enumerate() {
            if pc != 0 {
                if let Some(&block) = blocks.get(&pc) {
                    if !terminated {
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
                    stack.push(AVal::Scalar(c));
                }
                Insn::Load(name) | Insn::LoadOrEmpty(name) => match array_idx.get(name.as_str()) {
                    Some(&si) => stack.push(AVal::Slot(si)),
                    None => {
                        let var = var_of(name, &decls)?;
                        let v = bcx.use_var(var);
                        stack.push(AVal::Scalar(v));
                    }
                },
                Insn::Store(name) => {
                    let v = ps!(stack);
                    let var = var_of(name, &decls)?;
                    bcx.def_var(var, v);
                }
                Insn::Pop => {
                    stack.pop();
                }
                Insn::StoreTemp(k) => {
                    let v = ps!(stack);
                    let var = *temps
                        .entry(*k)
                        .or_insert_with(|| bcx.declare_var(types::F64));
                    bcx.def_var(var, v);
                }
                Insn::LoadTemp(k) => {
                    let var = *temps
                        .entry(*k)
                        .or_insert_with(|| bcx.declare_var(types::F64));
                    let v = bcx.use_var(var);
                    stack.push(AVal::Scalar(v));
                }
                Insn::EndPush | Insn::EndPushVar(_) => {}
                Insn::Call { name, nargs, nout }
                    if (name == "numel" || name == "length") && *nargs == 1 && *nout <= 1 =>
                {
                    match stack.pop() {
                        Some(AVal::Slot(si)) => {
                            let base = bcx.ins().iadd_imm_s(slot_ptr, (si as i64 + 1) * SLOT_BYTES);
                            let len =
                                bcx.ins()
                                    .load(types::I64, MemFlagsData::new(), base, LEN_OFF);
                            let v = bcx.ins().fcvt_from_sint(types::F64, len);
                            stack.push(AVal::Scalar(v));
                        }
                        Some(AVal::Scalar(_)) => {
                            let one = bcx.ins().f64const(1.0);
                            stack.push(AVal::Scalar(one));
                        }
                        _ => {
                            return Ok(JitResult::NotEligible(
                                "numel/length of a non-scalar stack value".into(),
                            ));
                        }
                    }
                }
                Insn::Call { name, nargs, nout }
                    if crate::scalar_builtin_eligible(name, *nargs, *nout) =>
                {
                    let r = match name.as_str() {
                        "abs" => {
                            let a = ps!(stack);
                            bcx.ins().fabs(a)
                        }
                        "sqrt" => {
                            let a = ps!(stack);
                            bcx.ins().sqrt(a)
                        }
                        "floor" => {
                            let a = ps!(stack);
                            bcx.ins().floor(a)
                        }
                        "ceil" => {
                            let a = ps!(stack);
                            bcx.ins().ceil(a)
                        }
                        "min" => {
                            let b = ps!(stack);
                            let a = ps!(stack);
                            bcx.ins().fmin(a, b)
                        }
                        "max" => {
                            let b = ps!(stack);
                            let a = ps!(stack);
                            bcx.ins().fmax(a, b)
                        }
                        "sum" | "prod" | "mean" => {
                            // Array reduce: pop an array slot, loop over
                            // elements; scalar fallback for scalar args.
                            let v = stack.pop();
                            match v {
                                Some(AVal::Scalar(x)) => x,
                                Some(AVal::Slot(si)) => {
                                    let base = bcx
                                        .ins()
                                        .iadd_imm_s(slot_ptr, (si as i64 + 1) * SLOT_BYTES);
                                    let ptr = bcx.ins().load(
                                        types::I64,
                                        MemFlagsData::new(),
                                        base,
                                        PTR_OFF,
                                    );
                                    let len = bcx.ins().load(
                                        types::I64,
                                        MemFlagsData::new(),
                                        base,
                                        LEN_OFF,
                                    );
                                    let zero = bcx.ins().f64const(0.0);
                                    let one = bcx.ins().f64const(1.0);
                                    let init = if name == "prod" { one } else { zero };
                                    let loop_body = bcx.create_block();
                                    let loop_exit = bcx.create_block();
                                    let cont = bcx.create_block();
                                    bcx.ins().jump(loop_body, &[]);
                                    bcx.switch_to_block(loop_body);
                                    let counter = bcx.declare_var(types::I64);
                                    let acc_var = bcx.declare_var(types::F64);
                                    let iconst_val = bcx.ins().iconst(types::I64, 1);
                                    bcx.def_var(counter, iconst_val);
                                    bcx.def_var(acc_var, init);
                                    let counter_val = bcx.use_var(counter);
                                    let done = bcx.ins().icmp(
                                        IntCC::SignedGreaterThanOrEqual,
                                        counter_val,
                                        len,
                                    );
                                    bcx.ins().brif(done, loop_exit, &[], cont, &[]);
                                    let idx = bcx.ins().isub(counter_val, one);
                                    let off = bcx.ins().ishl_imm_s(idx, 3);
                                    let addr = bcx.ins().iadd(ptr, off);
                                    let elem =
                                        bcx.ins().load(types::F64, MemFlagsData::new(), addr, 0);
                                    let acc_val = bcx.use_var(acc_var);
                                    let new_acc = if name == "sum" || name == "mean" {
                                        bcx.ins().fadd(acc_val, elem)
                                    } else {
                                        bcx.ins().fmul(acc_val, elem)
                                    };
                                    let iconst1 = bcx.ins().iconst(types::I64, 1);
                                    let next_counter = bcx.ins().iadd(counter_val, iconst1);
                                    bcx.def_var(counter, next_counter);
                                    bcx.def_var(acc_var, new_acc);
                                    // Back-edge: jump back to loop body
                                    bcx.ins().jump(loop_body, &[]);
                                    bcx.switch_to_block(loop_exit);
                                    let result = bcx.use_var(acc_var);
                                    if name == "mean" {
                                        let n = bcx.ins().fcvt_from_sint(types::F64, len);
                                        bcx.ins().fdiv(result, n)
                                    } else {
                                        result
                                    }
                                }
                                _ => {
                                    return Ok(JitResult::NotEligible(
                                        "sum/prod/mean on non-scalar not supported".into(),
                                    ));
                                }
                            }
                        }
                        "any" | "all" => {
                            let a = ps!(stack);
                            let zero = bcx.ins().f64const(0.0);
                            let nz = bcx
                                .ins()
                                .fcmp(cranelift::prelude::FloatCC::NotEqual, a, zero);
                            let w = bcx.ins().uextend(types::I32, nz);
                            bcx.ins().fcvt_from_uint(types::F64, w)
                        }
                        other => {
                            return Ok(JitResult::NotEligible(format!(
                                "builtin '{other}' not supported by the array tier"
                            )));
                        }
                    };
                    stack.push(AVal::Scalar(r));
                }
                Insn::Call { name, .. } => {
                    return Ok(JitResult::NotEligible(format!("call '{name}'")));
                }
                Insn::CallOrIndex { nargs, nout } => {
                    if *nargs != 1 || *nout > 1 {
                        return Ok(JitResult::NotEligible(
                            "only single-output single-index reads".into(),
                        ));
                    }
                    let idx = ps!(stack);
                    let target = match stack.pop() {
                        Some(AVal::Slot(si)) => si,
                        _ => {
                            return Ok(JitResult::NotEligible(
                                "indexing a non-array target".into(),
                            ));
                        }
                    };
                    let base = bcx
                        .ins()
                        .iadd_imm_s(slot_ptr, (target as i64 + 1) * SLOT_BYTES);
                    let ptr = bcx
                        .ins()
                        .load(types::I64, MemFlagsData::new(), base, PTR_OFF);
                    let len = bcx
                        .ins()
                        .load(types::I64, MemFlagsData::new(), base, LEN_OFF);
                    let i = bcx.ins().fcvt_to_sint_sat(types::I64, idx);
                    let one = bcx.ins().iconst(types::I64, 1);
                    let ge1 = bcx.ins().icmp(IntCC::SignedGreaterThanOrEqual, i, one);
                    let le = bcx.ins().icmp(IntCC::SignedLessThanOrEqual, i, len);
                    let ok = bcx.ins().band(ge1, le);
                    let cont = bcx.create_block();
                    bcx.ins().brif(ok, cont, &[], deopt_block, &[]);
                    bcx.switch_to_block(cont);
                    let i0 = bcx.ins().isub(i, one);
                    let off = bcx.ins().ishl_imm_s(i0, 3);
                    let addr = bcx.ins().iadd(ptr, off);
                    let val = bcx.ins().load(types::F64, MemFlagsData::new(), addr, 0);
                    stack.push(AVal::Scalar(val));
                }
                Insn::IndexWriteVar { name, .. } => {
                    let value = ps!(stack);
                    let idx = ps!(stack);
                    let Some(&si) = array_idx.get(name.as_str()) else {
                        return Ok(JitResult::NotEligible(
                            "array write to a non-array variable".into(),
                        ));
                    };
                    let base = bcx.ins().iadd_imm_s(slot_ptr, (si as i64 + 1) * SLOT_BYTES);
                    let ptr = bcx
                        .ins()
                        .load(types::I64, MemFlagsData::new(), base, PTR_OFF);
                    let len = bcx
                        .ins()
                        .load(types::I64, MemFlagsData::new(), base, LEN_OFF);
                    let i = bcx.ins().fcvt_to_sint_sat(types::I64, idx);
                    let one = bcx.ins().iconst(types::I64, 1);
                    let ge1 = bcx.ins().icmp(IntCC::SignedGreaterThanOrEqual, i, one);
                    let le = bcx.ins().icmp(IntCC::SignedLessThanOrEqual, i, len);
                    let ok = bcx.ins().band(ge1, le);
                    let cont = bcx.create_block();
                    bcx.ins().brif(ok, cont, &[], deopt_block, &[]);
                    bcx.switch_to_block(cont);
                    let i0 = bcx.ins().isub(i, one);
                    let off = bcx.ins().ishl_imm_s(i0, 3);
                    let addr = bcx.ins().iadd(ptr, off);
                    bcx.ins().store(MemFlagsData::new(), value, addr, 0);
                }
                Insn::Bin(op) => {
                    let b = ps!(stack);
                    let a = ps!(stack);
                    if matches!(op, BinOp::Colon) {
                        let step = bcx.ins().f64const(1.0);
                        stack.push(AVal::Range {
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
                        stack.push(AVal::Scalar(r));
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
                    stack.push(AVal::Scalar(r));
                }
                Insn::Colon3 => {
                    let end = ps!(stack);
                    let step = ps!(stack);
                    let start = ps!(stack);
                    stack.push(AVal::Range { start, step, end });
                }
                Insn::Un(UnOp::Neg) => {
                    let v = ps!(stack);
                    let r = bcx.ins().fneg(v);
                    stack.push(AVal::Scalar(r));
                }
                Insn::Un(UnOp::Plus) => {
                    let v = ps!(stack);
                    stack.push(AVal::Scalar(v));
                }
                Insn::Un(UnOp::Not) => {
                    let v = ps!(stack);
                    let zero = bcx.ins().f64const(0.0);
                    let is_zero = bcx.ins().fcmp(cranelift::prelude::FloatCC::Equal, v, zero);
                    let widened = bcx.ins().uextend(types::I32, is_zero);
                    let r = bcx.ins().fcvt_from_uint(types::F64, widened);
                    stack.push(AVal::Scalar(r));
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
                        AVal::Range { start, step, end } => {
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
                        AVal::Scalar(v0) => {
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
                        AVal::Slot(_) => {
                            return Ok(JitResult::NotEligible(
                                "for loop over an array value".into(),
                            ));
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
                    let cond = ps!(stack);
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
        if terminated {
            let cont = bcx.create_block();
            bcx.switch_to_block(cont);
        }
        let status_ok = bcx.ins().iconst(types::I64, 0);
        if out_param.is_none() {
            let ov = var_of(out_var, &decls)?;
            let v = bcx.use_var(ov);
            bcx.ins()
                .store(MemFlagsData::new(), v, slot_ptr, SCALAR_OFF);
        }
        bcx.ins().return_(&[status_ok]);
        bcx.switch_to_block(deopt_block);
        let status_deopt = bcx.ins().iconst(types::I64, 1);
        bcx.ins().return_(&[status_deopt]);
        bcx.seal_all_blocks();
        bcx.finalize(frontend_config);
    }
    module.define_function(func_id, &mut ctx).map_err(jit_err)?;
    module.clear_context(&mut ctx);
    module.finalize_definitions().map_err(jit_err)?;
    let ptr = module.get_finalized_function(func_id);
    let array_params: Vec<usize> = func
        .params
        .iter()
        .enumerate()
        .filter(|(_, p)| array_vars.contains(p))
        .map(|(i, _)| i)
        .collect();
    Ok(JitResult::CompiledArrays(JitArrayFunction {
        module,
        ptr,
        params: func.params.clone(),
        array_params,
        out_param: out_param.filter(|i| array_vars.contains(&func.params[*i])),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use adytum_core::{Dims, NumericArray};

    fn scalar(v: f64) -> Value {
        Value::Double(NumericArray::from_column_major(Dims::scalar(), vec![v]))
    }

    fn func(params: Vec<&str>, code: Vec<Insn>, outputs: Vec<&str>) -> FunctionCode {
        FunctionCode {
            name: "arr_test".into(),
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
    fn slot_layout_matches_jit_offsets() {
        assert_eq!(std::mem::size_of::<JitSlot>(), SLOT_BYTES as usize);
        assert_eq!(std::mem::offset_of!(JitSlot, kind), 0);
        assert_eq!(std::mem::offset_of!(JitSlot, scalar), SCALAR_OFF as usize);
        assert_eq!(std::mem::offset_of!(JitSlot, ptr), PTR_OFF as usize);
        assert_eq!(std::mem::offset_of!(JitSlot, len), LEN_OFF as usize);
    }

    #[test]
    fn array_sum_loop_compiles_and_runs() {
        // function s = arrsum(A); s = 0; for i = 1:numel(A); s = s + A(i); end; end
        let f = func(
            vec!["A"],
            vec![
                Insn::Const(scalar(0.0)),
                Insn::Store("s".into()),
                Insn::Const(scalar(1.0)),
                Insn::Load("A".into()),
                Insn::Call {
                    name: "numel".into(),
                    nargs: 1,
                    nout: 1,
                },
                Insn::Bin(BinOp::Colon),
                Insn::LoopInit {
                    var: "i".into(),
                    exit: 15,
                },
                Insn::Load("s".into()),
                Insn::Load("A".into()),
                Insn::EndPush,
                Insn::Load("i".into()),
                Insn::CallOrIndex { nargs: 1, nout: 1 },
                Insn::Bin(BinOp::Add),
                Insn::Store("s".into()),
                Insn::LoopNext {
                    var: "i".into(),
                    target: 7,
                },
                Insn::Halt,
            ],
            vec!["s"],
        );
        match compile_arrays(&f, "s").unwrap() {
            JitResult::CompiledArrays(jit) => {
                let mut data = vec![1.0, 2.0, 3.0, 4.0];
                let mut slots = vec![JitSlot::default(); 2];
                slots[1] = JitSlot::array(data.as_mut_ptr(), data.len() as i64);
                assert_eq!(jit.run_slots(&mut slots), 0);
                assert_eq!(slots[0].scalar, 10.0);
            }
            JitResult::NotEligible(r) => panic!("unexpected fallback: {r}"),
            JitResult::Compiled(_) => panic!("unexpected scalar tier"),
        }
    }

    #[test]
    fn out_of_bounds_index_deopts() {
        // function y = probe(A); y = A(5); end
        let f = func(
            vec!["A"],
            vec![
                Insn::Load("A".into()),
                Insn::EndPush,
                Insn::Const(scalar(5.0)),
                Insn::CallOrIndex { nargs: 1, nout: 1 },
                Insn::Store("y".into()),
                Insn::Halt,
            ],
            vec!["y"],
        );
        match compile_arrays(&f, "y").unwrap() {
            JitResult::CompiledArrays(jit) => {
                let mut data = vec![1.0, 2.0];
                let mut slots = vec![JitSlot::default(); 2];
                slots[1] = JitSlot::array(data.as_mut_ptr(), data.len() as i64);
                assert_eq!(jit.run_slots(&mut slots), 1);
            }
            JitResult::NotEligible(r) => panic!("unexpected fallback: {r}"),
            JitResult::Compiled(_) => panic!("unexpected scalar tier"),
        }
    }
}
