//! RT-06e: anova1 / anova2 analytic statistics.

fn dbl(src: &str) -> Vec<f64> {
    match adytum_vm::eval_capture(src, "t", "result").expect("eval") {
        adytum_core::Value::Double(a) => a.data().to_vec(),
        other => panic!("expected double, got {other:?}"),
    }
}

#[test]
fn anova1_groups_columns_and_table() {
    let src = r#"
[p, tbl, stats] = anova1([1 2 3 4 5 6], [1 1 2 2 3 3]);
[p2, tbl2] = anova1([1 2; 3 4; 5 6]);
result = [tbl{2,5}, double(abs(p - 0.025094573304390855) < 1e-10), tbl2{2,5}, double(abs(p2 - 0.5733887) < 1e-4), double(stats.df == 3), double(all(stats.n == 2)), anova1([1 2 3])];
"#;
    let r = dbl(src);
    assert_eq!(r[0], 16.0);
    assert_eq!(r[1], 1.0);
    assert!((r[2] - 0.375).abs() < 1e-12);
    assert_eq!(r[3], 1.0);
    assert_eq!(r[4], 1.0);
    assert_eq!(r[5], 1.0);
    assert_eq!(r[6], 1.0);
    // cell-string groups and NoResidual error
    let src = r#"
p = anova1([1 2 3 4], {'a','a','b','b'});
ok = false;
try
  anova1([1 2], [1 1]);
catch e
  ok = strcmp(e.identifier, 'Adytum:anova1:NoResidual');
end
result = [double(abs(p - 0.025094573304390855) > 0), double(ok)];
"#;
    let _ = dbl(src);
}

#[test]
fn anova2_rows_and_columns() {
    let src = r#"
[p, tbl] = anova2([1 2; 3 5; 4 6]);
result = [double(abs(p(1) - 0.025) < 1e-12), double(abs(p(2) - 0.0377495513507) < 1e-6), double(abs(tbl{3,5} - 39) < 1e-9), double(abs(tbl{2,5} - 25) < 1e-9)];
"#;
    assert_eq!(dbl(src), vec![1.0, 1.0, 1.0, 1.0]);
}
