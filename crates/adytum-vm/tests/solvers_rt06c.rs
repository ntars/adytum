//! RT-06c: linprog two-phase simplex with full bounds, Bland's rule, flags.

fn dbl(src: &str) -> Vec<f64> {
    match adytum_vm::eval_capture(src, "t", "result").expect("eval") {
        adytum_core::Value::Double(a) => a.data().to_vec(),
        other => panic!("expected double, got {other:?}"),
    }
}

#[test]
fn linprog_optimal_and_flags() {
    let src = r#"
[x, fv, ef, out] = linprog([-1;-2], [1 1; 1 0; 0 1], [4; 2; 3]);
a = [x', fv, ef, double(out.iterations > 0)];
[x2, f2, ef2] = linprog([1;2], [], [], [1 1], 1, [0;0]);
[~, ~, ef3] = linprog([0;0], [1 1; -1 -1], [1; -2]);
[x4, f4, ef4] = linprog([-1;-2], [], [], [], [], [0;0], [1;1]);
[~, ~, ef5] = linprog([-1;0], [], [], [], [], [0;0]);
[x6, f6, ef6] = linprog(2, [], [], [], [], 1);
[x9, f9, ef9] = linprog([-1;-2], [1 1], 4, [1 -1], 0);
result = [a, x2', f2, ef2, ef3, x4', f4, ef4, ef5, x6, f6, ef6, x9', f9, ef9];
"#;
    assert_eq!(
        dbl(src),
        vec![
            1.0, 3.0, -7.0, 1.0, 1.0, 1.0, 0.0, 1.0, 1.0, -2.0, 1.0, 1.0, -3.0, 1.0, -3.0, 1.0,
            2.0, 1.0, 2.0, 2.0, -6.0, 1.0
        ]
    );
}

#[test]
fn linprog_bland_rule_prevents_cycling() {
    let src = r#"
[x, fv, ef, out] = linprog([-0.75; 20; -0.5; 6], [0.25 -8 -1 9; 0.5 -12 -0.5 3; 0 0 1 0], [0; 0; 1]);
result = [round(x'*1e9)/1e9, round(fv*1e9)/1e9, ef, double(out.iterations > 0 && out.iterations < 100)];
"#;
    assert_eq!(dbl(src), vec![1.0, 0.0, 1.0, 0.0, -1.25, 1.0, 1.0]);
    // infeasible message
    let src = r#"
[x, fv, ef, out] = linprog([0;0], [1 1; -1 -1], [1; -2]);
result = double(strcmp(out.message, 'Infeasible'));
"#;
    assert_eq!(dbl(src), vec![1.0]);
}
