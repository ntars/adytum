//! RT-01d: sqrtm acceptance cases D1-D5 through the VM.
fn eval(src: &str) -> f64 {
    let v = adytum_vm::eval_capture(src, "sq", "result").expect("eval");
    v.as_f64().expect("numeric result")
}

#[test]
fn sqrtm_d1_lcg_30_residual() {
    assert_eq!(
        eval(
            "B = reshape(mod((1:900)*37 + (1:900).^2, 101), 30, 30)/100; S = sqrtm(B); result = double(norm(S*S - B, 'fro')/norm(B, 'fro') < 1e-8);"
        ),
        1.0
    );
}

#[test]
fn sqrtm_d2_spd_5_real_and_residual() {
    assert_eq!(
        eval(
            "M = reshape(mod((1:25)*7, 97), 5, 5)/100 - 0.5; A = M'*M + eye(5); S = sqrtm(A); result = double(norm(S*S - A, 'fro')/norm(A, 'fro') < 1e-12 && isequal(S, real(S)));"
        ),
        1.0
    );
}

#[test]
fn sqrtm_d3_diag() {
    assert_eq!(
        eval(
            "S = sqrtm(diag([4 9])); result = double(abs(S(1,1) - 2) < 1e-12 && abs(S(2,2) - 3) < 1e-12 && abs(S(1,2)) + abs(S(2,1)) < 1e-12);"
        ),
        1.0
    );
}

#[test]
fn sqrtm_d4_negative_scalar() {
    assert_eq!(
        eval("S = sqrtm(-1); result = double(abs(S - 1i) < 1e-12 && abs(S*S + 1) < 1e-12);"),
        1.0
    );
}

#[test]
fn sqrtm_d5_singular_is_catchable() {
    assert_eq!(
        eval(
            "ok = false; try; S = sqrtm([0 1; 0 0]); catch e; ok = true; end; result = double(ok);"
        ),
        1.0
    );
}
