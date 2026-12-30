//! RT-05d: typed MException in try/catch, isprop and getReport.

fn dbl(src: &str) -> Vec<f64> {
    match adytum_vm::eval_capture(src, "t", "result").expect("eval") {
        adytum_core::Value::Double(a) => a.data().to_vec(),
        other => panic!("expected double, got {other:?}"),
    }
}

#[test]
fn meexception_acceptance_sequence() {
    let src = r#"
try
  error('P:id', 'msg %d', 7);
catch e
  result = [double(strcmp(class(e), 'MException')), ...
            double(strcmp(e.identifier, 'P:id')), ...
            double(strcmp(e.message, 'msg 7')), ...
            double(isprop(e, 'stack')), ...
            double(numel(e.stack) >= 1), ...
            double(strlength(getReport(e)) > 5), ...
            double(isprop(e, 'message')), ...
            double(isprop(e, 'none'))];
end
"#;
    assert_eq!(dbl(src), vec![1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0]);
}

#[test]
fn meexception_constructor_and_report() {
    let src = r#"
e = MException('P:id', 'bad %d', 7);
r = getReport(e);
lines = strsplit(r, char(10));
result = [double(strcmp(class(e), 'MException')), ...
          double(strcmp(e.message, 'bad 7')), ...
          double(numel(lines) >= 3), ...
          double(~isempty(strfind(r, 'Error using')))];
"#;
    assert_eq!(dbl(src), vec![1.0, 1.0, 1.0, 1.0]);
    // rethrow keeps the identifier
    let src = r#"
ok = false;
try
  try
    error('P:y', 'z');
  catch e0
    rethrow(e0);
  end
catch e
  ok = strcmp(e.identifier, 'P:y') && isprop(e, 'stack');
end
result = double(ok);
"#;
    assert_eq!(dbl(src), vec![1.0]);
}
