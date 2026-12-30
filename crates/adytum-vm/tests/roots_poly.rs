//! RT-01c: roots / poly(A) acceptance cases C1-C10 through the VM.
fn eval(src: &str) -> f64 {
    let v = adytum_vm::eval_capture(src, "rp", "result").expect("eval");
    v.as_f64().expect("numeric result")
}

#[test]
fn roots_c1_cubic() {
    assert_eq!(
        eval(
            "r = sort(real(roots([1 -6 11 -6]))); d = 0; for k=1:3; d = max(d, abs(r(k)-k)); end; result = double(d < 1e-10);"
        ),
        1.0
    );
}

#[test]
fn roots_c2_quartic() {
    assert_eq!(
        eval(
            "r = sort(real(roots([1 -10 35 -50 24]))); d = 0; for k=1:4; d = max(d, abs(r(k)-k)); end; result = double(d < 1e-10);"
        ),
        1.0
    );
}

#[test]
fn roots_c3_zero_root() {
    // constant term 0 -> root at 0 (MATLAB-style: leading zeros are stripped,
    // so [0 1 -3 2] is the quadratic x^2-3x+2 -> {1,2}).
    assert_eq!(
        eval(
            "r = sort(real(roots([1 -3 2 0]))); d = 0; for k=1:3; d = max(d, abs(r(k)-(k-1))); end; result = double(d < 1e-10);"
        ),
        1.0
    );
    assert_eq!(
        eval(
            "r = sort(real(roots([0 1 -3 2]))); result = double(numel(r) == 2 && abs(r(1)-1) < 1e-10 && abs(r(2)-2) < 1e-10);"
        ),
        1.0
    );
}

#[test]
fn roots_c4_imaginary_pair() {
    assert_eq!(
        eval(
            "r = roots([1 0 1]); d = max(abs(polyval([1 0 1], r))); s = sort(imag(r)); result = double(d < 1e-12 && abs(s(1)+1) < 1e-10 && abs(s(2)-1) < 1e-10);"
        ),
        1.0
    );
}

#[test]
fn roots_c5_double_root() {
    assert_eq!(
        eval(
            "r = roots(poly([1 1])); result = double(numel(r) == 2 && max(abs(real(r) - 1)) < 1e-6);"
        ),
        1.0
    );
}

#[test]
fn poly_c6_vector_roots() {
    assert_eq!(
        eval(
            "p = poly([1 2 3]); result = double(numel(p) == 4 && max(abs(p - [1 -6 11 -6])) < 1e-10);"
        ),
        1.0
    );
}

#[test]
fn poly_c7_matrix_charpoly() {
    assert_eq!(
        eval(
            "p = poly(diag([2 3 5])); result = double(numel(p) == 4 && max(abs(p - [1 -10 31 -30])) < 1e-10);"
        ),
        1.0
    );
}

#[test]
fn roots_c8_lcg_80_sum_equals_trace() {
    assert_eq!(
        eval(
            "A = reshape(mod((1:6400)*7, 97), 80, 80); p = poly(A); r = roots(p); tr = trace(A); result = double(abs(sum(real(r)) - tr) < 1e-6 * max(1, abs(tr)));"
        ),
        1.0
    );
}

#[test]
fn roots_c9_triple_zero() {
    assert_eq!(
        eval("r = roots([1 0 0 0]); result = double(numel(r) == 3 && max(abs(r)) < 1e-10);"),
        1.0
    );
}

#[test]
fn roots_c10_all_zero_coeffs() {
    assert_eq!(
        eval("r = roots([0 0]); result = double(numel(r) == 0);"),
        1.0
    );
}
