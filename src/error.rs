use std::error::Error;
use std::fmt::{Display, Formatter, Result};
use std::num::ParseIntError;

#[derive(Debug)]
pub enum TaskParseError {
    MissingField(&'static str),
    InvalidStatus(String),
    ParseIntError(ParseIntError),
}

#[derive(Debug)]
pub enum JsonParseError {
    InvalidInput(String),
}
#[derive(Debug)]
pub enum AgendaError {
    OperationFailed {
        operation: &'static str,
        reason: String,
    },
    NoIdAvailable,
}
impl Display for JsonParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            JsonParseError::InvalidInput(field) => write!(f, "Invalid input: {field}"),
        }
    }
}

impl Display for TaskParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            TaskParseError::MissingField(field) => {
                write!(f, "Missing required field '{}'", field)
            }
            TaskParseError::InvalidStatus(s) => write!(f, "Invalid status '{}'", s),
            TaskParseError::ParseIntError(e) => write!(f, "Parse error: {}", e),
        }
    }
}

impl Display for AgendaError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            AgendaError::OperationFailed { operation, reason } => {
                write!(f, "Operation failed: {operation} for reason: {reason}")
            }
            AgendaError::NoIdAvailable => write!(f, "No free Id available"),
        }
    }
}
impl From<ParseIntError> for TaskParseError {
    fn from(value: ParseIntError) -> Self {
        TaskParseError::ParseIntError(value)
    }
}
impl Error for TaskParseError {}

impl Error for AgendaError {}

impl Error for JsonParseError {}
