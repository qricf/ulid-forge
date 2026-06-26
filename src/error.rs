use std::fmt;

/// Every failure the codec or the command line can report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UlidError {
    /// The text was not exactly 26 Crockford characters.
    InvalidLength { found: usize },
    /// A character outside the Crockford alphabet.
    InvalidChar { ch: char, index: usize },
    /// The leading character carried more than three value bits.
    Overflow,
    /// `--count` was zero, unparsable, or above the hard cap.
    BadCount { value: u64 },
    /// A flag was given without a value.
    MissingValue { flag: String },
    /// The flag is not part of the interface.
    UnknownFlag { flag: String },
}

impl fmt::Display for UlidError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UlidError::InvalidLength { found } => {
                write!(f, "expected 26 characters, got {found}")
            }
            UlidError::InvalidChar { ch, index } => {
                write!(f, "invalid character {ch:?} at index {index}")
            }
            UlidError::Overflow => write!(f, "first character must be 0-7"),
            UlidError::BadCount { value } => {
                write!(f, "count must be between 1 and 1000, got {value}")
            }
            UlidError::MissingValue { flag } => write!(f, "{flag} needs a value"),
            UlidError::UnknownFlag { flag } => write!(f, "unknown flag {flag}"),
        }
    }
}

impl std::error::Error for UlidError {}
