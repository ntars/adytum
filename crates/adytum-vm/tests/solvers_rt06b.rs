//! RT-06b: fminsearch (Nelder-Mead) and fminunc.

fn dbl(src: &str) -> Vec<f64> {
    match adytum_vm::eval_capture(src, "t", "result").expect("eval") {
        adytum_core::Value::Double(a) => a.data().to_vec(),
        other => panic!("expected double, got {other:?}"),
    }
}

#[test]
fn fminsearch_rosenbrock_and_quadratics() {
    let src = r#"
[x, fv, ef, out] = fminsearch(@(x) 100*(x(2)-x(1)^2)^2 + (1-x(1))^2, [-1.2 1]);
y = fminsearch(@(x) (x(1)-3)^2 + (x(2)+2)^2, [0 0]);
z = fminsearch(@(x) (x-5)^2 + 1, 0);
u = fminunc(@(x) 100*(x(2)-x(1)^2)^2 + (1-x(1))^2, [-1.2 1]);
result = [double(abs(x(1)-1) < 1e-4), double(abs(x(2)-1) < 1e-4), double(fv < 1e-6), ef, double(abs(y(1)-3) < 1e-6), double(abs(y(2)+2) < 1e-6), double(abs(z-5) < 1e-6), double(max(abs(u - [1 1])) < 1e-4), double(out.iterations > 0), double(out.funcCount > 0)];
"#;
    assert_eq!(dbl(src), vec![1.0; 10]);
}

#[test]
fn fminsearch_maxiter_not_converged() {
    let src = r#"
[x, fv, ef, out] = fminsearch(@(x) 100*(x(2)-x(1)^2)^2 + (1-x(1))^2, [-1.2 1], optimset('MaxIter', 1));
result = [ef, out.iterations, double(out.iterations == 1)];
"#;
    assert_eq!(dbl(src), vec![0.0, 1.0, 1.0]);
    // warning recorded via lastwarn
    let src = r#"
[x, fv, ef] = fminsearch(@(x) (x-3)^2, 0, optimset('MaxIter', 1));
[m, id] = lastwarn;
result = double(~isempty(strfind(id, 'fminsearch')));
"#;
    assert_eq!(dbl(src), vec![1.0]);
}
