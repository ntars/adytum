//! Minimal dynamic library loading and C-function calling (MB-08 `calllib`).
//!
//! Self-authored wrapper over `libloading`: loads a shared library by name or
//! path and calls a symbol as `extern "C" fn(f64...) -> f64` (0–4 f64 args).
//! This crate is the second place (after `adytum-jit`) allowed to use `unsafe`.

#[cfg(not(target_arch = "wasm32"))]
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Mutex, OnceLock};

#[cfg(not(target_arch = "wasm32"))]
use libloading::{Library, Symbol};

#[cfg(target_arch = "wasm32")]
pub fn load(_name: &str) -> Result<(), String> {
    Err("loadlibrary: dynamic libraries are not available on wasm".into())
}

#[cfg(target_arch = "wasm32")]
pub fn is_loaded(_name: &str) -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
pub fn unload(_name: &str) -> Result<(), String> {
    Err("unloadlibrary: not available on wasm".into())
}

#[cfg(target_arch = "wasm32")]
pub fn call(_name: &str, _func: &str, _args: &[f64]) -> Result<f64, String> {
    Err("calllib: dynamic libraries are not available on wasm".into())
}

#[cfg(not(target_arch = "wasm32"))]
fn registry() -> &'static Mutex<HashMap<String, Library>> {
    static REG: OnceLock<Mutex<HashMap<String, Library>>> = OnceLock::new();
    REG.get_or_init(|| Mutex::new(HashMap::new()))
}

#[cfg(not(target_arch = "wasm32"))]
fn candidate_names(name: &str) -> Vec<String> {
    if name.contains('/') || name.contains('\\') {
        return vec![name.to_string()];
    }
    let mut v = vec![name.to_string()];
    if cfg!(target_os = "macos") {
        if name == "libm" {
            v.push("/usr/lib/libSystem.B.dylib".to_string());
        }
        v.push(format!("{name}.dylib"));
        v.push(format!("lib{name}.dylib"));
    } else if cfg!(windows) {
        v.push(format!("{name}.dll"));
    } else {
        v.push(format!("{name}.so"));
        v.push(format!("lib{name}.so"));
    }
    v
}

/// Loads (and caches) a shared library under `name`.
#[cfg(not(target_arch = "wasm32"))]
pub fn load(name: &str) -> Result<(), String> {
    let mut reg = registry().lock().map_err(|_| "library registry poisoned")?;
    if reg.contains_key(name) {
        return Ok(());
    }
    let mut last = String::new();
    for cand in candidate_names(name) {
        // SAFETY: loading a shared library is inherently unsafe; the user
        // asked for this library explicitly. We keep the Library alive for
        // the session.
        match unsafe { Library::new(&cand) } {
            Ok(lib) => {
                reg.insert(name.to_string(), lib);
                return Ok(());
            }
            Err(e) => last = format!("{cand}: {e}"),
        }
    }
    Err(format!("loadlibrary: cannot load '{name}' ({last})"))
}

/// True when `name` has been loaded.
#[cfg(not(target_arch = "wasm32"))]
pub fn is_loaded(name: &str) -> bool {
    registry()
        .lock()
        .map(|r| r.contains_key(name))
        .unwrap_or(false)
}

/// Unloads a previously loaded library.
#[cfg(not(target_arch = "wasm32"))]
pub fn unload(name: &str) -> Result<(), String> {
    let mut reg = registry().lock().map_err(|_| "library registry poisoned")?;
    reg.remove(name);
    Ok(())
}

/// Calls symbol `func` in library `name` with up to 4 `f64` arguments and
/// returns the `f64` result.
#[cfg(not(target_arch = "wasm32"))]
pub fn call(name: &str, func: &str, args: &[f64]) -> Result<f64, String> {
    if args.len() > 4 {
        return Err("calllib: at most 4 numeric arguments are supported".into());
    }
    if !is_loaded(name) {
        load(name)?;
    }
    let reg = registry().lock().map_err(|_| "library registry poisoned")?;
    let Some(lib) = reg.get(name) else {
        return Err(format!("calllib: library '{name}' is not loaded"));
    };
    // SAFETY: we transmute the symbol address to one of the supported C
    // function pointer shapes chosen by the argument count; the caller is
    // responsible for passing a symbol with a compatible signature.
    unsafe {
        let sym: Symbol<extern "C" fn() -> f64> = lib
            .get(func.as_bytes())
            .map_err(|e| format!("calllib: symbol '{func}' not found: {e}"))?;
        let addr = (*sym) as usize;
        let result = match args.len() {
            0 => {
                let q: extern "C" fn() -> f64 = std::mem::transmute(addr);
                q()
            }
            1 => {
                let q: extern "C" fn(f64) -> f64 = std::mem::transmute(addr);
                q(args[0])
            }
            2 => {
                let q: extern "C" fn(f64, f64) -> f64 = std::mem::transmute(addr);
                q(args[0], args[1])
            }
            3 => {
                let q: extern "C" fn(f64, f64, f64) -> f64 = std::mem::transmute(addr);
                q(args[0], args[1], args[2])
            }
            _ => {
                let q: extern "C" fn(f64, f64, f64, f64) -> f64 = std::mem::transmute(addr);
                q(args[0], args[1], args[2], args[3])
            }
        };
        Ok(result)
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn calls_cos_via_libm_alias() {
        load("libm").expect("load libm alias");
        let r = call("libm", "cos", &[0.0]).expect("cos");
        assert!((r - 1.0).abs() < 1e-12);
        let p = call("libm", "pow", &[2.0, 10.0]).expect("pow");
        assert!((p - 1024.0).abs() < 1e-9);
        unload("libm").unwrap();
        assert!(!is_loaded("libm"));
    }
}
