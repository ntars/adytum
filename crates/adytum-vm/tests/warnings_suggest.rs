//! RT-09c: warning messages, lastwarn, and "Did you mean" suggestions.

#[test]
fn warning_message_and_lastwarn() {
    let r = adytum_vm::run("warning('my:id', 'watch out')\n", "t").expect("run");
    assert!(r.output.contains("watch out"), "output: {:?}", r.output);
    let v = adytum_vm::eval_capture(
        "warning('my:id', 'watch out'); [m, i] = lastwarn; result = double(strcmp(m, 'watch out') && strcmp(i, 'my:id'));",
        "t",
        "result",
    )
    .expect("eval");
    assert_eq!(v.as_f64(), Some(1.0));
    // clearing with lastwarn('')
    let v = adytum_vm::eval_capture(
        "warning('my:id', 'watch out'); lastwarn(''); [m, i] = lastwarn; result = double(isempty(m) && isempty(i));",
        "t",
        "result",
    )
    .expect("eval");
    assert_eq!(v.as_f64(), Some(1.0));
    // warning('off'/'on'/'query', id) accepted without error
    adytum_vm::run(
        "warning('off', 'my:id'); warning('query', 'my:id'); warning('on', 'my:id');\n",
        "t",
    )
    .expect("run");
}

#[test]
fn did_you_mean_suggestions() {
    let err = adytum_vm::eval_capture("sinn(1);\n", "t", "result").unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("Did you mean 'sin'"), "msg: {msg}");
    let err = adytum_vm::eval_capture("x = 1;\ndisp(xx);\n", "t", "result").unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("Did you mean 'x'"), "msg: {msg}");
    // identifier stays the same
    assert!(
        msg.contains("UndefinedFunction") || msg.contains("UndefinedVariable"),
        "msg: {msg}"
    );
}
