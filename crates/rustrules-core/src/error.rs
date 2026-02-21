// /home/gary/repos/rustrules/crates/rustrules-core/src/error.rs
use std::fmt;

/// All errors that can occur in the rustrules engine.
#[derive(Debug, thiserror::Error)]
pub enum RustrulesError {
    #[error("Parse error: {0}")]
    Parse(String),

    #[error("Evaluation error: {0}")]
    Eval(String),

    #[error("Type mismatch: expected {expected}, got {got}")]
    TypeMismatch { expected: String, got: String },

    #[error("Division by zero")]
    DivisionByZero,

    #[error("Unknown operator: {0}")]
    UnknownOperator(String),

    #[error("Unknown selector: {0}")]
    UnknownSelector(String),

    #[error("Unknown conjunction: {0}")]
    UnknownConjunction(String),

    #[error("Path not found: {0}")]
    PathNotFound(String),

    #[error("Invalid regex: {0}")]
    InvalidRegex(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, RustrulesError>;
