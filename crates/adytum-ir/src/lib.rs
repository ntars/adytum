//! Name resolution and bytecode representation for Adytum.
//!
//! The IR translates the spanned AST from `adytum-syntax` into a stack-machine
//! bytecode with a constant pool embedded in instructions, function tables
//! for local and anonymous functions, and resolved jump targets.

pub mod bytecode;
pub mod lower;
pub mod opt;

pub use bytecode::{
    BinOp, ClassInfo, FileKind, FunctionCode, Insn, NameValueInfo, UnOp, Unit, shift_anonymous,
};
pub use lower::lower;
pub use opt::{fold_code, fold_unit};
