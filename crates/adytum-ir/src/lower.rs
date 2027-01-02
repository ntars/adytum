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

use crate::bytecode::{BinOp, FileKind, FunctionCode, Insn, UnOp, Unit};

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
    let has_non_function_stmt = program
        .body
        .iter()
        .any(|s| !matches!(s.kind, StmtKind::Function(_)));
    let main_is_function = matches!(
        program.body.first().map(|s| &s.kind),
        Some(StmtKind::Function(_))
    ) && !has_non_function_stmt;
    if main_is_function {
        let mut defs = Vec::new();
        for stmt in &program.body {
            if let StmtKind::Function(def) = &stmt.kind {
                defs.push(def);
            }
        }
        let mut compiled = Vec::new();
        for (index, def) in defs.iter().enumerate() {
            compiled.push(compile_function(def, index > 0, &mut functions, ""));
        }
        let main = compiled.remove(0);
        // Local functions become callable through the unit table.
        functions.extend(compiled);
        let mut unit = Unit {
            name: unit_name.to_string(),
            kind: FileKind::Function,
            main,
            functions,
            classes: Vec::new(),
        };
        compile_classes(&program.body, &mut unit);
        return unit;
    }

    let mut main_stmts = Vec::new();
    for stmt in &program.body {
        if let StmtKind::Function(def) = &stmt.kind {
            let compiled = compile_function(def, true, &mut functions, "");
            functions.push(compiled);
        } else {
            main_stmts.push(stmt.clone());
        }
    }
    let mut main = FunctionCode {
        name: String::new(),
        outputs: Vec::new(),
        params: Vec::new(),
        min_args: 0,
        code: Vec::new(),
        is_function: false,
        globals: Vec::new(),
        persistents: Vec::new(),
        nested: false,
        name_values: Vec::new(),
        spans: Vec::new(),
    };
    compile_body(&main_stmts, &[], &[], &mut main, &mut functions);
    let mut unit = Unit {
        name: unit_name.to_string(),
        kind: FileKind::Script,
        main,
        functions,
        classes: Vec::new(),
    };
    compile_classes(&program.body, &mut unit);
    crate::opt::fold_unit(&mut unit);
    unit
}

/// Compiles `classdef` definitions into class table + methods.
fn compile_classes(body: &[Stmt], unit: &mut Unit) {
    for stmt in body {
        let StmtKind::Classdef(class) = &stmt.kind else {
            continue;
        };
        let properties: Vec<String> = class.properties.iter().map(|p| p.name.clone()).collect();
        let property_defaults: Vec<Option<Value>> = class
            .properties
            .iter()
            .map(|p| p.default.as_ref().and_then(const_literal))
            .collect();
        let property_sizes: Vec<Vec<Option<usize>>> = class
            .properties
            .iter()
            .map(|p| {
                if p.size.is_empty() {
                    return Vec::new();
                }
                let mut dims = Vec::new();
                for expr in &p.size {
                    match &expr.kind {
                        ExprKind::Number(n) if !n.imaginary && n.value >= 0.0 => {
                            dims.push(Some(n.value as usize));
                        }
                        ExprKind::Colon => dims.push(None),
                        _ => return Vec::new(),
                    }
                }
                dims
            })
            .collect();
        let property_classes: Vec<Option<String>> =
            class.properties.iter().map(|p| p.class.clone()).collect();
        let property_validators: Vec<Vec<String>> = class
            .properties
            .iter()
            .map(|p| p.validators.clone())
            .collect();
        let mut methods = Vec::new();
        let mut constructor = None;
        for def in &class.methods {
            let mangled = format!("{}.{}", class.name, def.name);
            let mut compiled = compile_function(def, true, &mut unit.functions, "");
            compiled.name = mangled.clone();
            if def.name == class.name {
                constructor = Some(mangled.clone());
            }
            unit.functions.push(compiled);
            methods.push(mangled);
        }
        // Default-value initialiser: evaluates every property default
        // expression at construction time (obj.<prop> = <expr>).
        let mut init = FunctionCode {
            name: format!("{}.__props__", class.name),
            outputs: vec!["obj".into()],
            params: vec!["obj".into()],
            min_args: 1,
            code: Vec::new(),
            is_function: true,
            globals: Vec::new(),
            persistents: Vec::new(),
            nested: false,
            name_values: Vec::new(),
            spans: Vec::new(),
        };
        {
            let mut scope = Scope::default();
            scope.assigned.insert("obj".to_string());
            let mut init_temps = Temps::default();
            for property in &class.properties {
                if let Some(default) = &property.default {
                    init.code.push(Insn::Load("obj".into()));
                    lower_expr(
                        default,
                        &mut init.code,
                        &scope,
                        &mut unit.functions,
                        &mut init_temps,
                    );
                    init.code.push(Insn::FieldWrite(property.name.clone()));
                    init.code.push(Insn::Store("obj".into()));
                }
            }
            init.code.push(Insn::Load("obj".into()));
            init.code.push(Insn::Halt);
        }
        unit.functions.push(init);

        unit.classes.push(crate::bytecode::ClassInfo {
            name: class.name.clone(),
            properties,
            property_defaults,
            property_sizes,
            property_classes,
            property_validators,
            methods,
            constructor,
            handle: class.handle,
            superclass: class.superclass.clone(),
            private_properties: class.private_properties.clone(),
            private_methods: class.private_methods.clone(),
            events: class.events.clone(),
            enumeration: class.enumeration.clone(),
            protected_properties: class.protected_properties.clone(),
            protected_methods: class.protected_methods.clone(),
            constant_properties: class.constant_properties.clone(),
            get_private_properties: class.get_private_properties.clone(),
            set_private_properties: class.set_private_properties.clone(),
            get_protected_properties: class.get_protected_properties.clone(),
            set_protected_properties: class.set_protected_properties.clone(),
            dependent_properties: class.dependent_properties.clone(),
            sealed: class.sealed,
            abstract_class: class.abstract_class,
            abstract_methods: class.abstract_methods.clone(),
        });
    }
}

/// Extracts a literal default value from a property initialiser expression.
/// Supports numbers (with optional unary sign), char/double-quoted strings,
/// logicals, `[]` and numeric row-vector literals. Anything else returns
/// `None` so the `__props__` initialiser evaluates it at construction time.
fn const_literal(expr: &Expr) -> Option<Value> {
    let numeric = |e: &Expr| -> Option<f64> {
        match &e.kind {
            ExprKind::Number(n) if !n.imaginary => Some(n.value),
            ExprKind::Unary {
                op: Op::Minus,
                expr: inner,
            } => match &inner.kind {
                ExprKind::Number(n) if !n.imaginary => Some(-n.value),
                _ => None,
            },
            ExprKind::Unary {
                op: Op::Plus,
                expr: inner,
            } => match &inner.kind {
                ExprKind::Number(n) if !n.imaginary => Some(n.value),
                _ => None,
            },
            _ => None,
        }
    };
    match &expr.kind {
        ExprKind::Number(_) | ExprKind::Unary { .. } => numeric(expr).map(Value::scalar),
        ExprKind::String(text) => Some(Value::Char(adytum_core::CharArray::row(text))),
        ExprKind::DqString(text) => Some(Value::String(adytum_core::StringArray::scalar(
            text.clone(),
        ))),
        ExprKind::Ident(name) if name == "true" || name == "false" => {
            Some(Value::logical_scalar(name == "true"))
        }
        ExprKind::Matrix { rows, brace: false } => {
            if rows.is_empty() || (rows.len() == 1 && rows[0].is_empty()) {
                return Some(Value::empty_double());
            }
            if rows.len() == 1 {
                let mut vals = Vec::with_capacity(rows[0].len());
                for e in &rows[0] {
                    vals.push(numeric(e)?);
                }
                return Some(Value::Double(adytum_core::NumericArray::from_column_major(
                    adytum_core::Dims::matrix(1, vals.len()),
                    vals,
                )));
            }
            None
        }
        _ => None,
    }
}

fn compile_function(
    def: &FunctionDef,
    is_local: bool,
    functions: &mut Vec<FunctionCode>,
    prefix: &str,
) -> FunctionCode {
    let _ = is_local;
    let mut code = FunctionCode {
        name: def.name.clone(),
        outputs: def
            .outputs
            .iter()
            .filter(|n| n.as_str() != "~")
            .cloned()
            .collect(),
        params: def.params.clone(),
        // Plain functions accept fewer trailing parameters (the body checks
        // nargin); arguments blocks raise the minimum below.
        min_args: 0,
        code: Vec::new(),
        is_function: true,
        globals: Vec::new(),
        persistents: Vec::new(),
        nested: false,
        name_values: Vec::new(),
        spans: Vec::new(),
    };
    // Nested function definitions (`function` inside a function body) are
    // compiled into the unit's function table with a parent-qualified name
    // (`Parent.inner`) so same-named nested functions in different parents
    // do not collide.
    let my_prefix = if prefix.is_empty() {
        def.name.clone()
    } else {
        format!("{prefix}.{}", def.name)
    };
    for stmt in &def.body {
        if let StmtKind::Function(inner) = &stmt.kind {
            let child_name = format!("{my_prefix}.{}", inner.name);
            let mut nf = compile_function(inner, true, functions, &my_prefix);
            nf.nested = true;
            nf.name = child_name;
            functions.push(nf);
        }
    }
    compile_body(
        &def.body,
        &def.params,
        &def.param_defaults,
        &mut code,
        functions,
    );
    code
}

/// Compiles one function/script body: scope analysis, statement lowering,
/// anonymous-function registration.
fn compile_body(
    stmts: &[Stmt],
    params: &[String],
    param_defaults: &[Option<Expr>],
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
    collect_locals_stmts_owned(
        stmts,
        &mut scope.assigned,
        &mut scope.globals,
        &mut scope.persistents,
    );
    out.globals = scope.globals.iter().cloned().collect();
    out.persistents = scope.persistents.iter().cloned().collect();
    let mut loops: Vec<LoopCtx> = Vec::new();
    let mut temps = Temps::default();
    // Octave-style parameter default values (`function f(x = 1)`).
    for (idx, default) in param_defaults.iter().enumerate() {
        if let Some(default) = default {
            if idx < out.params.len() && out.params[idx] != "~" {
                out.code.push(Insn::ParamMissing(idx));
                let guard = out.code.len();
                out.code.push(Insn::JumpIfFalse(usize::MAX));
                lower_expr(default, &mut out.code, &scope, functions, &mut temps);
                out.code.push(Insn::Store(out.params[idx].clone()));
                let end = out.code.len();
                out.code[guard] = Insn::JumpIfFalse(end);
                out.min_args = out.min_args.min(idx);
            }
        }
    }
    // `arguments` block prologue: defaults for missing positional parameters
    // and runtime class checks, emitted before the function body.
    // MATLAB allows multiple consecutive `arguments` blocks (typically a
    // positional block followed by `arguments (Repeating)` name-value blocks).
    let arg_blocks: Vec<&adytum_syntax::ast::ArgumentsBlock> = stmts
        .iter()
        .take_while(|s| matches!(s.kind, StmtKind::ArgumentsBlock(_)))
        .filter_map(|s| match &s.kind {
            StmtKind::ArgumentsBlock(b) => Some(b),
            _ => None,
        })
        .collect();
    if !arg_blocks.is_empty() {
        let mut min_args = params.iter().filter(|p| p.as_str() != "varargin").count();
        let mut entries: Vec<&adytum_syntax::ast::ArgEntry> = Vec::new();
        for block in &arg_blocks {
            entries.extend(block.entries.iter());
        }
        for (idx, entry) in entries.iter().enumerate() {
            // Name-value entry (opts.Name) is handled at runtime by the VM;
            // it also makes the options struct optional when it has defaults.
            if entry.field.is_some() {
                if let Some(struct_index) = params.iter().position(|p| p == &entry.name) {
                    min_args = min_args.min(struct_index);
                }
                continue;
            }
            let Some(param_index) = params.iter().position(|p| p == &entry.name) else {
                continue;
            };
            if entry.default.is_some() {
                min_args = min_args.min(param_index);
            }
            if let Some(default) = &entry.default {
                out.code.push(Insn::ParamMissing(param_index));
                let guard = out.code.len();
                out.code.push(Insn::JumpIfFalse(usize::MAX));
                lower_expr(default, &mut out.code, &scope, functions, &mut temps);
                out.code.push(Insn::Store(entry.name.clone()));
                let end = out.code.len();
                out.code[guard] = Insn::JumpIfFalse(end);
            }
            if let Some(class) = &entry.class {
                out.code.push(Insn::CheckClass {
                    name: entry.name.clone(),
                    class: class.clone(),
                });
            }
            if !entry.size.is_empty() {
                // Literal dimensions compile to a static CheckSize; anything
                // else (e.g. `(n,1)` referencing an earlier parameter) is
                // evaluated at runtime into CheckSizeDyn.
                let mut dims: Vec<Option<usize>> = Vec::new();
                let mut literal = true;
                for expr in &entry.size {
                    match &expr.kind {
                        ExprKind::Number(n) if !n.imaginary && n.value >= 0.0 => {
                            dims.push(Some(n.value as usize));
                        }
                        ExprKind::Colon => dims.push(None),
                        _ => literal = false,
                    }
                }
                if literal {
                    out.code.push(Insn::CheckSize {
                        name: entry.name.clone(),
                        dims,
                    });
                } else {
                    for expr in &entry.size {
                        if matches!(expr.kind, ExprKind::Colon) {
                            out.code.push(Insn::Const(Value::Colon));
                        } else {
                            lower_expr(expr, &mut out.code, &scope, functions, &mut temps);
                        }
                    }
                    out.code.push(Insn::CheckSizeDyn {
                        name: entry.name.clone(),
                        count: entry.size.len(),
                    });
                }
            }
            for validator in &entry.validators {
                out.code.push(Insn::CheckValidator {
                    name: entry.name.clone(),
                    validator: validator.clone(),
                });
            }
            let _ = idx;
        }
        out.min_args = min_args;
        // Extract name-value declarations (opts.Name = default) from the
        // arguments block into the function code for runtime binding.
        let mut nv = Vec::new();
        for entry in entries.iter() {
            if let Some(field) = &entry.field {
                let default = entry.default.as_ref().and_then(|expr| match &expr.kind {
                    ExprKind::Number(n) => Some(Value::scalar(n.value)),
                    ExprKind::String(text) => Some(Value::Char(CharArray::row(text))),
                    ExprKind::DqString(text) => Some(Value::String(
                        adytum_core::StringArray::scalar(text.clone()),
                    )),
                    _ => None,
                });
                nv.push(crate::bytecode::NameValueInfo {
                    struct_name: entry.name.clone(),
                    field: field.clone(),
                    default,
                    repeating: entry.repeating,
                });
            }
        }
        out.name_values = nv;
    }
    for stmt in stmts {
        lower_stmt(
            stmt,
            &mut out.code,
            &scope,
            functions,
            &mut loops,
            &mut temps,
            &mut out.spans,
        );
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
        StmtKind::If {
            branches,
            else_body,
        } => {
            for (_, body) in branches {
                collect_locals_stmts_owned(body, assigned, globals, persistents);
            }
            if let Some(body) = else_body {
                collect_locals_stmts_owned(body, assigned, globals, persistents);
            }
        }
        StmtKind::Switch {
            cases, otherwise, ..
        } => {
            for (_, body) in cases {
                collect_locals_stmts_owned(body, assigned, globals, persistents);
            }
            if let Some(body) = otherwise {
                collect_locals_stmts_owned(body, assigned, globals, persistents);
            }
        }
        StmtKind::Try {
            body,
            catch_var,
            catch_body,
        } => {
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
    spans: &mut Vec<(usize, usize)>,
) {
    // Record where this statement starts so the VM can map a failing pc
    // back to a source byte offset.
    spans.push((code.len(), stmt.span.start));
    match &stmt.kind {
        StmtKind::Assign { targets, value } => {
            lower_assignment(
                targets,
                value,
                stmt.suppressed,
                code,
                scope,
                functions,
                temps,
            );
        }
        StmtKind::Expr(expr) => {
            // `whos(...)` as a statement prints its table (MATLAB command
            // semantics); as an assignment target it returns a struct array.
            if let ExprKind::Index {
                target,
                args,
                brace: false,
            } = &expr.kind
            {
                if matches!(&target.kind, ExprKind::Ident(name) if name == "whos" && !scope.assigned.contains(name))
                {
                    for arg in args {
                        lower_expandable_arg(arg, code, scope, functions, temps);
                    }
                    code.push(Insn::Call {
                        name: "whos".into(),
                        nargs: args.len(),
                        nout: 0,
                    });
                    return;
                }
            }
            lower_expr(expr, code, scope, functions, temps);
            // Side-effect-only procedures with no MATLAB output argument must
            // not create `ans` (e.g. `fprintf('\n')` prints only a newline,
            // despite returning the byte count; `disp` prints its own text).
            let void_call = !stmt.suppressed
                && matches!(&expr.kind, ExprKind::Index { target, .. }
                    if matches!(&target.kind, ExprKind::Ident(name)
                        if adytum_core::NO_ANS_BUILTINS.contains(&name.as_str())
                            && !scope.assigned.contains(name)));
            if stmt.suppressed || void_call {
                code.push(Insn::Pop);
            } else {
                code.push(Insn::Display);
            }
        }
        StmtKind::Command { name, args } => {
            for arg in args {
                code.push(Insn::Const(Value::Char(CharArray::row(arg))));
            }
            code.push(Insn::Call {
                name: name.clone(),
                nargs: args.len(),
                nout: 0,
            });
        }
        StmtKind::If {
            branches,
            else_body,
        } => {
            let mut jumps = Vec::new();
            for (index, (cond, body)) in branches.iter().enumerate() {
                lower_expr(cond, code, scope, functions, temps);
                let jump_to_next = code.len();
                code.push(Insn::JumpIfFalse(usize::MAX));
                for s in body {
                    lower_stmt(s, code, scope, functions, loops, temps, spans);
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
                    lower_stmt(s, code, scope, functions, loops, temps, spans);
                }
            }
            let end = code.len();
            for at in jumps {
                code[at] = Insn::Jump(end);
            }
        }
        StmtKind::For {
            var, iter, body, ..
        } => {
            lower_expr(iter, code, scope, functions, temps);
            let init_pc = code.len();
            code.push(Insn::LoopInit {
                var: var.clone(),
                exit: usize::MAX,
            });
            let target = code.len();
            let mut ctx = LoopCtx::default();
            loops.push(std::mem::take(&mut ctx));
            for s in body {
                lower_stmt(s, code, scope, functions, loops, temps, spans);
            }
            let ctx = loops.pop().unwrap_or_default();
            let next_pc = code.len();
            code.push(Insn::LoopNext {
                var: var.clone(),
                target,
            });
            let exit = code.len();
            code[init_pc] = Insn::LoopInit {
                var: var.clone(),
                exit,
            };
            for at in ctx.breaks {
                // `break` in a `for` loop must pop the pending LoopState
                // before leaving, otherwise the next enclosing LoopNext
                // would operate on the wrong frame's loop state.
                code[at] = Insn::LoopBreak { target: exit };
            }
            for at in ctx.continues {
                // `continue` must advance the loop variable (LoopNext), not
                // re-run the body at `target` with the same element.
                code[at] = Insn::Jump(next_pc);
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
                lower_stmt(s, code, scope, functions, loops, temps, spans);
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
        StmtKind::Switch {
            expr,
            cases,
            otherwise,
        } => {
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
                                code.push(Insn::Call {
                                    name: "isequal".into(),
                                    nargs: 2,
                                    nout: 1,
                                });
                                let slot = temps.alloc();
                                code.push(Insn::StoreTemp(slot));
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
                        code.push(Insn::Call {
                            name: "isequal".into(),
                            nargs: 2,
                            nout: 1,
                        });
                    }
                }
                let skip = code.len();
                code.push(Insn::JumpIfFalse(usize::MAX));
                code.push(Insn::Pop); // matched: pop the switch value
                for s in body {
                    lower_stmt(s, code, scope, functions, loops, temps, spans);
                }
                jumps.push(code.len());
                code.push(Insn::Jump(usize::MAX));
                let next = code.len();
                code[skip] = Insn::JumpIfFalse(next);
            }
            if let Some(body) = otherwise {
                code.push(Insn::Pop);
                for s in body {
                    lower_stmt(s, code, scope, functions, loops, temps, spans);
                }
            } else {
                code.push(Insn::Pop);
            }
            let end = code.len();
            for at in jumps {
                code[at] = Insn::Jump(end);
            }
        }
        StmtKind::Try {
            body,
            catch_var,
            catch_body,
        } => {
            let try_push = code.len();
            code.push(Insn::TryPush(usize::MAX));
            for s in body {
                lower_stmt(s, code, scope, functions, loops, temps, spans);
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
                lower_stmt(s, code, scope, functions, loops, temps, spans);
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
        StmtKind::ArgumentsBlock(_) | StmtKind::Classdef(_) => {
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
    // Mark the stack base so a cs-list RHS with more values than targets
    // (e.g. Octave-lenient `[a, b] = s.a` on a 3-element struct array) can
    // be assigned positionally and unwound cleanly.
    code.push(Insn::StackMark);
    match &value.kind {
        ExprKind::Index {
            target,
            args,
            brace: false,
        } if matches!(&target.kind, ExprKind::Ident(name) if !scope.assigned.contains(name)) => {
            if let ExprKind::Ident(name) = &target.kind {
                for arg in args {
                    lower_expandable_arg(arg, code, scope, functions, temps);
                }
                push_arg_names(args, scope, code);
                code.push(Insn::Call {
                    name: name.clone(),
                    nargs: args.len(),
                    nout,
                });
            }
        }
        ExprKind::Ident(name) if !scope.assigned.contains(name) => {
            code.push(Insn::Call {
                name: name.clone(),
                nargs: 0,
                nout,
            });
        }
        _ => {
            // Method call with multiple outputs `[m, i] = obj.method(...)`:
            // CallOrIndex must carry the real `nout`.
            if !lower_call_nout(value, nout, code, scope, functions, temps) {
                // cs-list RHS: `[a, b] = c{:}` / `[a, b] = s.a` expands values.
                lower_expandable_arg(value, code, scope, functions, temps);
            }
        }
    }
    for (index, target) in targets.iter().enumerate() {
        if matches!(target.kind, ExprKind::Placeholder) {
            continue;
        }
        code.push(Insn::PickBottom(index));
        lower_assign_value_on_stack(target, code, scope, functions, temps);
    }
    code.push(Insn::StackUnwind);
    let _ = nout;
}

/// Emits a zero-argument marker call carrying caller-side argument names so
/// `inputname` can report the variable names used at the call site.
fn push_arg_names(args: &[Expr], scope: &Scope, code: &mut Vec<Insn>) {
    let names: Vec<String> = args
        .iter()
        .map(|a| match &a.kind {
            ExprKind::Ident(n) if scope.assigned.contains(n) => n.clone(),
            _ => String::new(),
        })
        .collect();
    code.push(Insn::ArgNames(names));
}

/// Lowers a call-like expression with an explicit output count (multi-output
/// assignment `[a, b] = f(...)` / `[m, i] = obj.method(...)`). Returns false
/// when `value` is not a call form.
fn lower_call_nout(
    value: &Expr,
    nout: usize,
    code: &mut Vec<Insn>,
    scope: &Scope,
    functions: &mut Vec<FunctionCode>,
    temps: &mut Temps,
) -> bool {
    let ExprKind::Index {
        target,
        args,
        brace: false,
    } = &value.kind
    else {
        return false;
    };
    // Plain function call `f(args)` (name not bound as a variable).
    if let ExprKind::Ident(name) = &target.kind {
        if !scope.assigned.contains(name) {
            for arg in args {
                lower_expandable_arg(arg, code, scope, functions, temps);
            }
            push_arg_names(args, scope, code);
            code.push(Insn::Call {
                name: name.clone(),
                nargs: args.len(),
                nout,
            });
            return true;
        }
        // Variable bound to a function handle: `[a,b] = f(x)` must call the
        // handle with the real nout (same shape as single-output indexing).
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
        code.push(Insn::CallOrIndex {
            nargs: args.len(),
            nout,
        });
        return true;
    }
    // Dotted package function call `pkg.f(args)`.
    if let Some(dotted) = dotted_call_name(target, scope) {
        for arg in args {
            lower_expandable_arg(arg, code, scope, functions, temps);
        }
        push_arg_names(args, scope, code);
        code.push(Insn::Call {
            name: dotted,
            nargs: args.len(),
            nout,
        });
        return true;
    }
    // Method call `obj.m(args)` / `s.f.m(args)`: FieldRead yields a bound
    // method handle, then CallOrIndex invokes it with `nout` outputs.
    if matches!(target.kind, ExprKind::Field { .. }) {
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
        code.push(Insn::CallOrIndex {
            nargs: args.len(),
            nout,
        });
        return true;
    }
    false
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
        ExprKind::Index {
            target: inner,
            args,
            brace,
        } => {
            let slot = temps.alloc();
            code.push(Insn::StoreTemp(slot));
            if let ExprKind::Ident(name) = &inner.kind {
                // In-place variable assignment fast path (no load/store of a
                // full copy; the VM mutates the frame variable directly).
                code.push(Insn::EndPushVar(name.clone()));
                for (index, arg) in args.iter().enumerate() {
                    let linear = args.len() == 1;
                    lower_index_arg(
                        arg,
                        if linear { usize::MAX } else { index },
                        code,
                        scope,
                        functions,
                        temps,
                    );
                }
                code.push(Insn::LoadTemp(slot));
                code.push(Insn::IndexWriteVar {
                    name: name.clone(),
                    brace: *brace,
                    count: args.len(),
                });
                return;
            }
            lower_container_read(inner, code, scope, functions, temps);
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
            code.push(Insn::LoadTemp(slot));
            code.push(Insn::IndexWrite {
                brace: *brace,
                count: args.len(),
            });
            lower_store_container(inner, code, scope, functions, temps);
        }
        ExprKind::Field {
            target: inner,
            name,
        } => {
            let slot = temps.alloc();
            code.push(Insn::StoreTemp(slot));
            lower_container_read(inner, code, scope, functions, temps);
            code.push(Insn::LoadTemp(slot));
            code.push(Insn::FieldWrite(name.clone()));
            lower_store_container(inner, code, scope, functions, temps);
        }
        ExprKind::DynField {
            target: inner,
            name,
        } => {
            let slot = temps.alloc();
            code.push(Insn::StoreTemp(slot));
            lower_container_read(inner, code, scope, functions, temps);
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

/// Reads the container of an lvalue chain; an undefined base name starts as
/// an empty `0x0` double so assignment can create it.
fn lower_container_read(
    target: &Expr,
    code: &mut Vec<Insn>,
    scope: &Scope,
    functions: &mut Vec<FunctionCode>,
    temps: &mut Temps,
) {
    match &target.kind {
        ExprKind::Ident(name) => code.push(Insn::LoadOrEmpty(name.clone())),
        ExprKind::Field {
            target: inner,
            name,
        } => {
            lower_container_read(inner, code, scope, functions, temps);
            code.push(Insn::FieldRead(name.clone()));
        }
        ExprKind::DynField {
            target: inner,
            name,
        } => {
            lower_container_read(inner, code, scope, functions, temps);
            lower_expr(name, code, scope, functions, temps);
            code.push(Insn::DynFieldRead);
        }
        ExprKind::Index {
            target: inner,
            args,
            brace,
        } => {
            lower_container_read(inner, code, scope, functions, temps);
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
            code.push(Insn::IndexReadMaybe {
                brace: *brace,
                count: args.len(),
            });
        }
        _ => lower_expr(target, code, scope, functions, temps),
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
        ExprKind::Ident(name) => code.push(Insn::Store(name.clone())),
        ExprKind::Index {
            target: inner,
            args,
            brace,
        } => {
            let slot = temps.alloc();
            code.push(Insn::StoreTemp(slot));
            lower_container_read(inner, code, scope, functions, temps);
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
            code.push(Insn::LoadTemp(slot));
            code.push(Insn::IndexWrite {
                brace: *brace,
                count: args.len(),
            });
            lower_store_container(inner, code, scope, functions, temps);
        }
        ExprKind::Field {
            target: inner,
            name,
        } => {
            let slot = temps.alloc();
            code.push(Insn::StoreTemp(slot));
            lower_container_read(inner, code, scope, functions, temps);
            code.push(Insn::LoadTemp(slot));
            code.push(Insn::FieldWrite(name.clone()));
            lower_store_container(inner, code, scope, functions, temps);
        }
        ExprKind::DynField {
            target: inner,
            name,
        } => {
            let slot = temps.alloc();
            code.push(Insn::StoreTemp(slot));
            lower_container_read(inner, code, scope, functions, temps);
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
        ExprKind::DqString(text) => {
            code.push(Insn::Const(Value::String(
                adytum_core::StringArray::scalar(text.clone()),
            )));
        }
        ExprKind::Ident(name) => {
            if scope.assigned.contains(name) {
                code.push(Insn::Load(name.clone()));
            } else {
                code.push(Insn::Call {
                    name: name.clone(),
                    nargs: 0,
                    nout: 1,
                });
            }
        }
        ExprKind::Colon => code.push(Insn::Const(Value::Colon)),
        ExprKind::Colon3 { start, step, stop } => {
            lower_expr(start, code, scope, functions, temps);
            lower_expr(step, code, scope, functions, temps);
            lower_expr(stop, code, scope, functions, temps);
            code.push(Insn::Colon3);
        }
        ExprKind::End => code.push(Insn::EndVal(usize::MAX)),
        ExprKind::Placeholder => code.push(Insn::Const(Value::scalar(0.0))),
        ExprKind::Binary { op, lhs, rhs } => match op {
            Op::ShortAnd => {
                lower_expr(lhs, code, scope, functions, temps);
                let patch = code.len();
                code.push(Insn::ShortAnd(usize::MAX));
                lower_expr(rhs, code, scope, functions, temps);
                code.push(Insn::ShortAndEnd);
                let end = code.len();
                code[patch] = Insn::ShortAnd(end);
            }
            Op::ShortOr => {
                lower_expr(lhs, code, scope, functions, temps);
                let patch = code.len();
                code.push(Insn::ShortOr(usize::MAX));
                lower_expr(rhs, code, scope, functions, temps);
                code.push(Insn::ShortOrEnd);
                let end = code.len();
                code[patch] = Insn::ShortOr(end);
            }
            _ => {
                lower_expr(lhs, code, scope, functions, temps);
                lower_expr(rhs, code, scope, functions, temps);
                code.push(Insn::Bin(bin_op(*op)));
            }
        },
        ExprKind::Unary { op, expr: inner } => {
            lower_expr(inner, code, scope, functions, temps);
            code.push(Insn::Un(match op {
                Op::Plus => UnOp::Plus,
                Op::Minus => UnOp::Neg,
                Op::Not => UnOp::Not,
                _ => UnOp::Plus,
            }));
        }
        ExprKind::Transpose {
            non_conjugating,
            expr: inner,
        } => {
            lower_expr(inner, code, scope, functions, temps);
            code.push(Insn::Un(if *non_conjugating {
                UnOp::Transpose
            } else {
                UnOp::Ctranspose
            }));
        }
        ExprKind::Index {
            target,
            args,
            brace,
        } => {
            match &target.kind {
                ExprKind::Ident(name) if !*brace && !scope.assigned.contains(name) => {
                    // `f(x)` where f is not a variable: a function call.
                    for arg in args {
                        lower_expandable_arg(arg, code, scope, functions, temps);
                    }
                    push_arg_names(args, scope, code);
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
                    if *brace {
                        code.push(Insn::IndexRead {
                            brace: true,
                            count: args.len(),
                            expand: args.iter().any(|a| matches!(a.kind, ExprKind::Colon)),
                        });
                    } else {
                        code.push(Insn::CallOrIndex {
                            nargs: args.len(),
                            nout: 1,
                        });
                    }
                }
                _ => {
                    // `pkg.fn(...)` where `pkg` is not a variable: a dotted
                    // package function call.
                    if let Some(dotted) = dotted_call_name(target, scope) {
                        for arg in args {
                            lower_expandable_arg(arg, code, scope, functions, temps);
                        }
                        push_arg_names(args, scope, code);
                        code.push(Insn::Call {
                            name: dotted,
                            nargs: args.len(),
                            nout: 1,
                        });
                        return;
                    }
                    //  where obj is a variable: FieldRead
                    // yields a bound-method handle, then CallOrIndex invokes it.
                    let mut field_root_assigned = false;
                    if let ExprKind::Field { target: base, .. } = &target.kind {
                        if let ExprKind::Ident(base_name) = &base.kind {
                            field_root_assigned = scope.assigned.contains(base_name);
                        }
                    }
                    lower_expr(target, code, scope, functions, temps);
                    if field_root_assigned && !*brace {
                        // `s.a(end, 2)`: CallOrIndex pops the end marker, so
                        // push it and lower index args through `end` support.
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
                        code.push(Insn::CallOrIndex {
                            nargs: args.len(),
                            nout: 1,
                        });
                        return;
                    }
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
                    if *brace {
                        code.push(Insn::IndexRead {
                            brace: true,
                            count: args.len(),
                            expand: args.iter().any(|a| matches!(a.kind, ExprKind::Colon)),
                        });
                    } else {
                        // `c{1}(5)` / `f()(x)`: the result may be a function
                        // handle, so let the runtime decide call vs index.
                        code.push(Insn::CallOrIndex {
                            nargs: args.len(),
                            nout: 1,
                        });
                    }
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
        ExprKind::AnonFunc { params, body, text } => {
            let mut captured = Vec::new();
            collect_free_vars(body, params, &mut captured);
            let mut anon = FunctionCode {
                name: "anonymous".into(),
                outputs: vec!["__anon__".into()],
                params: params.clone(),
                min_args: params.len(),
                code: Vec::new(),
                is_function: true,
                globals: Vec::new(),
                persistents: Vec::new(),
                nested: false,
                name_values: Vec::new(),
                spans: Vec::new(),
            };
            let mut anon_scope = Scope::default();
            for param in params {
                anon_scope.assigned.insert(param.clone());
            }
            // Captured names are NOT forced into `assigned`: inside the body
            // a captured variable or a function name compiles to `Call`, and
            // the VM's dynamic variable-first resolution picks the captured
            // value when present (so `@(x) sin(x)` and captured handles both
            // work). The closure snapshots captured names at AnonFunc time.
            let mut anon_temps = Temps::default();
            lower_expr(
                body,
                &mut anon.code,
                &anon_scope,
                functions,
                &mut anon_temps,
            );
            anon.code.push(Insn::Store("__anon__".into()));
            anon.code.push(Insn::Halt);
            // Allocate the body index after lowering the body so nested
            // anonymous functions get their own earlier table entries.
            let index = functions.len();
            functions.push(anon);
            // Captured values are snapshotted by the VM from the current
            // frame at AnonFunc time; names that do not name a variable
            // (e.g. builtin functions used in the body) are skipped.
            code.push(Insn::AnonFunc {
                index,
                params: params.clone(),
                captured,
                text: text.clone(),
            });
        }
        ExprKind::SuperCall { var, class, args } => {
            for arg in args {
                lower_expandable_arg(arg, code, scope, functions, temps);
            }
            if scope.assigned.contains(var) {
                code.push(Insn::SuperCtor {
                    class: class.clone(),
                    var: var.clone(),
                    nargs: args.len(),
                });
            } else {
                // `method@Super(obj, ...)`: call the superclass method directly.
                code.push(Insn::Call {
                    name: format!("{class}.{var}"),
                    nargs: args.len(),
                    nout: 1,
                });
            }
        }
        ExprKind::FunctionHandle { name } => {
            code.push(Insn::HandleRef(name.clone()));
        }
        ExprKind::Error => {
            code.push(Insn::Const(Value::empty_double()));
        }
    }
}

/// Lowers a call argument or literal element: a struct field access on a
/// struct array expands into a cs-list (`f(s.a)`, `[s.a]`).
fn lower_expandable_arg(
    arg: &Expr,
    code: &mut Vec<Insn>,
    scope: &Scope,
    functions: &mut Vec<FunctionCode>,
    temps: &mut Temps,
) {
    if let ExprKind::Field { target, name } = &arg.kind {
        lower_expr(target, code, scope, functions, temps);
        code.push(Insn::FieldReadAll(name.clone()));
    } else {
        lower_expr(arg, code, scope, functions, temps);
    }
}

/// Lowers one index argument, patching its `end` markers to the dimension.
/// Returns `Some("pkg.fn")` when `target` is a dotted name chain rooted at an
/// identifier that is not a variable in this scope (package function call).
fn dotted_call_name(target: &Expr, scope: &Scope) -> Option<String> {
    fn walk(expr: &Expr, scope: &Scope) -> Option<String> {
        match &expr.kind {
            ExprKind::Ident(name) if !scope.assigned.contains(name) => Some(name.clone()),
            ExprKind::Field { target, name } => {
                let base = walk(target, scope)?;
                Some(format!("{base}.{name}"))
            }
            _ => None,
        }
    }
    walk(target, scope)
}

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
    lower_expandable_arg(arg, code, scope, functions, temps);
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
            lower_expandable_arg(element, code, scope, functions, temps);
        }
    }
    code.push(Insn::BuildMatrix {
        rows: widths,
        brace,
    });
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
        assert!(program.ast_ok(), "diagnostics: {:?}", program.diagnostics);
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
        assert!(
            unit.main
                .code
                .iter()
                .any(|i| matches!(i, Insn::Load(n) if n == "sin"))
        );
        assert!(
            unit.main
                .code
                .iter()
                .any(|i| matches!(i, Insn::Call { name, .. } if name == "cos"))
        );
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
