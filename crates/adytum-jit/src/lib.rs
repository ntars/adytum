//! Optional Cranelift JIT fast path for scalar Adytum bytecode (M5).
//!
//! Supported subset: `Const(Double scalar)`, `Load`, `Store`, `Pop`,
//! arithmetic and comparison `Bin` ops, `Un(Neg)`, `Jump`, `JumpIfFalse` and
//! `Halt` over scalar variables and up to four `f64` parameters. Branches and
//! while-style loops are translated with one Cranelift block per jump target.
//! For-range loops (`LoopInit`/`LoopNext`) and array operations stay on the VM.
//!
//! Eligibility is deliberately narrow: a function body made only of
//! `Const(Double scalar)`, `Load`, `Store`, `Bin(+ - * /)` (and the
//! element-wise aliases), `Un(Neg)`, `Pop` and `Halt` over scalar variables
//! and up to four `f64` parameters. Loads must refer to a parameter or to a
//! variable assigned earlier in the same straight-line body; functions that
//! declare globals/persistents are rejected. Anything else returns
//! [`JitResult::NotEligible`] and the VM interpreter stays the reference path.
//!
//! This crate is the single place allowed to use `unsafe` (the JIT call
//! boundary transmutes the finalised code pointer into an `extern "C"`
//! function); everything else in the workspace keeps
//! `unsafe_code = "forbid"`.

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
    /// Not eligible (fall back to the VM); the reason is for diagnostics.
    NotEligible(String),
}

/// True when the instruction belongs to the straight-line scalar subset.
fn eligible_insn(insn: &Insn) -> Option<&'static str> {
    match insn {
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
            | BinOp::Ne,
        ) => None,
        Insn::Un(UnOp::Neg) => None,
        _ => Some("instruction outside the scalar subset"),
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
    for insn in &func.code {
        if let Some(reason) = eligible_insn(insn) {
            return Ok(JitResult::NotEligible(format!("{reason}: {insn:?}")));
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
            _ => {}
        }
    }
    if vars.len() > 64 {
        return Ok(JitResult::NotEligible(
            "more than 64 scalar variables".into(),
        ));
    }
    if !vars.iter().any(|v| v == out_var) {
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
    let mut module = JITModule::new(JITBuilder::with_isa(isa, default_libcall_names()));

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
            if let Insn::Jump(t) | Insn::JumpIfFalse(t) = insn {
                target_indices.insert(*t);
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
        let mut stack: Vec<CValue> = Vec::new();
        let mut terminated = false;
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
                Insn::Const(Value::Double(a)) => {
                    let c = bcx.ins().f64const(a.data()[0]);
                    stack.push(c);
                }
                Insn::Load(name) => {
                    let var = var_of(name, &decls)?;
                    let v = bcx.use_var(var);
                    stack.push(v);
                }
                Insn::Store(name) => {
                    let var = var_of(name, &decls)?;
                    let v = stack
                        .pop()
                        .ok_or_else(|| rt_error("Adytum:Jit", "value stack underflow"))?;
                    bcx.def_var(var, v);
                }
                Insn::Pop => {
                    stack.pop();
                }
                Insn::Bin(op) => {
                    let b = stack
                        .pop()
                        .ok_or_else(|| rt_error("Adytum:Jit", "value stack underflow"))?;
                    let a = stack
                        .pop()
                        .ok_or_else(|| rt_error("Adytum:Jit", "value stack underflow"))?;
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
                    stack.push(r);
                }
                Insn::Un(UnOp::Neg) => {
                    let v = stack
                        .pop()
                        .ok_or_else(|| rt_error("Adytum:Jit", "value stack underflow"))?;
                    let r = bcx.ins().fneg(v);
                    stack.push(r);
                }
                Insn::Jump(t) => {
                    let block = *blocks.entry(*t).or_insert_with(|| bcx.create_block());
                    bcx.ins().jump(block, &[]);
                    blocks.entry(pc + 1).or_insert_with(|| bcx.create_block());
                    terminated = true;
                }
                Insn::JumpIfFalse(t) => {
                    let cond = stack
                        .pop()
                        .ok_or_else(|| rt_error("Adytum:Jit", "value stack underflow"))?;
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
        let out_var = var_of(out_var, &decls)?;
        let out: CValue = bcx.use_var(out_var);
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
}
