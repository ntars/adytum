#![no_main]
//! Fuzz the format parsers (`.mat`/`.mlx`/`.fig`/`.slx`/`.p` sniffing) with
//! arbitrary bytes: inspect must return a result or an `Adytum:FormatError`,
//! never panic.
use libfuzzer_sys::fuzz_target;
use std::path::Path;

fuzz_target!(|data: &[u8]| {
    let names = ["a.mat", "a.mlx", "a.fig", "a.slx", "a.p"];
    let idx = if data.is_empty() {
        0
    } else {
        (data[0] as usize) % names.len()
    };
    let _ = adytum_formats::inspect_bytes(Path::new(names[idx]), data);
});
