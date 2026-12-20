//! Peephole constant folding for the M5 bytecode optimisation pass.
//!
//! Folds `Const(a) Const(b) Bin(op)` for real scalar doubles with `+ - * /`
//! (and the element-wise aliases), `Const(a) Un(Neg)`, and drops
//! `Const(_) Pop` pairs. Only pure real-double scalar arithmetic is folded,
//! using the same IEEE rules as the VM's real path (so `1/0` folds to `Inf`
//! and `0/0` to `NaN`). Jump targets are remapped after instruction removal.
//!
//! Constant folding is purely an optimisation: the VM keeps the unfolded
//! semantics as the reference, and tests compare folded and unfolded runs.

use crate::bytecode::{BinOp, FunctionCode, Insn, UnOp, Unit};
use adytum_core::Value;

/// Runs the peephole pass over every function in the unit.
pub fn fold_unit(unit: &mut Unit) {
    fold_code(&mut unit.main.code);
    for func in &mut unit.functions {
        fold_code(&mut func.code);
    }
}

/// Folds one instruction stream to a fixpoint and remaps branch targets.
pub fn fold_code(code: &mut Vec<Insn>) {
    loop {
        let before = code.len();
        fold_pass(code);
        if code.len() == before {
            break;
        }
    }
}

fn fold_pass(code: &mut Vec<Insn>) {
    if code.is_empty() {
        return;
    }
    // old index -> new index (map[old_len] = new_len for end targets)
    let mut map: Vec<usize> = vec![0; code.len() + 1];
    let mut out: Vec<Insn> = Vec::with_capacity(code.len());
    let mut i = 0usize;
    while i < code.len() {
        map[i] = out.len();
        // Try patterns.
        if let (
            Some(Insn::Const(Value::Double(a))),
            Some(Insn::Const(Value::Double(b))),
            Some(Insn::Bin(op)),
        ) = (code.get(i), code.get(i + 1), code.get(i + 2))
        {
            if a.numel() == 1 && b.numel() == 1 {
                let (x, y) = (a.data()[0], b.data()[0]);
                let folded = match op {
                    BinOp::Add => Some(x + y),
                    BinOp::Sub => Some(x - y),
                    BinOp::Mul | BinOp::ElemMul => Some(x * y),
                    BinOp::Div | BinOp::ElemDiv => Some(x / y),
                    _ => None,
                };
                if let Some(v) = folded {
                    out.push(Insn::Const(Value::scalar(v)));
                    i += 3;
                    map[i - 2] = out.len() - 1;
                    map[i - 1] = out.len() - 1;
                    continue;
                }
            }
        }
        if let (Some(Insn::Const(Value::Double(a))), Some(Insn::Un(UnOp::Neg))) =
            (code.get(i), code.get(i + 1))
        {
            if a.numel() == 1 {
                let v = -a.data()[0];
                out.push(Insn::Const(Value::scalar(v)));
                i += 2;
                map[i - 1] = out.len() - 1;
                continue;
            }
        }
        if let (Some(Insn::Const(_)), Some(Insn::Pop)) = (code.get(i), code.get(i + 1)) {
            // A pure constant statement with no effect: drop both.
            i += 2;
            map[i - 1] = out.len();
            continue;
        }
        out.push(code[i].clone());
        i += 1;
        map[i] = out.len();
    }
    map[code.len()] = out.len();
    // Remap targets.
    let out_len = out.len();
    let remap = |target: usize| -> usize { *map.get(target).unwrap_or(&out_len) };
    for insn in &mut out {
        match insn {
            Insn::Jump(t)
            | Insn::JumpIfFalse(t)
            | Insn::ShortAnd(t)
            | Insn::ShortOr(t)
            | Insn::TryPush(t) => *t = remap(*t),
            Insn::LoopInit { exit, .. } => *exit = remap(*exit),
            Insn::LoopNext { target, .. } => *target = remap(*target),
            _ => {}
        }
    }
    *code = out;
}

/// Folds a single function body (used by tests).
pub fn fold_function(func: &mut FunctionCode) {
    fold_code(&mut func.code);
}

#[cfg(test)]
mod tests {
    use super::*;
    use adytum_core::Dims;
    use adytum_core::NumericArray;

    fn c(v: f64) -> Insn {
        Insn::Const(Value::Double(NumericArray::from_column_major(
            Dims::scalar(),
            vec![v],
        )))
    }

    #[test]
    fn folds_constant_arithmetic() {
        let mut code = vec![
            c(2.0),
            c(3.0),
            Insn::Bin(BinOp::Mul),
            c(1.0),
            Insn::Bin(BinOp::Add),
            Insn::Store("x".into()),
            Insn::Halt,
        ];
        fold_code(&mut code);
        assert_eq!(code.len(), 3);
        assert!(matches!(&code[0], Insn::Const(Value::Double(a)) if a.data() == [7.0]));
    }

    #[test]
    fn folds_division_and_negation_ieee() {
        let mut code = vec![
            c(1.0),
            c(0.0),
            Insn::Bin(BinOp::Div),
            Insn::Un(UnOp::Neg),
            Insn::Store("x".into()),
            Insn::Halt,
        ];
        fold_code(&mut code);
        assert!(
            matches!(&code[0], Insn::Const(Value::Double(a)) if a.data() == [f64::NEG_INFINITY])
        );
    }

    #[test]
    fn drops_constant_statements_and_remaps_jumps() {
        // Const 1, Pop, Jump(6), Const 5, Pop, Halt -> Jump remapped
        let mut code = vec![
            c(1.0),
            Insn::Pop,
            Insn::Jump(3),
            c(5.0),
            Insn::Pop,
            Insn::Halt,
        ];
        fold_code(&mut code);
        assert_eq!(code.len(), 2);
        match code[0] {
            Insn::Jump(t) => assert_eq!(t, 1, "jump should target the Halt after folding"),
            ref other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn does_not_fold_colon_or_comparisons() {
        let mut code = vec![c(1.0), c(5.0), Insn::Bin(BinOp::Colon), Insn::Halt];
        fold_code(&mut code);
        assert_eq!(code.len(), 4);
    }
}
