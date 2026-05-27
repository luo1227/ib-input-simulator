use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    InvalidArgument,
    LibraryNotFound,
    LibraryLoadFailed,
    LibraryError,
    DeviceCreateFailed,
    DeviceNotFound,
    DeviceOpenFailed,
    IoError(String),
    Unsupported,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidArgument => write!(f, "invalid argument"),
            Error::LibraryNotFound => write!(f, "library not found"),
            Error::LibraryLoadFailed => write!(f, "library load failed"),
            Error::LibraryError => write!(f, "library error"),
            Error::DeviceCreateFailed => write!(f, "device create failed"),
            Error::DeviceNotFound => write!(f, "device not found"),
            Error::DeviceOpenFailed => write!(f, "device open failed"),
            Error::IoError(s) => write!(f, "IO error: {s}"),
            Error::Unsupported => write!(f, "unsupported operation"),
        }
    }
}

impl std::error::Error for Error {}

impl From<windows::core::Error> for Error {
    fn from(e: windows::core::Error) -> Self {
        Error::IoError(e.to_string())
    }
}
