//! Coverage sweep over the self-authored samples in `corpus/formats/` and a
//! set of corrupt inputs: inspect/extract/disasm/fig helpers must never panic.
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/formats")
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                collect(&p, out);
            } else {
                out.push(p);
            }
        }
    }
}

fn samples() -> Vec<PathBuf> {
    let mut v = Vec::new();
    collect(&root(), &mut v);
    v.sort();
    v
}

#[test]
fn inspect_every_sample() {
    let list = samples();
    assert!(list.len() >= 15, "expected >= 15 format samples");
    for p in &list {
        let _ = adytum_formats::inspect(p);
    }
}

#[test]
fn extract_every_sample() {
    let tmp = std::env::temp_dir().join(format!("adytum-fmt-sweep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    for p in &samples() {
        let name = p.file_name().unwrap().to_string_lossy().replace('.', "_");
        let out = tmp.join(name);
        let _ = adytum_formats::extract_to(p, &out);
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn pcode_disasm_samples() {
    for p in &samples() {
        if p.extension().and_then(|e| e.to_str()) == Some("p") {
            let _ = adytum_formats::pcode_disasm(p);
        }
    }
}

#[test]
fn fig_lines_and_items_samples() {
    for p in &samples() {
        if p.extension().and_then(|e| e.to_str()) == Some("fig") {
            let _ = adytum_formats::fig_lines(p);
            let _ = adytum_formats::fig_items(p);
        }
    }
}

#[test]
fn corrupt_inputs_do_not_panic() {
    let bad: &[&[u8]] = &[
        b"",
        b"PK\x03\x04",
        b"PK\x03\x04garbage",
        b"not a zip at all",
        b"\x00\x00\x00\x00",
        b"MATLAB 5.0 MAT-file",
        b"\x89PNG\r\n\x1a\n",
        b"%!PS-Adobe-3.0",
    ];
    let names = [
        "a.mat",
        "a.mlx",
        "a.fig",
        "a.slx",
        "a.p",
        "a.mlapp",
        "a.sldd",
        "a.unknown",
    ];
    for n in names {
        for d in bad {
            let _ = adytum_formats::inspect_bytes(Path::new(n), d);
        }
    }
}

#[test]
fn inspect_bytes_matches_inspect_on_samples() {
    for p in &samples() {
        let Ok(data) = std::fs::read(p) else { continue };
        let a = adytum_formats::inspect(p).is_ok();
        let b = adytum_formats::inspect_bytes(p, &data).is_ok();
        assert_eq!(a, b, "inspect vs inspect_bytes mismatch for {p:?}");
    }
}
