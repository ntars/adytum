//! RT-07f: fplot adaptive sampling and graphics builtins from eval.

use std::sync::Mutex;

/// The graphics state is process-global, so serialise these two tests.
static LOCK: Mutex<()> = Mutex::new(());

#[test]
fn fplot_adaptively_samples_sin() {
    let _guard = LOCK.lock().unwrap();
    let svg_path = std::env::temp_dir().join("adytum_rt07f_fplot.svg");
    let path_str = svg_path.to_string_lossy().replace('\\', "/");
    let src = format!(
        "close all; figure; fplot(@(x) sin(x), [0 2*pi]); saveas(gcf, '{}');",
        path_str
    );
    adytum_vm::run(&src, "fplot").expect("fplot run");
    let svg = std::fs::read_to_string(&svg_path).expect("svg output");
    let start = svg.find("<polyline").expect("polyline");
    let seg = &svg[start..];
    let pts_at = seg.find("points=\"").expect("points attr") + 8;
    let endq = seg[pts_at..].find('"').expect("closing quote");
    let pts: Vec<&str> = seg[pts_at..pts_at + endq].split_whitespace().collect();
    assert!(
        pts.len() > 40,
        "adaptive fplot should refine beyond the 33 initial samples, got {}",
        pts.len()
    );
    let _ = std::fs::remove_file(&svg_path);
}

#[test]
fn plotting_builtins_work_via_eval() {
    let _guard = LOCK.lock().unwrap();
    let src = r#"
close all;
figure;
plot([0 1], [0 1]);
line([0 1], [1 0], 'r--', 'LineWidth', 2);
text(0.5, 0.5, 'hi', 'FontSize', 12);
rectangle('Position', [0.2 0.2 0.3 0.3], 'FaceColor', [0.8 0.2 0.2]);
annotation('textbox', [0.1 0.1 0.3 0.1], 'String', 'box');
set(gca, 'XLim', [0 10]);
xl = get(gca, 'XLim');
zlim([0 5]);
zl = zlim();
figure;
tiledlayout(2, 2);
for k = 1:4
  nexttile;
  plot([1 2], [k k + 1]);
end
result = [numel(xl), xl, numel(zl), zl];
"#;
    let out = adytum_vm::eval_capture(src, "gfx", "result").expect("eval");
    match out {
        adytum_core::Value::Double(a) => assert_eq!(a.data(), &[2.0, 0.0, 10.0, 2.0, 0.0, 5.0]),
        other => panic!("unexpected {other:?}"),
    }
}
