#![no_main]
//! Fuzz the Adytum lexer/parser with arbitrary UTF-8 bytes: it must never
//! panic and must return (possibly empty) diagnostics.
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let parsed = adytum_syntax::parse(text);
        let _ = parsed.diagnostics.len();
    }
});
