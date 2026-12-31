//! Browser REPL bindings for Adytum (M6+).
//!
//! Compiled to `wasm32-unknown-unknown`, this crate exports a small JS API:
//! `new Repl()` creates a persistent session, `repl.eval(code)` returns the
//! console output (or an error message), and `repl.workspaceSize()` reports
//! the number of variables. On non-wasm targets the same API exists as plain
//! Rust for native testing.
//!
//! Build: `cargo build -p adytum-wasm --target wasm32-unknown-unknown`.
//! The generated `.wasm` needs a JS glue file (`wasm-bindgen` CLI) to run in
//! a browser; `examples/wasm/index.html` documents the expected API.

use adytum_core::AdytumError;
use adytum_vm::Session;

/// Persistent REPL session exposed to JavaScript.
pub struct Repl {
    session: Session,
}

impl Default for Repl {
    fn default() -> Self {
        Self::new()
    }
}

impl Repl {
    /// Creates a new REPL session.
    pub fn new() -> Self {
        Self {
            session: Session::new(),
        }
    }

    /// Evaluates `code`, returning console output on success or the error
    /// message on failure.
    pub fn eval(&mut self, code: &str) -> String {
        match self.session.eval(code) {
            Ok(result) => result.output,
            Err(error) => format!("{error}"),
        }
    }

    /// Number of variables in the base workspace.
    pub fn workspace_size(&self) -> usize {
        self.session.workspace().len()
    }
}

/// Formats an error for display (helper for hosts).
pub fn format_error(error: &AdytumError) -> String {
    format!("{error}")
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::Repl;
    use wasm_bindgen::prelude::*;

    /// JS-facing REPL wrapper.
    #[wasm_bindgen]
    pub struct WasmRepl {
        inner: Repl,
    }

    #[wasm_bindgen]
    impl WasmRepl {
        /// Creates a REPL session.
        #[wasm_bindgen(constructor)]
        pub fn new() -> Self {
            Self { inner: Repl::new() }
        }

        /// Evaluates code and returns output or an error message.
        pub fn eval(&mut self, code: &str) -> String {
            self.inner.eval(code)
        }

        /// Number of workspace variables.
        pub fn workspace_size(&self) -> usize {
            self.inner.workspace_size()
        }
    }

    impl Default for WasmRepl {
        fn default() -> Self {
            Self::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_output_matches_native_display() {
        let mut repl = Repl::new();
        let out = repl.eval("s = \"hello\"; disp(s);");
        // MATLAB disp(string scalar) prints the contents without quotes.
        assert!(
            out.contains("hello") && !out.contains("\"hello\""),
            "string display: {out}"
        );
        let out = repl.eval("c = 'ab'; disp(c);");
        assert!(out.contains("ab"), "char display: {out}");
        let matrix = repl.eval("disp([1 2; 3 4]);");
        assert!(
            matrix.contains("1  2") && matrix.contains("3  4"),
            "matrix display: {matrix}"
        );
    }

    #[test]
    fn repl_evaluates_and_keeps_state() {
        let mut repl = Repl::new();
        let out = repl.eval("x = 2 + 3; disp(x);");
        assert!(out.contains('5'), "output: {out}");
        assert_eq!(repl.workspace_size(), 1);
        let err = repl.eval("no_such_fn_wasm()");
        assert!(err.contains("UndefinedFunction"), "error: {err}");
        let out2 = repl.eval("x * 2");
        assert!(out2.contains("10"), "output: {out2}");
    }
}
