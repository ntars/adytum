//! Operators and built-in function library for Adytum.
//!
//! M0 only fixes the public stand-in; the builtin table lands in M3.

use adytum_core::{AdytumError, Value};

/// Placeholder for dispatching a built-in call by name.
pub fn call(name: &str, _args: &[Value]) -> Result<Value, AdytumError> {
    let _ = name;
    Err(AdytumError::Unimplemented {
        feature: "adytum-builtins::call",
        milestone: "M3",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_reports_m3_stub() {
        let error = call("zeros", &[]).unwrap_err();
        assert_eq!(
            error,
            AdytumError::Unimplemented {
                feature: "adytum-builtins::call",
                milestone: "M3"
            }
        );
    }
}
