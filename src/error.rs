use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum MountError {
    Io(io::Error),
    MissingTable(String),
    BadLine { line: usize, reason: String },
    Usage(String),
}

impl fmt::Display for MountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MountError::Io(err) => write!(f, "cannot read mount table: {}", err),
            MountError::MissingTable(path) => write!(f, "no mount table at {}", path),
            MountError::BadLine { line, reason } => write!(f, "line {}: {}", line, reason),
            MountError::Usage(message) => write!(f, "{}", message),
        }
    }
}

impl Error for MountError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            MountError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for MountError {
    fn from(err: io::Error) -> Self {
        MountError::Io(err)
    }
}

impl MountError {
    pub fn exit_code(&self) -> i32 {
        match self {
            MountError::Io(_) => 1,
            MountError::MissingTable(_) => 2,
            MountError::BadLine { .. } => 3,
            MountError::Usage(_) => 4,
        }
    }
}
