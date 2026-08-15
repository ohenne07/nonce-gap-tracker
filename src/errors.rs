use std::fmt;

/// Errors surfaced by the nonce tracker while reading logs or arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NonceError {
    /// A required JSON field was not present on the given line.
    MissingField { field: &'static str, line: usize },
    /// A numeric field held something that is not an unsigned integer.
    BadNumber { line: usize, value: String },
    /// A quoted string was opened but never closed.
    UnterminatedString { line: usize },
    /// The log parsed but held no records for the requested address.
    NoRecords { address: String },
    /// A command line flag was not recognised.
    UnknownFlag(String),
    /// A flag that needs a value was given without one.
    MissingValue(&'static str),
    /// No log path was supplied.
    NoInput,
    /// The log file could not be read from disk.
    ReadFailed(String),
}

impl fmt::Display for NonceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NonceError::MissingField { field, line } => {
                write!(f, "line {line}: missing field {field}")
            }
            NonceError::BadNumber { line, value } => {
                write!(f, "line {line}: {value} is not a nonce")
            }
            NonceError::UnterminatedString { line } => {
                write!(f, "line {line}: unterminated string literal")
            }
            NonceError::NoRecords { address } => {
                write!(f, "no transactions found for {address}")
            }
            NonceError::UnknownFlag(flag) => write!(f, "unknown argument {flag}"),
            NonceError::MissingValue(flag) => write!(f, "argument {flag} needs a value"),
            NonceError::NoInput => write!(f, "no log file given"),
            NonceError::ReadFailed(path) => write!(f, "cannot read log file {path}"),
        }
    }
}

impl std::error::Error for NonceError {}
