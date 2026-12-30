//! RT-06a: fzero (Brent + bracket expansion) and fsolve (Newton + line search).

fn dbl(src: &str) -> Vec<f64> {
    match adytum_vm::eval_capture(src, "t", "result").expect("eval") {
        adytum_core::Value::Double(a) => a.data().to_vec(),
        other => panic!("expected double, got {other:?}"),
    }
}

#[test]
fn fzero_brent_and_bracket_expansion() {
    let src = r#"
r = fzero(@(x) x^2 - 2, 1);
s = fzero(@(x) cos(x), [1 2]);
t = fzero(@(x) x^2 - 2, [-2 -1]);
u = fzero(@(x) x^3 - 2*x - 5, 2);
[x, fv, ef, out] = fzero(@(x) x^2 - 2, 1);
result = [double(abs(r - sqrt(2)) < 1e-8), double(abs(s - pi/2) < 1e-8), double(abs(t + sqrt(2)) < 1e-8), double(abs(u - 2.0945514815) < 1e-8), ef, double(out.iterations > 0), double(abs(fv) < 1e-8)];
"#;
    assert_eq!(dbl(src), vec![1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0]);
    // no bracket -> catchable error
    let src = r#"
ok = false;
try
  fzero(@(x) x^2 + 1, 0);
catch e
  ok = strcmp(e.identifier, 'Adytum:fzero:NoBracket');
end
result = double(ok);
"#;
    assert_eq!(dbl(src), vec![1.0]);
}

#[test]
fn fsolve_newton_linesearch() {
    let src = r#"
[x, fv, ef, out] = fsolve(@(x) [x(1)^2 + x(2)^2 - 1; x(1) - x(2)], [1 1], optimset('TolFun', 1e-12));
y = fsolve(@(x) [x(1) + x(2) + x(3) - 3; x(1) - x(2); x(2) - x(3)], [0 0 0]);
result = [double(norm(fv, inf) < 1e-10), double(abs(x(1) - 1/sqrt(2)) < 1e-6), double(abs(x(2) - 1/sqrt(2)) < 1e-6), double(ef > 0), double(out.iterations > 0), double(max(abs(y - [1 1 1])) < 1e-8)];
"#;
    assert_eq!(dbl(src), vec![1.0, 1.0, 1.0, 1.0, 1.0, 1.0]);
    // nonconvergent: exitflag <= 0 and large residual
    let src = r#"
[x, fv, ef] = fsolve(@(x) x^2 + 1, 0);
result = [double(ef <= 0), double(norm(fv, inf) > 0.5)];
"#;
    assert_eq!(dbl(src), vec![1.0, 1.0]);
}
