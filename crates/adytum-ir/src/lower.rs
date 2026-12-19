//! AST → bytecode lowering with scope analysis.
//!
//! Name resolution follows the MATLAB "variable-first" rule: any name that is
//! assigned anywhere in a function is compiled as a variable; other names
//! become function calls (resolved at runtime against local functions, then
//! builtins).

use std::collections::HashSet;

use adytum_core::{CharArray, Complex, Value};
use adytum_syntax::ast::{Expr, ExprKind, FunctionDef, Program, Stmt, StmtKind};
use adytum_syntax::token::{NumberLit, Op};

use crate::bytecode::{BinOp, FileKind, FunctionCode, Insn, Unit, UnOp};

/// Temporary-slot allocation for assignment lowering.
#[derive(Default)]
struct Temps {
    next: usize,
}

impl Temps {
    fn alloc(&mut self) -> usize {
        let slot = self.next;
        self.next += 1;
        slot
    }
}

/// Loop fixup bookkeeping for `break` / `continue`.
#[derive(Default)]
struct LoopCtx {
    /// Instruction indices of `break` jumps to patch.
    breaks: Vec<usize>,
    /// Instruction indices of `continue` jumps to patch.
    continues: Vec<usize>,
}

/// Lowers a parsed program into an executable [`Unit`].
pub fn lower(program: &Program, unit_name: &str) -> Unit {
    let mut functions: Vec<FunctionCode> = Vec::new();
    let main_is_function = matches!(
        program.body.first().map(|s| &s.kind),
        Some(StmtKind::Function(_))
    );
    if main_is_function {
        let mut defs = Vec::new();
        for stmt in &program.body {
            if let StmtKind::Function(def) = &stmt.kind {
                defs.push(def);
            }
        }
        let mut compiled = Vec::new();
        for (index, def) in defs.iter().enumerate() {
            compiled.push(compile_function(def, index > 0, &mut functions));
        }
        let mut main = compiled.remove(0);
        // Local functions become callable through the unit table.
        let _ = &mut main;
        return Unit {
            name: unit_name.to_string(),
            kind: FileKind::Function,
            main,
            functions,
        };
    }

    let mut main_stmts = Vec::new();
    for stmt in &program.body {
        if let StmtKind::Function(def) = &stmt.kind {
            functions.push(compile_function(def, true, &mut functions));
        } else {
            main_stmts.push(stmt);
        }
    }
    let mut main = FunctionCode {
        name: String::new(),
        outputs: Vec::new(),
        params: Vec::new(),
        code: Vec::new(),
        is_function: false,
    };
    compile_body(main_stmts, &[], &mut main, &mut functions);
    Unit { name: unit_name.to_string(), kind: FileKind::Script, main, functions }
}

fn compile_function(
    def: &FunctionDef,
    is_local: bool,
    functions: &mut Vec<FunctionCode>,
) -> FunctionCode {
    let _ = is_local;
    let mut code = FunctionCode {
        name: def.name.clone(),
        outputs: def.outputs.iter().filter(|n| n.as_str() != "~").cloned().collect(),
        params: def.params.clone(),
        code: Vec::new(),
        is_function: true,
    };
    compile_body(&def.body, &def.params, &mut code, functions);
    code
}

/// Compiles one function/script body: scope analysis, statement lowering,
/// anonymous-function registration.
fn compile_body(
    stmts: &[&Stmt],
    params: &[String],
    out: &mut FunctionCode,
    functions: &mut Vec<FunctionCode>,
) {
    let mut scope = Scope::default();
    for param in params {
        scope.assigned.insert(param.clone());
    }
    for output in &out.outputs {
        if output != "~" {
            scope.assigned.insert(output.clone());
        }
    }
    collect_locals_stmts(stmts, &mut scope.assigned, &mut scope.globals, &mut scope.persistents);
    let mut loops: Vec<LoopCtx> = Vec::new();
    let mut temps = Temps::default();
    for stmt in stmts {
        lower_stmt(stmt, &mut out.code, &scope, functions, &mut loops, &mut temps);
    }
    out.code.push(Insn::Halt);
}

#[derive(Default)]
struct Scope {
    /// Names that are assigned anywhere in the function (variable rule).
    assigned: HashSet<String>,
    /// Names declared `global`.
    globals: HashSet<String>,
    /// Names declared `persistent`.
    persistents: HashSet<String>,
}

fn collect_locals_stmts(
    stmts: &[&Stmt],
    assigned: &mut HashSet<String>,
    globals: &mut HashSet<String>,
    persistents: &mut HashSet<String>,
) {
    for stmt in stmts {
        collect_locals_one(stmt, assigned, globals, persistents);
    }
}

fn collect_locals_stmts_owned(
    stmts: &[Stmt],
    assigned: &mut HashSet<String>,
    globals: &mut HashSet<String>,
    persistents: &mut HashSet<String>,
) {
    for stmt in stmts {
        collect_locals_one(stmt, assigned, globals, persistents);
    }
}

fn collect_locals_one(
    stmt: &Stmt,
    assigned: &mut HashSet<String>,
    globals: &mut HashSet<String>,
    persistents: &mut HashSet<String>,
) {
    match &stmt.kind {
        StmtKind::Assign { targets, .. } => {
            for target in targets {
                collect_target_names(target, assigned);
            }
        }
        StmtKind::Global { names } => {
            for name in names {
                assigned.insert(name.clone());
                globals.insert(name.clone());
            }
        }
        StmtKind::Persistent { names } => {
            for name in names {
                assigned.insert(name.clone());
                persistents.insert(name.clone());
            }
        }
        StmtKind::For { var, body, .. } => {
            assigned.insert(var.clone());
            collect_locals_stmts_owned(body, assigned, globals, persistents);
        }
        StmtKind::While { body, .. } => {
            collect_locals_stmts_owned(body, assigned, globals, persistents);
        }
        StmtKind::If { branches, else_body } => {
            for (_, body) in branches {
                collect_locals_stmts_owned(body, assigned, globals, persistents);
            }
            if let Some(body) = else_body {
                collect_locals_stmts_owned(body, assigned, globals, persistents);
            }
        }
        StmtKind::Switch { cases, otherwise, .. } => {
            for (_, body) in cases {
                collect_locals_stmts_owned(body, assigned, globals, persistents);
            }
            if let Some(body) = otherwise {
                collect_locals_stmts_owned(body, assigned, globals, persistents);
            }
        }
        StmtKind::Try { body, catch_var, catch_body } => {
            collect_locals_stmts_owned(body, assigned, globals, persistents);
            if let Some(var) = catch_var {
                assigned.insert(var.clone());
            }
            collect_locals_stmts_owned(catch_body, assigned, globals, persistents);
        }
        _ => {}
    }
}

fn collect_target_names(target: &Expr, assigned: &mut HashSet<String>) {
    match &target.kind {
        ExprKind::Ident(name) => {
            assigned.insert(name.clone());
        }
        ExprKind::Index { target, .. }
        | ExprKind::Field { target, .. }
        | ExprKind::DynField { target, .. } => collect_target_names(target, assigned),
        _ => {}
    }
}

fn number_value(number: &NumberLit) -> Value {
    if number.imaginary {
        Value::complex_scalar(Complex::new(0.0, number.value))
    } else {
        Value::scalar(number.value)
    }
}

fn lower_stmt(
    stmt: &Stmt,
    code: &mut Vec<Insn>,
    scope: &Scope,
    functions: &mut Vec<FunctionCode>,
    loops: &mut Vec<LoopCtx>,
    temps: &mut Temps,
) {
    match &stmt.kind {
        StmtKind::Assign { targets, value } => {
            lower_assignment(targets, value, stmt.suppressed, code, scope, functions, temps);
        }
        StmtKind::Expr(expr) => {
            lower_expr(expr, code, scope, functions, temps);
            if stmt.suppressed {
                code.push(Insn::Pop);
            } else {
                code.push(Insn::Display);
            }
        }
        StmtKind::Command { name, args } => {
            for arg in args {
                code.push(Insn::Const(Value::Char(CharArray::row(arg))));
            }
            code.push(Insn::Call { name: name.clone(), nargs: args.len(), nout: 0 });
        }
        StmtKind::If { branches, else_body } => {
            let mut jumps = Vec::new();
            for (index, (cond, body)) in branches.iter().enumerate() {
                lower_expr(cond, code, scope, functions, temps);
                let jump_to_next = code.len();
                code.push(Insn::JumpIfFalse(usize::MAX));
                for s in body {
                    lower_stmt(s, code, scope, functions, loops, temps);
                }
                if index + 1 < branches.len() || else_body.is_some() {
                    jumps.push(code.len());
                    code.push(Insn::Jump(usize::MAX));
                }
                let next = code.len();
                code[jump_to_next] = Insn::JumpIfFalse(next);
            }
            if let Some(body) = else_body {
                for s in body {
                    lower_stmt(s, code, scope, functions, loops, temps);
                }
            }
            let end = code.len();
            for at in jumps {
                code[at] = Insn::Jump(end);
            }
        }
        StmtKind::For { var, iter, body, .. } => {
            lower_expr(iter, code, scope, functions, temps);
            let init_pc = code.len();
            code.push(Insn::LoopInit { var: var.clone(), exit: usize::MAX });
            let target = code.len();
            let mut ctx = LoopCtx::default();
            loops.push(std::mem::take(&mut ctx));
            for s in body {
                lower_stmt(s, code, scope, functions, loops, temps);
            }
            let ctx = loops.pop().unwrap_or_default();
            code.push(Insn::LoopNext { var: var.clone(), target });
            let exit = code.len();
            code[init_pc] = Insn::LoopInit { var: var.clone(), exit };
            for at in ctx.breaks {
                code[at] = Insn::Jump(exit);
            }
            for at in ctx.continues {
                code[at] = Insn::Jump(target);
            }
        }
        StmtKind::While { cond, body } => {
            let target = code.len();
            let mut ctx = LoopCtx::default();
            loops.push(std::mem::take(&mut ctx));
            lower_expr(cond, code, scope, functions, temps);
            let exit_jump = code.len();
            code.push(Insn::JumpIfFalse(usize::MAX));
            for s in body {
                lower_stmt(s, code, scope, functions, loops, temps);
            }
            code.push(Insn::Jump(target));
            let ctx = loops.pop().unwrap_or_default();
            let end = code.len();
            code[exit_jump] = Insn::JumpIfFalse(end);
            for at in ctx.breaks {
                code[at] = Insn::Jump(end);
            }
            for at in ctx.continues {
                code[at] = Insn::Jump(target);
            }
        }
        StmtKind::Switch { expr, cases, otherwise } => {
            lower_expr(expr, code, scope, functions, temps);
            let mut jumps = Vec::new();
            for (case_expr, body) in cases {
                code.push(Insn::Dup);
                match &case_expr.kind {
                    ExprKind::Matrix { rows, brace: true } => {
                        // Cell case list: `case {a, b}` matches any element.
                        let mut match_temps = Vec::new();
                        for row in rows {
                            for element in row {
                                code.push(Insn::Dup);
                                lower_expr(element, code, scope, functions, temps);
                                code.push(Insn::Bin(BinOp::Eq));
                                let slot = temps.alloc();
                                code.push(Insn::StoreTemp(slot));
                                code.push(Insn::Pop); // pop duplicated switch value
                                match_temps.push(slot);
                            }
                        }
                        // OR all matches together.
                        let mut iter = match_temps.into_iter();
                        if let Some(first) = iter.next() {
                            code.push(Insn::LoadTemp(first));
                            for slot in iter {
                                code.push(Insn::LoadTemp(slot));
                                code.push(Insn::Bin(BinOp::Or));
                            }
                        } else {
                            code.push(Insn::Const(Value::logical_scalar(false)));
                        }
                    }
                    _ => {
                        lower_expr(case_expr, code, scope, functions, temps);
                        code.push(Insn::Bin(BinOp::Eq));
                    }
                }
                let skip = code.len();
                code.push(Insn::JumpIfFalse(usize::MAX));
                code.push(Insn::Pop); // matched: pop the switch value
                for s in body {
                    lower_stmt(s, code, scope, functions, loops, temps);
                }
                jumps.push(code.len());
                code.push(Insn::Jump(usize::MAX));
                let next = code.len();
                code[skip] = Insn::JumpIfFalse(next);
            }
            if let Some(body) = otherwise {
                code.push(Insn::Pop);
                for s in body {
                    lower_stmt(s, code, scope, functions, loops, temps);
                }
            } else {
                code.push(Insn::Pop);
            }
            let end = code.len();
            for at in jumps {
                code[at] = Insn::Jump(end);
            }
        }
        StmtKind::Try { body, catch_var, catch_body } => {
            let try_push = code.len();
            code.push(Insn::TryPush(usize::MAX));
            for s in body {
                lower_stmt(s, code, scope, functions, loops, temps);
            }
            let jump_over = code.len();
            code.push(Insn::Jump(usize::MAX));
            let handler_pc = code.len();
            code[try_push] = Insn::TryPush(handler_pc);
            match catch_var {
                Some(var) => code.push(Insn::Store(var.clone())),
                None => code.push(Insn::Pop),
            }
            for s in catch_body {
                lower_stmt(s, code, scope, functions, loops, temps);
            }
            let end = code.len();
            code[jump_over] = Insn::Jump(end);
            code.push(Insn::TryPop);
        }
        StmtKind::Break => {
            let at = code.len();
            code.push(Insn::Jump(usize::MAX));
            match loops.last_mut() {
                Some(ctx) => ctx.breaks.push(at),
                None => code[at] = Insn::Pop, // no enclosing loop: degrade to no-op
            }
        }
        StmtKind::Continue => {
            let at = code.len();
            code.push(Insn::Jump(usize::MAX));
            match loops.last_mut() {
                Some(ctx) => ctx.continues.push(at),
                None => code[at] = Insn::Pop,
            }
        }
        StmtKind::Return => {
            code.push(Insn::Halt);
        }
        StmtKind::Global { .. } | StmtKind::Persistent { .. } => {
            // Handled at scope-analysis time.
        }
        StmtKind::Function(_) => {
            // Local functions are compiled into the unit table.
        }
        StmtKind::ArgumentsBlock | StmtKind::Classdef => {
            // Opaque at M2.
        }
    }
}

fn lower_assignment(
    targets: &[Expr],
    value: &Expr,
    suppressed: bool,
    code: &mut Vec<Insn>,
    scope: &Scope,
    functions: &mut Vec<FunctionCode>,
    temps: &mut Temps,
) {
    if targets.len() == 1 {
        lower_expr(value, code, scope, functions, temps);
        lower_assign_value_on_stack(&targets[0], code, scope, functions, temps);
        if !suppressed {
            if let ExprKind::Ident(name) = &targets[0].kind {
                code.push(Insn::Load(name.clone()));
                code.push(Insn::DisplayVar(name.clone()));
            }
        }
        return;
    }

    // Multi-output: the value must be a function call evaluated with nout.
    let nout = targets.len();
    match &value.kind {
        ExprKind::Index { target, args, brace: false }
            if matches!(target.kind, ExprKind::Ident(name) if !scope.assigned.contains(name_as_str(name))) =>
        {
            if let ExprKind::Ident(name) = target.kind {
                for arg in args {
                    lower_expr(arg, code, scope, functions, temps);
                }
                code.push(Insn::Call { name, nargs: args.len(), nout });
            }
        }
        ExprKind::Ident(name) if !scope.assigned.contains(name) => {
            code.push(Insn::Call { name: name.clone(), nargs: 0, nout });
        }
        _ => {
            lower_expr(value, code, scope, functions, temps);
        }
    }
    for (index, target) in targets.iter().enumerate() {
        if matches!(target.kind, ExprKind::Placeholder) {
            continue;
        }
        code.push(Insn::Pick(nout - index));
        lower_assign_value_on_stack(target, code, scope, functions, temps);
    }
    code.push(Insn::PopN(nout));
}

fn name_as_str(name: &String) -> &str {
    name
}

/// Emits code assigning the top-of-stack value into the lvalue `target`,
/// consuming the value. Re-evaluates container prefix chains for write-back.
fn lower_assign_value_on_stack(
    target: &Expr,
    code: &mut Vec<Insn>,
    scope: &Scope,
    functions: &mut Vec<FunctionCode>,
    temps: &mut Temps,
) {
    match &target.kind {
        ExprKind::Ident(name) => {
            code.push(Insn::Store(name.clone()));
        }
        ExprKind::Placeholder => {
            code.push(Insn::Pop);
        }
        ExprKind::Index { target: inner, args, brace } => {
            let slot = temps.alloc();
            code.push(Insn::StoreTemp(slot));
            lower_expr(inner, code, scope, functions, temps);
            let linear = args.len() == 1;
            code.push(Insn::EndPush);
            for (index, arg) in args.iter().enumerate() {
                lower_index_arg(arg, if linear { usize::MAX } else { index }, code, scope, functions, temps);
            }
            code.push(Insn::LoadTemp(slot));
            code.push(Insn::IndexWrite { brace: *brace, count: args.len() });
            lower_store_container(inner, code, scope, functions, temps);
        }
        ExprKind::Field { target: inner, name } => {
            let slot = temps.alloc();
            code.push(Insn::StoreTemp(slot));
            lower_expr(inner, code, scope, functions, temps);
            code.push(Insn::LoadTemp(slot));
            code.push(Insn::FieldWrite(name.clone()));
            lower_store_container(inner, code, scope, functions, temps);
        }
        ExprKind::DynField { target: inner, name } => {
            let slot = temps.alloc();
            code.push(Insn::StoreTemp(slot));
            lower_expr(inner, code, scope, functions, temps);
            lower_expr(name, code, scope, functions, temps);
            code.push(Insn::LoadTemp(slot));
            code.push(Insn::DynFieldWrite);
            lower_store_container(inner, code, scope, functions, temps);
        }
        _ => {
            code.push(Insn::Pop);
        }
    }
}

/// Emits the write-back of an updated container into its base name.
fn lower_store_container(
    target: &Expr,
    code: &mut Vec<Insn>,
    scope: &Scope,
    functions: &mut Vec<FunctionCode>,
    temps: &mut Temps,
) {
    match &target.kind {
        ExprKind::Ident(_) => {}
        ExprKind::Index { target: inner, args, brace } => {
            let slot = temps.alloc();
            code.push(Insn::StoreTemp(slot));
            lower_expr(inner, code, scope, functions, temps);
            let linear = args.len() == 1;
            code.push(Insn::EndPush);
            for (index, arg) in args.iter().enumerate() {
                lower_index_arg(arg, if linear { usize::MAX } else { index }, code, scope, functions, temps);
            }
            code.push(Insn::LoadTemp(slot));
            code.push(Insn::IndexWrite { brace: *brace, count: args.len() });
            lower_store_container(inner, code, scope, functions, temps);
        }
        ExprKind::Field { target: inner, name } => {
            let slot = temps.alloc();
            code.push(Insn::StoreTemp(slot));
            lower_expr(inner, code, scope, functions, temps);
            code.push(Insn::LoadTemp(slot));
            code.push(Insn::FieldWrite(name.clone()));
            lower_store_container(inner, code, scope, functions, temps);
        }
        ExprKind::DynField { target: inner, name } => {
            let slot = temps.alloc();
            code.push(Insn::StoreTemp(slot));
            lower_expr(inner, code, scope, functions, temps);
            lower_expr(name, code, scope, functions, temps);
            code.push(Insn::LoadTemp(slot));
            code.push(Insn::DynFieldWrite);
            lower_store_container(inner, code, scope, functions, temps);
        }
        _ => {
            code.push(Insn::Pop);
        }
    }
}

fn lower_expr(
    expr: &Expr,
    code: &mut Vec<Insn>,
    scope: &Scope,
    functions: &mut Vec<FunctionCode>,
    temps: &mut Temps,
) {
    match &expr.kind {
        ExprKind::Number(number) => code.push(Insn::Const(number_value(number))),
        ExprKind::String(text) => {
            code.push(Insn::Const(Value::Char(CharArray::row(text))));
        }
        ExprKind::Ident(name) => {
            if scope.assigned.contains(name) {
                code.push(Insn::Load(name.clone()));
            } else {
                code.push(Insn::Call { name: name.clone(), nargs: 0, nout: 1 });
            }
        }
        ExprKind::Colon => code.push(Insn::Const(Value::Colon)),
        ExprKind::Colon3 { start, step, stop } => {
            lower_expr(stop, code, scope, functions, temps);
            lower_expr(step, code, scope, functions, temps);
            lower_expr(start, code, scope, functions, temps);
            code.push(Insn::Colon3);
        }
        ExprKind::End => code.push(Insn::EndVal(usize::MAX)),
        ExprKind::Placeholder => code.push(Insn::Const(Value::scalar(0.0))),
        ExprKind::Binary { op, lhs, rhs } => {
            lower_expr(lhs, code, scope, functions, temps);
            lower_expr(rhs, code, scope, functions, temps);
            code.push(Insn::Bin(bin_op(*op)));
        }
        ExprKind::Unary { op, expr: inner } => {
            lower_expr(inner, code, scope, functions, temps);
            code.push(Insn::Un(match op {
                Op::Plus => UnOp::Plus,
                Op::Minus => UnOp::Neg,
                Op::Not => UnOp::Not,
                _ => UnOp::Plus,
            }));
        }
        ExprKind::Transpose { non_conjugating, expr: inner } => {
            lower_expr(inner, code, scope, functions, temps);
            code.push(Insn::Un(if *non_conjugating {
                UnOp::Transpose
            } else {
                UnOp::Ctranspose
            }));
        }
        ExprKind::Index { target, args, brace } => {
            match &target.kind {
                ExprKind::Ident(name) if !scope.assigned.contains(name) => {
                    // `f(x)` where f is not a variable: a function call.
                    for arg in args {
                        lower_expr(arg, code, scope, functions, temps);
                    }
                    code.push(Insn::Call {
                        name: name.clone(),
                        nargs: args.len(),
                        nout: 1,
                    });
                }
                ExprKind::Ident(name) => {
                    // Variable: runtime decides handle-call vs indexing.
                    code.push(Insn::Load(name.clone()));
                    let linear = args.len() == 1;
                    code.push(Insn::EndPush);
                    for (index, arg) in args.iter().enumerate() {
                        lower_index_arg(
                            arg,
                            if linear { usize::MAX } else { index },
                            code,
                            scope,
                            functions,
                            temps,
                        );
                    }
                    code.push(Insn::CallOrIndex { nargs: args.len(), nout: 1 });
                }
                _ => {
                    lower_expr(target, code, scope, functions, temps);
                    let linear = args.len() == 1;
                    code.push(Insn::EndPush);
                    for (index, arg) in args.iter().enumerate() {
                        lower_index_arg(
                            arg,
                            if linear { usize::MAX } else { index },
                            code,
                            scope,
                            functions,
                            temps,
                        );
                    }
                    code.push(Insn::IndexRead { brace: *brace, count: args.len() });
                }
            }
        }
        ExprKind::Field { target, name } => {
            lower_expr(target, code, scope, functions, temps);
            code.push(Insn::FieldRead(name.clone()));
        }
        ExprKind::DynField { target, name } => {
            lower_expr(target, code, scope, functions, temps);
            lower_expr(name, code, scope, functions, temps);
            code.push(Insn::DynFieldRead);
        }
        ExprKind::Matrix { rows, brace } => {
            lower_matrix(rows, *brace, code, scope, functions, temps);
        }
        ExprKind::AnonFunc { params, body } => {
            let mut captured = Vec::new();
            collect_free_vars(body, params, &mut captured);
            let index = functions.len();
            let mut anon = FunctionCode {
                name: "anonymous".into(),
                outputs: vec!["__anon__".into()],
                params: params.clone(),
                code: Vec::new(),
                is_function: true,
            };
            let mut anon_scope = Scope::default();
            for param in params {
                anon_scope.assigned.insert(param.clone());
            }
            for name in &captured {
                anon_scope.assigned.insert(name.clone());
            }
            let mut anon_temps = Temps::default();
            lower_expr(body, &mut anon.code, &anon_scope, functions, &mut anon_temps);
            anon.code.push(Insn::Store("__anon__".into()));
            anon.code.push(Insn::Halt);
            functions.push(anon);
            for name in &captured {
                code.push(Insn::Load(name.clone()));
            }
            code.push(Insn::AnonFunc { index, params: params.clone(), captured });
        }
        ExprKind::FunctionHandle { name } => {
            code.push(Insn::HandleRef(name.clone()));
        }
        ExprKind::Error => {
            code.push(Insn::Const(Value::empty_double()));
        }
    }
}

/// Lowers one index argument, patching its `end` markers to the dimension.
fn lower_index_arg(
    arg: &Expr,
    dim: usize,
    code: &mut Vec<Insn>,
    scope: &Scope,
    functions: &mut Vec<FunctionCode>,
    temps: &mut Temps,
) {
    if matches!(arg.kind, ExprKind::Colon) {
        code.push(Insn::Const(Value::Colon));
        return;
    }
    let start = code.len();
    lower_expr(arg, code, scope, functions, temps);
    for insn in &mut code[start..] {
        if let Insn::EndVal(d) = insn {
            if *d == usize::MAX {
                *d = dim;
            }
        }
    }
}

fn lower_matrix(
    rows: &[Vec<Expr>],
    brace: bool,
    code: &mut Vec<Insn>,
    scope: &Scope,
    functions: &mut Vec<FunctionCode>,
    temps: &mut Temps,
) {
    let widths: Vec<usize> = rows.iter().map(|row| row.len()).collect();
    for row in rows {
        for element in row {
            lower_expr(element, code, scope, functions, temps);
        }
    }
    code.push(Insn::BuildMatrix { rows: widths, brace });
}

/// Collects the free identifiers of an expression (used for anon captures).
fn collect_free_vars(expr: &Expr, params: &[String], out: &mut Vec<String>) {
    match &expr.kind {
        ExprKind::Ident(name) => {
            if !params.contains(name) && !out.contains(name) {
                out.push(name.clone());
            }
        }
        ExprKind::Binary { lhs, rhs, .. } => {
            collect_free_vars(lhs, params, out);
            collect_free_vars(rhs, params, out);
        }
        ExprKind::Colon3 { start, step, stop } => {
            collect_free_vars(start, params, out);
            collect_free_vars(step, params, out);
            collect_free_vars(stop, params, out);
        }
        ExprKind::Unary { expr: inner, .. } | ExprKind::Transpose { expr: inner, .. } => {
            collect_free_vars(inner, params, out)
        }
        ExprKind::Index { target, args, .. } => {
            collect_free_vars(target, params, out);
            for arg in args {
                collect_free_vars(arg, params, out);
            }
        }
        ExprKind::Field { target, .. } => collect_free_vars(target, params, out),
        ExprKind::DynField { target, name } => {
            collect_free_vars(target, params, out);
            collect_free_vars(name, params, out);
        }
        ExprKind::Matrix { rows, .. } => {
            for row in rows {
                for element in row {
                    collect_free_vars(element, params, out);
                }
            }
        }
        ExprKind::AnonFunc { body, .. } => collect_free_vars(body, params, out),
        _ => {}
    }
}

fn bin_op(op: Op) -> BinOp {
    match op {
        Op::Star => BinOp::Mul,
        Op::Slash => BinOp::Div,
        Op::Backslash => BinOp::Ldiv,
        Op::Caret => BinOp::Pow,
        Op::DotStar => BinOp::ElemMul,
        Op::DotSlash => BinOp::ElemDiv,
        Op::DotBackslash => BinOp::ElemLdiv,
        Op::DotCaret => BinOp::ElemPow,
        Op::Plus => BinOp::Add,
        Op::Minus => BinOp::Sub,
        Op::Eq => BinOp::Eq,
        Op::Ne => BinOp::Ne,
        Op::Lt => BinOp::Lt,
        Op::Le => BinOp::Le,
        Op::Gt => BinOp::Gt,
        Op::Ge => BinOp::Ge,
        Op::And => BinOp::And,
        Op::Or => BinOp::Or,
        Op::Colon => BinOp::Colon,
        _ => BinOp::Add,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use adytum_syntax::parser::parse;

    fn compile(source: &str) -> Unit {
        let program = parse(source);
        assert!(
            program.ast_ok(),
            "diagnostics: {:?}",
            program.diagnostics
        );
        lower(&program.program, "test")
    }

    #[test]
    fn script_lowering_halts() {
        let unit = compile("x = 1;\ny = x + 2;\n");
        assert_eq!(unit.kind, FileKind::Script);
        assert!(matches!(unit.main.code.last(), Some(Insn::Halt)));
    }

    #[test]
    fn function_file_collects_locals() {
        let unit = compile("function y = f(x)\ny = x * 2;\nend\n");
        assert_eq!(unit.kind, FileKind::Function);
        assert_eq!(unit.main.name, "f");
        assert_eq!(unit.main.params, vec!["x"]);
    }

    #[test]
    fn variable_first_rule() {
        let unit = compile("sin = 3;\nx = sin + 1;\ny = cos(0);\n");
        // `sin` is assigned so it must Load, `cos` must Call.
        assert!(unit.main.code.iter().any(|i| matches!(i, Insn::Load(n) if n == "sin")));
        assert!(unit.main.code.iter().any(|i| matches!(i, Insn::Call { name, .. } if name == "cos")));
    }

    #[test]
    fn anonymous_function_compiles_into_table() {
        let unit = compile("f = @(x) x + k;\n");
        assert_eq!(unit.functions.len(), 1);
        assert!(unit.main.code.iter().any(
            |i| matches!(i, Insn::AnonFunc { captured, .. } if captured == &vec!["k".to_string()])
        ));
    }
}
