//! RT-03b: positional table construction, trailing options and Size/VariableTypes.

fn dbl(src: &str) -> Vec<f64> {
    match adytum_vm::eval_capture(src, "t", "result").expect("eval") {
        adytum_core::Value::Double(a) => a.data().to_vec(),
        other => panic!("expected double, got {other:?}"),
    }
}

#[test]
fn table_positional_and_options() {
    let src = r#"
T = table([1;2], [3;4]);
r1 = [height(T), width(T), T.Var1(2), T.Var2(1)];
T2 = table([1;2], [3;4], 'VariableNames', {'A', 'B'}, 'RowNames', {'r1', 'r2'});
r2 = [T2.A(2), T2.B(2)];
result = [r1, r2];
"#;
    assert_eq!(dbl(src), vec![2.0, 2.0, 2.0, 3.0, 2.0, 4.0]);
}

#[test]
fn table_size_and_variable_types() {
    let src = r#"
T = table('Size', [2 3], 'VariableTypes', {'double', 'logical', 'string'}, 'VariableNames', {'x', 'y', 'z'});
result = [height(T), width(T), double(T.y(2)), strlength(T.z(1))];
"#;
    assert_eq!(dbl(src), vec![2.0, 3.0, 0.0, 0.0]);
    // type defaults
    let src = r#"
T = table('Size', [3 2], 'VariableTypes', {'int32', 'cell'});
result = [height(T), width(T), double(strcmp(class(T.Var1), 'int32')), double(strcmp(class(T.Var2), 'cell'))];
"#;
    assert_eq!(dbl(src), vec![3.0, 2.0, 1.0, 1.0]);
}

#[test]
fn table_positional_error_paths() {
    // old dialect `table('A', [1;2], 'B', [3;4])` is now positional: row counts differ.
    let err = adytum_vm::eval_capture("table('A',[1;2],'B',[3;4]);", "t", "result").unwrap_err();
    assert!(err.to_string().contains("TableDimensionMismatch"), "{err}");
    // duplicate names
    let err = adytum_vm::eval_capture(
        "table([1;2],[3;4],[5;6],'VariableNames',{'A','A','B'});",
        "t",
        "result",
    )
    .unwrap_err();
    assert!(err.to_string().contains("TableDuplicateName"), "{err}");
    // RowNames length mismatch
    let err =
        adytum_vm::eval_capture("table([1;2],'RowNames',{'r1'});", "t", "result").unwrap_err();
    assert!(err.to_string().contains("InvalidRowNames"), "{err}");
    // options without variables
    let err = adytum_vm::eval_capture("table('VariableNames',{'A'});", "t", "result").unwrap_err();
    assert!(err.to_string().contains("InvalidTableArgument"), "{err}");
    // VariableNamingRule modified cleans + dedups names
    let src = r#"
T = table([1;2],[3;4],'VariableNames',{'a b','a-b'},'VariableNamingRule','modified');
result = double(strcmp(T.Properties.VariableNames{1}, 'a_b'));
"#;
    // T.Properties is RT-03c; only check construction works via width here.
    let src2 = "T = table([1;2],[3;4],'VariableNames',{'a b','a-b'},'VariableNamingRule','modified'); result = [height(T), width(T)];";
    assert_eq!(dbl(src2), vec![2.0, 2.0]);
    let _ = src;
}
