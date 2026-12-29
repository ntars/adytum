#![no_main]
//! Fuzz the VM: parse-ok programs run under a bounded step limit and must
//! never panic (errors are fine).
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        if text.len() > 4096 {
            return;
        }
        let parsed = adytum_syntax::parse(text);
        if !parsed.diagnostics.is_empty() {
            return;
        }
        let _ = adytum_vm::eval_capture_bounded(text, "fuzz", "result", 10_000);
    }
});
