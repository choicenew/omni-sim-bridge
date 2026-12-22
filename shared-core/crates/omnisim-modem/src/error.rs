//! Error types for AT command building, response parsing, eSIM JSON parsing, and config validation.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModemError {
    InvalidInput(String),
    ParseError(String),
    LpacError { code: i64, message: String },
}

impl std::fmt::Display for ModemError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModemError::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
            ModemError::ParseError(msg) => write!(f, "parse error: {msg}"),
            ModemError::LpacError { code, message } => {
                write!(f, "lpac error ({code}): {message}")
            }
        }
    }
}

impl std::error::Error for ModemError {}
