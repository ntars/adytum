//! Deterministic property-style checks over array shapes, empty/NaN/Inf
//! values, integer bounds and broadcasting invariants.

use adytum_core::{Dims, NumericArray, Value};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn double_val(&mut self) -> f64 {
        match self.below(8) {
            0 => 0.0,
            1 => f64::NAN,
            2 => f64::INFINITY,
            3 => f64::NEG_INFINITY,
            4 => -0.0,
            _ => (self.next() % 2001) as f64 / 100.0 - 10.0,
        }
    }
}

fn mat_text(v: &Value) -> String {
    match v {
        Value::Double(a) => format!("d{:?}", a.data()),
        Value::Logical(a) => format!("l{:?}", a.data()),
        other => other.class_name().to_string(),
    }
}

#[test]
fn transpose_involution_and_shape() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    for _ in 0..200 {
        let r = 1 + rng.below(4);
        let c = 1 + rng.below(4);
        let data: Vec<f64> = (0..r * c).map(|_| rng.double_val()).collect();
        let a = Value::Double(NumericArray::from_column_major(
            Dims::matrix(r, c),
            data.clone(),
        ));
        let t = adytum_vm::eval(&format!(
            "A = [{}]; B = A.'; C = B.'; C",
            mat_literal(&data, r, c)
        ))
        .unwrap();
        assert_eq!(t.dims().as_slice(), &[r, c]);
        assert_eq!(mat_text(&t), mat_text(&a));
    }
}

fn mat_literal(data: &[f64], r: usize, c: usize) -> String {
    let mut rows = Vec::new();
    for i in 0..r {
        let cells: Vec<String> = (0..c)
            .map(|j| format!("{:.17e}", data[i + j * r]))
            .collect();
        rows.push(cells.join(" "));
    }
    rows.join("; ")
}

#[test]
fn sum_linearity_and_broadcast() {
    let mut rng = Rng(0xfeed_face_cafe_1234);
    for _ in 0..100 {
        let n = 1 + rng.below(5);
        let a: Vec<f64> = (0..n).map(|_| rng.double_val()).collect();
        let b: Vec<f64> = (0..n).map(|_| rng.double_val()).collect();
        let la = a
            .iter()
            .map(|x| format!("{x:.17e}"))
            .collect::<Vec<_>>()
            .join(" ");
        let lb = b
            .iter()
            .map(|x| format!("{x:.17e}"))
            .collect::<Vec<_>>()
            .join(" ");
        let expr = format!("sum([{la}] + [{lb}]) - sum([{la}]) - sum([{lb}])");
        let v = adytum_vm::eval(&expr).unwrap();
        let got = v.as_f64().unwrap();
        let expected: f64 = a
            .iter()
            .zip(b.iter())
            .map(|(x, y)| (*x + *y) - *x - *y)
            .sum();
        let close = (got - expected).abs() <= 1e-9 || (got.is_nan() && expected.is_nan());
        assert!(close, "got {got} expected {expected}");
    }
}

#[test]
fn integer_bounds_never_exceed() {
    let cases = [
        ("int8(127) + 1", 127.0),
        ("int8(-128) - 1", -128.0),
        ("uint8(0) - 1", 0.0),
        ("uint8(255) + 1", 255.0),
        ("int16(300) * 1000", 32767.0),
    ];
    for (expr, want) in cases {
        let v = adytum_vm::eval(&format!("double({expr})")).unwrap();
        assert_eq!(v.as_f64(), Some(want), "{expr}");
    }
}

#[test]
fn broadcast_shape_rules() {
    let ok = [
        ("[1 2 3] + 2", &[1usize, 3][..]),
        ("[1; 2] + [10 20]", &[2, 2][..]),
        ("zeros(2,3) .+ 1", &[2, 3][..]),
    ];
    for (expr, shape) in &ok[..2] {
        let v = adytum_vm::eval(expr).unwrap();
        assert_eq!(v.dims().as_slice(), *shape, "{expr}");
    }
    // Implicit expansion (R2016b+): 1x3 + 2x1 -> 2x3.
    let v = adytum_vm::eval("[1 2 3] + [1; 2]").unwrap();
    assert_eq!(v.dims().as_slice(), &[2, 3]);
    assert_eq!(mat_text(&v), "d[2.0, 3.0, 3.0, 4.0, 4.0, 5.0]");
    // Truly incompatible shapes still error.
    assert!(adytum_vm::eval("[1 2 3] + [1 2]").is_err());
}

#[test]
fn string_and_sparse_roundtrip_invariants() {
    let cases = [
        // string arrays index element-wise (a scalar string is 1x1)
        (
            r#"v = ["ab", "cd", "ef"]; t = v([2 3]); n = numel(t);"#,
            "n",
            2.0,
        ),
        // string element assignment keeps the array length (a string scalar
        // is 1x1, so only index 1 is valid)
        (r#"s = "abc"; s(1) = "xyz"; n = strlength(s);"#, "n", 3.0),
        // sparse <-> dense roundtrip preserves nnz and values
        (
            r#"A = [0 1 0; 2 0 3]; S = sparse(A); B = full(S); n = sum(sum(abs(A - B))) + nnz(S);"#,
            "n",
            3.0,
        ),
        // sparse transpose twice is the original
        (
            r#"S = sparse([1 0 0; 0 0 2]); T = S'; U = T'; n = sum(sum(abs(full(S) - full(U))));"#,
            "n",
            0.0,
        ),
    ];
    for (source, var, want) in cases {
        let v = adytum_vm::eval_capture(source, "prop", var).unwrap();
        assert_eq!(v.as_f64(), Some(want), "source: {source}");
    }
}

#[test]
fn end_indexing_bounds() {
    for n in 0..6usize {
        if n == 0 {
            let source = "A = 1:0; e = isempty(A);";
            let e = adytum_vm::eval_capture(source, "prop", "e").unwrap();
            assert_eq!(e.as_bool(), Some(true));
            let a = adytum_vm::eval_capture("A = 1:0; a = A(end);", "prop", "a");
            assert!(a.is_err(), "end on empty should error");
            continue;
        }
        let source = format!("A = 1:{n}; a = A(end); b = numel(A);");
        let a = adytum_vm::eval_capture(&source, "prop", "a").unwrap();
        let b = adytum_vm::eval_capture(&source, "prop", "b").unwrap();
        assert_eq!(a.as_f64(), Some(n as f64));
        assert_eq!(b.as_f64(), Some(n as f64));
    }
}
