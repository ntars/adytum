// Minimal Rust embedding example using the libadytum C ABI directly.
// Build: rustc --edition 2021 examples/embed/rust/embed.rs -L target/release -l adytum -o /tmp/embed_rust
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

#[repr(C)]
struct AdytumSession {
    _private: [u8; 0],
}

extern "C" {
    fn adytum_session_new() -> *mut AdytumSession;
    fn adytum_session_free(s: *mut AdytumSession);
    fn adytum_session_eval(
        s: *mut AdytumSession,
        code: *const c_char,
        out_text: *mut *mut c_char,
    ) -> i32;
    fn adytum_string_free(text: *mut c_char);
}

fn main() {
    unsafe {
        let s = adytum_session_new();
        let code = CString::new("x = 6 * 7; disp(x);").unwrap();
        let mut out: *mut c_char = std::ptr::null_mut();
        let rc = adytum_session_eval(s, code.as_ptr(), &mut out);
        let text = if out.is_null() {
            String::new()
        } else {
            CStr::from_ptr(out).to_string_lossy().to_string()
        };
        println!("rust: eval rc={rc} out={text}");
        adytum_string_free(out);
        adytum_session_free(s);
    }
}
