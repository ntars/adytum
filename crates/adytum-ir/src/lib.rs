//! Name resolution and bytecode representation for Adytum.
//!
//! M0 only fixes the public stand-in; lowering lands in M2.

use adytum_core::AdytumError;

/// Placeholder for lowering `.m` source to bytecode.
pub fn compile(_source: &str) -> Result<(), AdytumError> {
    Err(AdytumError::Unimplemented {
        feature: "adytum-ir::compile",
        milestone: "M2",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_reports_m2_stub() {
        let error = compile("x = 1;").unwrap_err();
        assert_eq!(
            error,
            AdytumError::Unimplemented {
                feature: "adytum-ir::compile",
                milestone: "M2"
            }
        );
    }
}
