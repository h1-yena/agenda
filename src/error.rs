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
    CLIParseError(CLIError),
}
#[derive(Debug)]
pub enum CLIError {
    CommandParseFailed { args: Vec<String>, reason: String },
    ParseIntError(ParseIntError),
    NotEnoughArguments,
}

impl Display for CLIError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            CLIError::CommandParseFailed { args, reason } => write!(
                f,
                "{:?} could not parse into command because: {reason}",
                args
            ),
            CLIError::ParseIntError(e) => write!(f, "Parse error: {}", e),
            CLIError::NotEnoughArguments => write!(f, "Not enough arguments provided!"),
        }
    }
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
            AgendaError::CLIParseError(e) => write!(f, "CLI Error: {e}"),
        }
    }
}
impl From<ParseIntError> for TaskParseError {
    fn from(value: ParseIntError) -> Self {
        TaskParseError::ParseIntError(value)
    }
}

impl From<ParseIntError> for CLIError {
    fn from(value: ParseIntError) -> Self {
        CLIError::ParseIntError(value)
    }
}

impl From<CLIError> for AgendaError {
    fn from(value: CLIError) -> Self {
        AgendaError::CLIParseError(value)
    }
}
impl Error for TaskParseError {}

impl Error for AgendaError {}

impl Error for JsonParseError {}

impl Error for CLIError {}
