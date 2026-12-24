//! C ABI (`libadytum`) for embedding the Adytum runtime in host programs (M6).
//!
//! Handles are opaque pointers to an interactive [`Session`] (persistent base
//! workspace and function table). Strings crossing the boundary are
//! NUL-terminated UTF-8; strings returned by the library must be released
//! with [`adytum_string_free`]. This crate is one of the two places allowed
//! to use `unsafe` (the FFI boundary); everything else keeps
//! `unsafe_code = "forbid"`.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use adytum_vm::Session;

/// Opaque runtime handle.
pub struct AdytumSession {
    inner: Session,
}

/// Creates a new session. Returns null on allocation failure.
#[unsafe(no_mangle)]
pub extern "C" fn adytum_session_new() -> *mut AdytumSession {
    Box::into_raw(Box::new(AdytumSession {
        inner: Session::new(),
    }))
}

/// Frees a session created by [`adytum_session_new`]. Passing null is a no-op.
///
/// # Safety
///
/// `session` must be a pointer returned by `adytum_session_new` that has not
/// been freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adytum_session_free(session: *mut AdytumSession) {
    if !session.is_null() {
        // SAFETY: caller guarantees the pointer came from Box::into_raw.
        drop(unsafe { Box::from_raw(session) });
    }
}

/// Evaluates `code` (NUL-terminated UTF-8) in the session's base workspace.
///
/// On success returns 0 and stores a heap-allocated console-output string in
/// `*out_text` (empty string when nothing was printed); release it with
/// [`adytum_string_free`]. On failure returns 1 and stores the error message
/// the same way. Returns 2 when `session`, `code` or `out_text` is null.
///
/// # Safety
///
/// `session` must be a live session handle, `code` must be a valid
/// NUL-terminated string, and `out_text` must be a valid non-null out pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adytum_session_eval(
    session: *mut AdytumSession,
    code: *const c_char,
    out_text: *mut *mut c_char,
) -> i32 {
    if session.is_null() || code.is_null() || out_text.is_null() {
        return 2;
    }
    // SAFETY: pointer validity is the caller's contract.
    let session = unsafe { &mut *session };
    let text = match unsafe { CStr::from_ptr(code) }.to_str() {
        Ok(text) => text,
        Err(_) => {
            // SAFETY: `out_text` was checked non-null above.
            unsafe {
                *out_text = to_c_string("invalid UTF-8 in code".to_string());
            }
            return 2;
        }
    };
    match session.inner.eval(text) {
        Ok(result) => {
            let out = result.output;
            // SAFETY: `out_text` was checked non-null above.
            unsafe {
                *out_text = to_c_string(out);
            }
            0
        }
        Err(error) => {
            // SAFETY: `out_text` was checked non-null above.
            unsafe {
                *out_text = to_c_string(format!("{error}"));
            }
            1
        }
    }
}

/// Returns the number of variables currently in the base workspace
/// (0 when `session` is null).
///
/// # Safety
///
/// `session` must be a live session handle or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adytum_session_workspace_len(session: *mut AdytumSession) -> usize {
    if session.is_null() {
        return 0;
    }
    // SAFETY: pointer validity is the caller's contract.
    unsafe { &*session }.inner.workspace().len()
}

/// Returns the library version as a static NUL-terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn adytum_version() -> *const c_char {
    c"0.1.0-adytum-capi".as_ptr()
}

/// Releases a string allocated by [`adytum_session_eval`]. Null is a no-op.
///
/// # Safety
///
/// `text` must be a pointer returned through `out_text` by
/// `adytum_session_eval` that has not been freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adytum_string_free(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: produced by CString::into_raw in this library.
        drop(unsafe { CString::from_raw(text) });
    }
}

fn to_c_string(text: String) -> *mut c_char {
    CString::new(text.replace('\0', ""))
        .unwrap_or_else(|_| CString::new("").unwrap())
        .into_raw()
}

// ---------------------------------------------------------------------------
// Extended API: named workspace access, file execution, ABI version
// ---------------------------------------------------------------------------

/// ABI version of this header/implementation pair.
pub const ADYTUM_ABI_VERSION: u32 = 2;

/// Returns the ABI version number.
#[unsafe(no_mangle)]
pub extern "C" fn adytum_abi_version() -> u32 {
    ADYTUM_ABI_VERSION
}

/// Evaluates `code` and returns only the error message pointer (or null on
/// success). The returned string must be freed with [`adytum_string_free`].
///
/// # Safety
///
/// `session` must be a live handle and `code` a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adytum_session_eval_error(
    session: *mut AdytumSession,
    code: *const c_char,
) -> *mut c_char {
    if session.is_null() || code.is_null() {
        return to_c_string("null session or code".into());
    }
    let session = unsafe { &mut *session };
    let Ok(text) = unsafe { CStr::from_ptr(code) }.to_str() else {
        return to_c_string("invalid UTF-8 in code".into());
    };
    match session.inner.eval(text) {
        Ok(_) => std::ptr::null_mut(),
        Err(error) => to_c_string(format!("{error}")),
    }
}

/// Reads a workspace variable by name as a display string (or null when it
/// does not exist). Release with [`adytum_string_free`].
///
/// # Safety
///
/// `session` must be a live handle and `name` a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adytum_session_get(
    session: *mut AdytumSession,
    name: *const c_char,
) -> *mut c_char {
    if session.is_null() || name.is_null() {
        return std::ptr::null_mut();
    }
    let session = unsafe { &*session };
    let Ok(name) = unsafe { CStr::from_ptr(name) }.to_str() else {
        return std::ptr::null_mut();
    };
    match session.inner.workspace().get(name) {
        Some(value) => to_c_string(adytum_builtins::display::format_value(
            value,
            adytum_builtins::display::Format::Short,
        )),
        None => std::ptr::null_mut(),
    }
}

/// Runs a `.m` file (script or function file) in the session.
/// Returns 0 on success, 1 on error (see `adytum_session_last_error`).
///
/// # Safety
///
/// `session` must be a live handle and `path` a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adytum_session_run_file(
    session: *mut AdytumSession,
    path: *const c_char,
) -> i32 {
    if session.is_null() || path.is_null() {
        return 2;
    }
    let session = unsafe { &mut *session };
    let Ok(path) = unsafe { CStr::from_ptr(path) }.to_str() else {
        return 2;
    };
    let source = match std::fs::read_to_string(path) {
        Ok(source) => source,
        Err(_) => return 1,
    };
    match session.inner.eval(&source) {
        Ok(_) => 0,
        Err(_) => 1,
    }
}

/// Sets (defines) a workspace variable by evaluating `code` (a `.m`
/// expression or statement fragment, e.g. `"y = x + 1"` or `"y = 2"`) in
/// the session's base workspace. Returns 0 on success, 1 on error, 2 on
/// null arguments.
///
/// # Safety
///
/// `session` must be a live handle; `name` and `code` must be valid
/// NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adytum_session_set(
    session: *mut AdytumSession,
    name: *const c_char,
    code: *const c_char,
) -> i32 {
    if session.is_null() || name.is_null() || code.is_null() {
        return 2;
    }
    let session = unsafe { &mut *session };
    let Ok(name) = unsafe { CStr::from_ptr(name) }.to_str() else {
        return 2;
    };
    let Ok(code) = unsafe { CStr::from_ptr(code) }.to_str() else {
        return 2;
    };
    if session.inner.eval(code).is_err() {
        return 1;
    }
    if !session.inner.workspace().contains_key(name) {
        return 1;
    }
    0
}

/// Deletes a base workspace variable by name.
/// Returns 0 when the variable existed (and was removed), 1 when it did not
/// exist, 2 on null arguments.
///
/// # Safety
///
/// `session` must be a live handle; `name` must be a valid NUL-terminated
/// UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adytum_session_delete(
    session: *mut AdytumSession,
    name: *const c_char,
) -> i32 {
    if session.is_null() || name.is_null() {
        return 2;
    }
    let session = unsafe { &mut *session };
    let Ok(name) = unsafe { CStr::from_ptr(name) }.to_str() else {
        return 2;
    };
    if session.inner.delete_workspace_var(name) {
        0
    } else {
        1
    }
}

/// Lists the base workspace variable names, newline-separated.
/// Returns a heap-allocated string (release with adytum_string_free) or
/// null on null arguments. Names are sorted for deterministic output.
///
/// # Safety
///
/// `session` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adytum_session_list(session: *mut AdytumSession) -> *mut c_char {
    if session.is_null() {
        return std::ptr::null_mut();
    }
    let session = unsafe { &*session };
    let mut names: Vec<String> = session.inner.workspace().keys().cloned().collect();
    names.sort();
    if names.is_empty() {
        return to_c_string(String::new());
    }
    to_c_string(names.join("\n"))
}

/// Clears the base workspace (all variables are removed).
///
/// # Safety
///
/// `session` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adytum_session_clear(session: *mut AdytumSession) {
    if !session.is_null() {
        // SAFETY: pointer came from adytum_session_new; caller guarantees liveness.
        unsafe { &mut *session }.inner.clear_workspace();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set_str(session: *mut AdytumSession, name: &str, code: &str) -> i32 {
        let n = CString::new(name).unwrap();
        let c = CString::new(code).unwrap();
        unsafe { adytum_session_set(session, n.as_ptr(), c.as_ptr()) }
    }

    fn get_str(session: *mut AdytumSession, name: &str) -> String {
        let n = CString::new(name).unwrap();
        let out = unsafe { adytum_session_get(session, n.as_ptr()) };
        if out.is_null() {
            return String::new();
        }
        let text = unsafe { CStr::from_ptr(out) }.to_str().unwrap().to_string();
        unsafe { adytum_string_free(out) };
        text
    }

    fn list_str(session: *mut AdytumSession) -> String {
        let out = unsafe { adytum_session_list(session) };
        let text = unsafe { CStr::from_ptr(out) }.to_str().unwrap().to_string();
        unsafe { adytum_string_free(out) };
        text
    }

    #[test]
    fn capi_workspace_set_delete_list_clear() {
        let session = adytum_session_new();
        assert_eq!(set_str(session, "zz", "zz = 7"), 0);
        assert!(get_str(session, "zz").contains("7"), "get zz after set");
        assert!(list_str(session).contains("zz"), "list contains zz");
        assert_eq!(
            unsafe { adytum_session_delete(session, CString::new("zz").unwrap().as_ptr()) },
            0
        );
        assert_eq!(set_str(session, "zz", "no_such_fn_zz()"), 1);
        assert!(get_str(session, "zz").is_empty(), "zz gone");
        unsafe { adytum_session_clear(session) };
        assert_eq!(unsafe { adytum_session_workspace_len(session) }, 0);
        unsafe { adytum_session_free(session) };
    }

    #[test]
    fn c_abi_roundtrip() {
        let session = adytum_session_new();
        let code = CString::new("x = 2 + 3").unwrap();
        let mut out: *mut c_char = std::ptr::null_mut();
        let rc = unsafe { adytum_session_eval(session, code.as_ptr(), &mut out) };
        assert_eq!(rc, 0);
        let text = unsafe { CStr::from_ptr(out) }.to_str().unwrap().to_string();
        assert!(text.contains("5"), "got {text}");
        unsafe { adytum_string_free(out) };
        assert_eq!(unsafe { adytum_session_workspace_len(session) }, 1);
        unsafe { adytum_session_free(session) };
    }

    #[test]
    fn c_abi_error_path() {
        let session = adytum_session_new();
        let code = CString::new("no_such_fn_capi()").unwrap();
        let mut out: *mut c_char = std::ptr::null_mut();
        let rc = unsafe { adytum_session_eval(session, code.as_ptr(), &mut out) };
        assert_eq!(rc, 1);
        let text = unsafe { CStr::from_ptr(out) }.to_str().unwrap().to_string();
        assert!(text.contains("UndefinedFunction"));
        unsafe {
            adytum_string_free(out);
            adytum_session_free(session);
        }
        assert_eq!(
            unsafe {
                adytum_session_eval(std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut())
            },
            2
        );
    }
}
