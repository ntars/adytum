//! RT-05c: multi-output method calls keep the value stack balanced.

fn dbl(src: &str) -> Vec<f64> {
    match adytum_vm::eval_capture(src, "t", "result").expect("eval") {
        adytum_core::Value::Double(a) => a.data().to_vec(),
        other => panic!("expected double, got {other:?}"),
    }
}

const P_CLASS: &str = r#"
classdef P
  methods
    function [m, i] = max2(obj, a, b)
      if a >= b
        m = a; i = 1;
      else
        m = b; i = 2;
      end
    end
  end
end
"#;

#[test]
fn multi_output_method_calls() {
    // [m, i] = p.max2(7, 3) -> m = 7, i = 1 (a >= b branch of the fixture)
    let src = format!("p = P(); [m, i] = p.max2(7, 3); result = [m, i];\n{P_CLASS}");
    assert_eq!(dbl(&src), vec![7.0, 1.0]);
    // placeholder target still consumes the first output
    let src = format!("p = P(); [~, i] = p.max2(7, 3); result = i;\n{P_CLASS}");
    assert_eq!(dbl(&src), vec![1.0]);
    // nested expression takes only the first output
    let src = format!("p = P(); result = sum(p.max2(7, 3));\n{P_CLASS}");
    assert_eq!(dbl(&src), vec![7.0]);
    // reversed arguments pick the second branch
    let src = format!("p = P(); [m, i] = p.max2(3, 7); result = [m, i];\n{P_CLASS}");
    assert_eq!(dbl(&src), vec![7.0, 2.0]);
}

#[test]
fn multi_output_varargout_method() {
    let class = r#"
classdef V
  methods
    function varargout = multi(obj)
      varargout{1} = 1;
      varargout{2} = 2;
      varargout{3} = 3;
    end
  end
end
"#;
    let src = format!("v = V(); [a, b, c] = v.multi(); result = [a, b, c];\n{class}");
    assert_eq!(dbl(&src), vec![1.0, 2.0, 3.0]);
    let src = format!("v = V(); [a, b] = v.multi(); result = [a, b];\n{class}");
    assert_eq!(dbl(&src), vec![1.0, 2.0]);
    let src = format!("v = V(); x = v.multi(); result = x;\n{class}");
    assert_eq!(dbl(&src), vec![1.0]);
}
