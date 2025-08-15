use std::error::Error;

#[derive(Debug)]
pub enum TaskParseError {
    MissingField(&'static str),
    InvalidStatus(String),
    ParseIntError(std::num::ParseIntError),
}

impl std::fmt::Display for TaskParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskParseError::MissingField(field) => {
                write!(f, "Missing required field '{}'", field)
            }
            TaskParseError::InvalidStatus(s) => write!(f, "Invalid status '{}'", s),
            TaskParseError::ParseIntError(e) => write!(f, "Parse error: {}", e),
        }
    }
}

impl Error for TaskParseError {}
