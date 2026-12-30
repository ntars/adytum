//! RT-03d: table disp rows and table/struct/cell/array conversions.

fn dbl(src: &str) -> Vec<f64> {
    match adytum_vm::eval_capture(src, "t", "result").expect("eval") {
        adytum_core::Value::Double(a) => a.data().to_vec(),
        other => panic!("expected double, got {other:?}"),
    }
}

#[test]
fn table_disp_header_and_rows() {
    let out = adytum_vm::run(
        "T = table([1;2], {'a';'b'}, 'VariableNames', {'x', 'y'});\ndisp(T);\n",
        "t",
    )
    .expect("run")
    .output;
    let lines: Vec<&str> = out.lines().collect();
    assert!(lines.len() >= 4, "{out}");
    assert!(lines[0].contains('x') && lines[0].contains('y'), "{out}");
    assert!(lines[2].contains('1') && lines[2].contains('a'), "{out}");
    assert!(lines[3].contains('2') && lines[3].contains('b'), "{out}");
    // row names column appears when present
    let out = adytum_vm::run(
        "T = table([1;2], 'VariableNames', {'x'}, 'RowNames', {'r1', 'r2'});\ndisp(T);\n",
        "t",
    )
    .expect("run")
    .output;
    assert!(out.contains("r1") && out.contains("r2"), "{out}");
}

#[test]
fn table_conversions_typed() {
    let src = r#"
S = struct2table(struct('age', {3;4}, 'name', {'a';'b'}));
A = array2table([1 2;3 4], 'VariableNames', {'a','b'});
C = cell2table({1,'x';2,'y'}, 'VariableNames', {'n','s'});
ok = isequal(table2array(A), [1 2; 3 4]) && strcmp(class(S.age), 'double') && iscell(S.name) && iscell(C.s);
result = [double(ok), S.age', A.a', C.n', double(isequal(table2array(A), [1 2; 3 4]))];
"#;
    assert_eq!(dbl(src), vec![1.0, 3.0, 4.0, 1.0, 3.0, 1.0, 2.0, 1.0]);
}
