//! RT-04a: duration as a typed struct (class, arithmetic, computed props).

fn dbl(src: &str) -> Vec<f64> {
    match adytum_vm::eval_capture(src, "t", "result").expect("eval") {
        adytum_core::Value::Double(a) => a.data().to_vec(),
        other => panic!("expected double, got {other:?}"),
    }
}

#[test]
fn duration_class_and_arithmetic() {
    let src = "result = [double(strcmp(class(days(10)), 'duration')), days(10).Seconds, hours(2).Minutes, (days(1)+hours(12)).Days, (days(2)-hours(6)).Hours, days(1)/hours(2), (-days(1)).Seconds, double(days(1)==hours(24)), double(isa(days(1), 'duration'))];";
    assert_eq!(
        dbl(src),
        vec![1.0, 864000.0, 120.0, 1.5, 42.0, 12.0, -86400.0, 1.0, 1.0]
    );
}

#[test]
fn duration_display_and_errors() {
    let r =
        adytum_vm::run("disp(days(0.5));\ndisp(days(10));\ndisp(days(NaN));\n", "t").expect("run");
    let lines: Vec<&str> = r.output.lines().collect();
    assert_eq!(lines, vec!["12 hr", "10 days", "NaN"]);
    // unparseable / non-numeric input errors
    assert!(adytum_vm::eval_capture("days('x');", "t", "result").is_err());
    assert!(adytum_vm::eval_capture("duration('nope');", "t", "result").is_err());
    // string form + vector form
    let v = dbl("result = [duration('01:02:03').Seconds, numel(days([1 2]))];");
    assert_eq!(v, vec![3723.0, 2.0]);
}
