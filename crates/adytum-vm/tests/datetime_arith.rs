//! RT-04b: datetime arithmetic with durations and NaT propagation.

fn dbl(src: &str) -> Vec<f64> {
    match adytum_vm::eval_capture(src, "t", "result").expect("eval") {
        adytum_core::Value::Double(a) => a.data().to_vec(),
        other => panic!("expected double, got {other:?}"),
    }
}

#[test]
fn datetime_duration_arithmetic() {
    let src = r#"
d = datetime('2026-12-30');
d2 = d + days(10);
b = d + hours(25);
d1 = datetime('2026-01-01');
d3 = datetime('2026-03-01');
result = [double(strcmp(class(d2), 'datetime')), d2.Year*10000 + d2.Month*100 + d2.Day, (d2-d).Seconds, double(strcmp(class(d2-d), 'duration')), (d-days(1)).Day, b.Day*100 + b.Hour, (d3-d1).Days];
"#;
    assert_eq!(
        dbl(src),
        vec![1.0, 20270109.0, 864000.0, 1.0, 29.0, 3101.0, 59.0]
    );
}

#[test]
fn datetime_nat_and_errors() {
    let src = r#"
na = isnat(datetime('NaT'));
nad = isnat(datetime('NaT') + days(1));
result = [double(na), double(nad), days(datetime('NaT') - datetime('2026-01-01'))];
"#;
    let r = dbl(src);
    assert_eq!(r[0], 1.0);
    assert_eq!(r[1], 1.0);
    assert!(r[2].is_nan());
    // datetime + plain number is an error (must be a duration)
    let err = adytum_vm::eval_capture("datetime('2026-01-01') + 5;", "t", "result");
    assert!(err.is_err());
    // NaT displays as NaT
    let out = adytum_vm::run("disp(datetime('NaT'));\n", "t")
        .expect("run")
        .output;
    assert_eq!(out.trim(), "NaT");
    // cross-timezone subtraction is unsupported
    let err = adytum_vm::eval_capture(
        "datetime('2026-01-01','TimeZone','UTC') - datetime('2026-01-01','TimeZone','Asia/Shanghai');",
        "t",
        "result",
    );
    assert!(err.is_err());
}
