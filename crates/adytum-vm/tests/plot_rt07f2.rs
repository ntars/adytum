//! RT-07f-2: fill/patch/quiver3/peaks/sphere/cylinder/shading/lighting/view.

use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

#[test]
fn fill_quiver_peaks_sphere_cylinder_via_eval() {
    let _guard = LOCK.lock().unwrap();
    let src = r#"
figure;
fill([0 2 1], [0 0 1.5], 'r');
patch([0 1 0], [0 0 1], 'FaceColor', 'b');
quiver3([0 1], [0 0], [0 0], [1 0], [0 1], [0 0]);
[X, Y, Z] = sphere(8);
[CX, CY, CZ] = cylinder(1, 10);
P = peaks(49);
shading interp;
lighting gouraud;
view(3);
r = sqrt(X(:).^2 + Y(:).^2 + Z(:).^2);
result = [size(X), size(CX), size(P), double(max(abs(r - 1)) < 1e-12), round(max(P(:)) * 1e6) / 1e6, round(P(25, 25) * 1e6) / 1e6];
"#;
    let out = adytum_vm::eval_capture(src, "gfx2", "result").expect("eval");
    match out {
        adytum_core::Value::Double(a) => assert_eq!(
            a.data(),
            &[9.0, 9.0, 2.0, 11.0, 49.0, 49.0, 1.0, 8.075174, 0.981012]
        ),
        other => panic!("unexpected {other:?}"),
    }
}
