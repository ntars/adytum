//! RT-03c: T.Properties read/write, table indexing and error messages.

fn dbl(src: &str) -> Vec<f64> {
    match adytum_vm::eval_capture(src, "t", "result").expect("eval") {
        adytum_core::Value::Double(a) => a.data().to_vec(),
        other => panic!("expected double, got {other:?}"),
    }
}

#[test]
fn table_props_read_write_and_rename() {
    let src = r#"
T = table([1;2], [3;4], 'VariableNames', {'x', 'y'});
n0 = numel(T.Properties.VariableNames);
T.Properties.VariableNames = {'a', 'b'};
v1 = T.a(2);
T.Properties.VariableNames{2} = 'y2';
v2 = T.y2(1);
T.Properties.RowNames = {'r1', 'r2'};
rn = T.Properties.RowNames{2};
sz = size(T);
result = [n0, v1, v2, double(strcmp(rn, 'r2')), sz];
"#;
    assert_eq!(dbl(src), vec![2.0, 2.0, 3.0, 1.0, 2.0, 2.0]);
}

#[test]
fn table_props_indexing_and_validation() {
    let src = r#"
T = table([1;2], [3;4], 'VariableNames', {'x', 'y'});
T.Properties.RowNames = {'r1', 'r2'};
c1 = T{:,1};
M = T{:,{'x','y'}};
e = T{:,end};
S = T(T.x>1, :);
ok = isequal(c1, [1;2]) && M(2,2) == 4 && e(2) == 4 && istable(S) && height(S) == 1 && strcmp(S.Properties.RowNames{1}, 'r2');
bad = false;
try
  T.Properties.VariableNames = {'bad name', 'ok'};
catch err
  bad = true;
end
still = strcmp(T.Properties.VariableNames{1}, 'x');
bog = false;
try
  z = T.Properties.Bogus;
catch err2
  bog = ~isempty(strfind(err2.message, 'VariableNames'));
end
result = [double(ok), double(bad), double(still), double(bog)];
"#;
    assert_eq!(dbl(src), vec![1.0, 1.0, 1.0, 1.0]);
    // mixed-type brace concatenation errors
    let src = r#"
T = table([1;2], {'a';'b'}, 'VariableNames', {'n', 's'});
ok = false;
try
  X = T{:, {'n', 's'}};
catch e
  ok = strcmp(e.identifier, 'Adytum:Unsupported');
end
result = double(ok);
"#;
    assert_eq!(dbl(src), vec![1.0]);
}

#[test]
fn table_unknown_column_lists_names() {
    let src = r#"
T = table([1;2], 'VariableNames', {'age'});
ok = false;
try
  z = T.height;
catch e
  ok = ~isempty(strfind(e.message, 'age'));
end
result = double(ok);
"#;
    assert_eq!(dbl(src), vec![1.0]);
}
