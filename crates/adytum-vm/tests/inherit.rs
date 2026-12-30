//! RT-05b: class inheritance, parent class file loading, and `obj@Parent(...)`.

use std::path::PathBuf;

fn fixture_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("adytum-inherit-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("Point.m"),
        "classdef Point\n  properties\n    x = 0\n    y = 0\n  end\n  methods\n    function obj = Point(x, y)\n      if nargin > 0, obj.x = x; end\n      if nargin > 1, obj.y = y; end\n    end\n    function r = norm(obj)\n      r = sqrt(obj.x^2 + obj.y^2);\n    end\n  end\nend\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("Point3.m"),
        "classdef Point3 < Point\n  properties\n    z = 0\n  end\n  methods\n    function obj = Point3(x, y, z)\n      obj@Point(x, y);\n      obj.z = z;\n    end\n    function r = norm3(obj)\n      r = sqrt(obj.x^2 + obj.y^2 + obj.z^2);\n    end\n  end\nend\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("Point3b.m"),
        "classdef Point3b < Point\n  properties\n    z = 0\n  end\n  methods\n    function obj = Point3b(x, y, z)\n      obj = obj@Point(x, y);\n      obj.z = z;\n    end\n  end\nend\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("Base.m"),
        "classdef Base < handle\n  properties\n    tag = 'base'\n  end\nend\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("Child.m"),
        "classdef Child < Base\n  properties\n    extra = 1\n  end\n  methods\n    function obj = Child()\n      obj@Base();\n    end\n  end\nend\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("Orphan.m"),
        "classdef Orphan < NoSuch\n  properties\n    v = 1\n  end\nend\n",
    )
    .unwrap();
    std::fs::write(dir.join("CycA.m"), "classdef CycA < CycB\nend\n").unwrap();
    std::fs::write(dir.join("CycB.m"), "classdef CycB < CycA\nend\n").unwrap();
    dir
}

fn doubles(src: &str) -> Vec<f64> {
    match adytum_vm::eval_capture(src, "t", "result").expect("eval") {
        adytum_core::Value::Double(a) => a.data().to_vec(),
        other => panic!("expected double, got {other:?}"),
    }
}

#[test]
fn inherit_point3_chain_and_methods() {
    let dir = fixture_dir("p3");
    let src = format!(
        "addpath('{d}'); q = Point3(1, 2, 3); result = [isa(q, 'Point'), isa(q, 'Point3'), q.x, q.norm(), q.norm3()];",
        d = dir.display()
    );
    let r = doubles(&src);
    assert_eq!(r[0], 1.0);
    assert_eq!(r[1], 1.0);
    assert_eq!(r[2], 1.0);
    assert!((r[3] - 5f64.sqrt()).abs() < 1e-12);
    assert!((r[4] - 14f64.sqrt()).abs() < 1e-12);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn inherit_both_parent_ctor_forms() {
    let dir = fixture_dir("forms");
    let src = format!(
        "addpath('{d}'); a = Point3(1, 2, 3); b = Point3b(4, 5, 6); result = [a.x, a.z, b.x, b.y, b.z];",
        d = dir.display()
    );
    assert_eq!(doubles(&src), vec![1.0, 3.0, 4.0, 5.0, 6.0]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn inherit_handle_parent_defaults() {
    let dir = fixture_dir("handle");
    let src = format!(
        "addpath('{d}'); r = Child(); result = [isa(r, 'Base'), double(strcmp(r.tag, 'base')), r.extra];",
        d = dir.display()
    );
    assert_eq!(doubles(&src), vec![1.0, 1.0, 1.0]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn inherit_missing_parent_and_cycle_errors() {
    let dir = fixture_dir("err");
    let src = format!(
        "addpath('{d}'); ok = false; try; o = Orphan(); catch e; ok = strcmp(e.identifier, 'Adytum:ClassNotFound'); end; result = double(ok);",
        d = dir.display()
    );
    assert_eq!(doubles(&src), vec![1.0]);
    let src = format!(
        "addpath('{d}'); ok = false; try; o = CycA(); catch e; ok = strcmp(e.identifier, 'Adytum:ClassCycle'); end; result = double(ok);",
        d = dir.display()
    );
    assert_eq!(doubles(&src), vec![1.0]);
    let _ = std::fs::remove_dir_all(&dir);
}
