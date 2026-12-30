//! RT-09d: built-in help library entries (>= 4 lines each).

#[test]
fn core_help_entries_have_four_lines() {
    for name in ["sin", "plot", "mean", "eig"] {
        let r = adytum_vm::run(&format!("help {name}\n"), "t").expect("run help");
        let lines: Vec<&str> = r.output.lines().collect();
        assert!(lines.len() >= 4, "{name}: {:?}", r.output);
        assert!(r.output.contains('('), "{name}: {:?}", r.output);
        assert!(
            r.output.contains("示例") || r.output.contains("Example"),
            "{name}: {:?}",
            r.output
        );
        assert!(
            r.output.contains("参见") || r.output.contains("See also"),
            "{name}: {:?}",
            r.output
        );
    }
}

#[test]
fn help_text_covers_core_builtins() {
    for name in [
        "sin", "cos", "exp", "sqrt", "zeros", "ones", "eye", "sum", "mean", "min", "max", "disp",
        "error", "warning", "plot", "figure",
    ] {
        let text = adytum_builtins::help::help_text(name).expect(name);
        assert!(text.lines().count() >= 4, "{name}: {text}");
    }
    assert!(adytum_builtins::help::help_text("definitely_not_a_builtin").is_none());
}
