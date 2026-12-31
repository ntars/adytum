//! Shared error and exception types for the Adytum runtime.

use std::fmt;

/// MATLAB-style exception carried through `try` / `catch`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MException {
    /// Error identifier, e.g. `Adytum:UndefinedFunction`.
    pub identifier: String,
    /// Human-readable message.
    pub message: String,
}

impl MException {
    /// Creates an exception.
    pub fn new(identifier: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            identifier: identifier.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for MException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.identifier, self.message)
    }
}

/// Error type shared by every Adytum crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdytumError {
    /// Feature is scheduled for a later milestone and is not implemented yet.
    Unimplemented {
        /// Fully qualified entry point that was called.
        feature: &'static str,
        /// Milestone that delivers it.
        milestone: &'static str,
    },
    /// Lexical or syntax error at a byte offset in a source file.
    Syntax {
        /// Byte offset in the UTF-8 source.
        offset: usize,
        /// Human-readable diagnostic.
        message: String,
    },
    /// Runtime error with a MATLAB-style identifier and message.
    Runtime {
        /// Error identifier (for example `Adytum:UndefinedFunction`).
        id: String,
        /// Human-readable diagnostic.
        message: String,
    },
    /// Runtime error carrying the source location of the failing statement
    /// (unit name and byte offset in that unit's source).
    RuntimeAt {
        /// Error identifier (for example `Adytum:UndefinedFunction`).
        id: String,
        /// Human-readable diagnostic.
        message: String,
        /// Unit (script name or function name) where the error occurred.
        unit: String,
        /// Byte offset in the unit's source.
        offset: usize,
    },
    /// I/O error raised while reading or writing a file.
    Io {
        /// Human-readable diagnostic.
        message: String,
    },
}

impl AdytumError {
    /// Stable machine-readable kind name.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Unimplemented { .. } => "unimplemented",
            Self::Syntax { .. } => "syntax",
            Self::Runtime { .. } | Self::RuntimeAt { .. } => "runtime",
            Self::Io { .. } => "io",
        }
    }

    /// Source location `(unit, byte_offset)` when the error carries one.
    /// Syntax errors carry an offset without a unit (the caller knows the
    /// source); runtime errors located by the VM carry both.
    pub fn location(&self) -> Option<(&str, usize)> {
        match self {
            Self::RuntimeAt { unit, offset, .. } => Some((unit, *offset)),
            Self::Syntax { offset, .. } => Some(("", *offset)),
            _ => None,
        }
    }

    /// Converts a runtime error into an [`MException`]; other kinds become a
    /// generic `Adytum:Internal` exception.
    pub fn to_exception(&self) -> MException {
        match self {
            Self::Runtime { id, message } | Self::RuntimeAt { id, message, .. } => {
                MException::new(id.clone(), message.clone())
            }
            other => MException::new("Adytum:Internal", other.to_string()),
        }
    }
}

impl fmt::Display for AdytumError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unimplemented { feature, milestone } => {
                write!(
                    f,
                    "{feature} is not implemented yet (scheduled for {milestone})"
                )
            }
            Self::Syntax { offset, message } => {
                write!(f, "syntax error at byte {offset}: {message}")
            }
            Self::Runtime { id, message } | Self::RuntimeAt { id, message, .. } => {
                if id.is_empty() {
                    write!(f, "{message}")
                } else {
                    write!(f, "{id}: {message}")
                }
            }
            Self::Io { message } => write!(f, "I/O error: {message}"),
        }
    }
}

impl std::error::Error for AdytumError {}

/// Convenience constructor for runtime errors.
pub fn rt_error(id: &str, message: impl Into<String>) -> AdytumError {
    AdytumError::Runtime {
        id: id.to_string(),
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unimplemented_error_displays_milestone() {
        let error = AdytumError::Unimplemented {
            feature: "adytum-syntax::parse",
            milestone: "M1",
        };
        assert_eq!(error.kind(), "unimplemented");
        assert_eq!(
            error.to_string(),
            "adytum-syntax::parse is not implemented yet (scheduled for M1)"
        );
    }

    #[test]
    fn runtime_error_converts_to_exception() {
        let error = rt_error("Adytum:UndefinedFunction", "foo");
        assert_eq!(error.kind(), "runtime");
        assert_eq!(error.to_exception().identifier, "Adytum:UndefinedFunction");
    }
}
