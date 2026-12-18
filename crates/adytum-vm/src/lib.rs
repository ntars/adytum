//! Bytecode virtual machine and execution semantics for Adytum.
//!
//! M0 only fixes the public stand-in; evaluation lands in M2.

use adytum_core::{AdytumError, Value};

/// Placeholder for evaluating `.m` source and returning its last value.
pub fn eval(_source: &str) -> Result<Value, AdytumError> {
    Err(AdytumError::Unimplemented {
        feature: "adytum-vm::eval",
        milestone: "M2",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eval_reports_m2_stub() {
        let error = eval("1 + 1").unwrap_err();
        assert_eq!(
            error,
            AdytumError::Unimplemented {
                feature: "adytum-vm::eval",
                milestone: "M2"
            }
        );
    }
}
