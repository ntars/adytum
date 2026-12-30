//! RT-05a: classdef property defaults (typed properties, literals, __props__).

fn eval_f64s(source: &str) -> Vec<f64> {
    let v = adytum_vm::eval_capture(source, "t", "result").expect("eval");
    match v {
        adytum_core::Value::Double(a) => a.data().to_vec(),
        other => panic!("expected double array, got {other:?}"),
    }
}

#[test]
fn class_default_props_handle_counter() {
    let src = r#"
h = Counter();
a = h.count;
h.inc();
h.inc();
b = h.count;
result = [a, b];
classdef Counter < handle
  properties
    count double = 0
  end
  methods
    function obj = Counter()
    end
    function inc(obj)
      obj.count = obj.count + 1;
    end
  end
end
"#;
    assert_eq!(eval_f64s(src), vec![0.0, 2.0]);
}

#[test]
fn class_default_props_value_literals() {
    let src = r#"
d = D();
result = [d.a, d.d, d.c(2), double(strcmp(d.b, 'hi')), double(d.e), double(isempty(d.f))];
classdef D
  properties
    a = 0
    b = 'hi'
    c = [1 2 3]
    d = -1
    e = true
    f = []
  end
end
"#;
    assert_eq!(eval_f64s(src), vec![0.0, -1.0, 2.0, 1.0, 1.0, 1.0]);
}

#[test]
fn class_default_props_non_literal_via_props() {
    let src = r#"
p = P();
result = [size(p.g, 1), sum(p.g(:))];
classdef P
  properties
    g = magic(3)
  end
end
"#;
    let r = eval_f64s(src);
    assert_eq!(r[0], 3.0);
    assert_eq!(r[1], 45.0); // sum(1:9) of magic(3)
}
