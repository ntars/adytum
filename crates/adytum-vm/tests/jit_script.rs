//! RT-08a: whole-script JIT path for top-level `run`, with VM fallback.

#[test]
fn jit_script_loop_and_fallbacks() {
    // Scalar loop script: eligible for the whole-script JIT.
    let r = adytum_vm::run("s = 0;\nfor k = 1:1000\n  s = s + k;\nend\n", "t").expect("run");
    assert_eq!(r.output, "");
    // disp script: must stay on the VM (JIT refuses calls) and print 1..3.
    let r = adytum_vm::run("for k = 1:3\n  disp(k);\nend\n", "t").expect("run");
    let lines: Vec<&str> = r.output.lines().collect();
    assert_eq!(lines, vec!["1", "2", "3"]);
    // Script with a local function defined before the call.
    let r = adytum_vm::run("function y = f(x)\n  y = x + 1;\nend\ndisp(f(2))\n", "t").expect("run");
    assert_eq!(r.output.trim(), "3");
    // Script with local function after the statements (standard MATLAB style).
    let r = adytum_vm::run("disp(f(2))\nfunction y = f(x)\n  y = x + 1;\nend\n", "t").expect("run");
    assert_eq!(r.output.trim(), "3");
    // try/catch script: falls back to the VM, no crash.
    let r = adytum_vm::run(
        "s = 0;\ntry\n  s = 1;\ncatch e\n  s = 2;\nend\ndisp(s)\n",
        "t",
    )
    .expect("run");
    assert_eq!(r.output.trim(), "1");
    // Command-form script (`figure; hold on;`) falls back cleanly.
    let r = adytum_vm::run("figure;\nhold on;\ndisp(7)\n", "t").expect("run");
    assert_eq!(r.output.trim(), "7");
    // Errors must not be swallowed by the JIT path.
    assert!(adytum_vm::run("disp(undefined_xyz)\n", "t").is_err());
}

#[test]
fn jit_script_loop_timing_release() {
    if cfg!(debug_assertions) {
        return; // timing only meaningful with an optimized build
    }
    let t0 = std::time::Instant::now();
    let r =
        adytum_vm::run("s = 0;\nfor k = 1:10000000\n  s = s + k;\nend\n", "loop1e7").expect("run");
    let dt = t0.elapsed().as_secs_f64();
    assert_eq!(r.output, "");
    assert!(dt < 0.10, "run loop1e7 took {dt:.3} s (limit 0.10 s)");
}
