use std::{error::Error, fmt::Display};

#[derive(Debug, PartialEq, Eq)]
pub enum CartridgeError {
    HeaderParseError(String),
}

impl Display for CartridgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CartridgeError::HeaderParseError(s) => write!(f, "Header parse error: {s}"),
        }
    }
}

impl Error for CartridgeError {}
