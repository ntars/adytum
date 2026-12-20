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

#[cfg(test)]
mod tests {
    use super::*;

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
