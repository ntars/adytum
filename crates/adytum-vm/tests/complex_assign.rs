//! RT-02e: complex assignment promotion and complex display through the VM.
fn eval(src: &str) -> f64 {
    let v = adytum_vm::eval_capture(src, "ca", "result").expect("eval");
    v.as_f64().expect("numeric result")
}

#[test]
fn complex_assign_double_target_promotes() {
    assert_eq!(
        eval("z = zeros(2, 1); z(1) = 1 + 2i; result = double(isreal(z));"),
        0.0
    );
    assert_eq!(
        eval("z = zeros(2, 1); z(1) = 1 + 2i; z(2) = 3; result = double(isreal(z));"),
        0.0
    );
    assert_eq!(
        eval("a = zeros(2); a(1, 2) = 1i; result = double(isreal(a));"),
        0.0
    );
    assert_eq!(
        eval("z = 0; z(2) = 1 + 2i; result = double(isreal(z) || numel(z) ~= 2);"),
        0.0
    );
    assert_eq!(eval("x = 1:3; x(2) = 1i; result = double(isreal(x));"), 0.0);
}

#[test]
fn complex_assign_single_promotes_and_int_rejects() {
    assert_eq!(
        eval("a = single(1); a(1) = 1 + 2i; result = double(isreal(a));"),
        0.0
    );
    assert_eq!(
        eval(
            "ok = false; try; k = int32(1); k(1) = 1 + 2i; catch e; ok = strcmp(e.identifier, 'Adytum:InvalidArgument'); end; result = double(ok);"
        ),
        1.0
    );
    assert_eq!(
        eval("a = single(1); a(2) = 5; result = double(strcmp(class(a), 'single'));"),
        1.0
    );
}
