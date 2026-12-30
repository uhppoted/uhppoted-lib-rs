use std::fmt;

/// Wrapper for a library specific error.
#[derive(Debug)]
pub struct Error {
    _kind: ErrorKind,
    message: String,
}

/// Library specific errors.
#[derive(Clone, Copy, Debug)]
pub enum ErrorKind {
    /// No response was received from the controller.
    _NoResponse,

    /// The operation timed out while waiting for a response.
    Timeout,
    /// An invalid network address was supplied.
    InvalidAddress,
    /// An invalid start date was supplied.
    InvalidStartDate,
    /// An invalid end date was supplied.
    InvalidEndDate,
    /// An invalid door control mode was supplied.
    InvalidDoorMode,
    /// An invalid interlock mode was supplied.
    InvalidInterlock,
    /// An invalid anti-passback mode was supplied.
    InvalidAntiPassback,
    /// Attempted to bind to a reserved network port.
    BindToReservedPort,
    /// A socket was bound to a reserved network port.
    BoundToReservedPort,
    /// A controller was invalid (typically for the incorrect controller or incorrect card).
    InvalidResponse,
    /// No card record matching the card number.
    CardNotFound,
    /// Card record at the index has been deleted.
    CardDeleted,
    /// No event record at the index.
    EventNotFound,
    /// Event record at the index has been overwritten.
    EventOverwritten,
    /// No time profile record for the profile ID.
    ProfileNotFound,
    /// Network error of some kind.
    IO,
    /// Something went wrong!
    Other,
}

impl std::error::Error for Error {}

impl Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Error {
        Error {
            _kind: ErrorKind::IO,
            message: format!("{}", err),
        }
    }
}

impl From<ErrorKind> for Error {
    fn from(kind: ErrorKind) -> Error {
        Error {
            _kind: kind,
            message: format!("{}", kind),
        }
    }
}

impl From<String> for Error {
    fn from(message: String) -> Error {
        Error {
            _kind: ErrorKind::Other,
            message: message.to_string(),
        }
    }
}

impl ErrorKind {
    pub(crate) fn as_str(&self) -> &'static str {
        use ErrorKind::*;
        match *self {
            InvalidAddress => "Invalid IPv4 address",
            InvalidStartDate => "Invalid start date",
            InvalidEndDate => "Invalid end date",
            InvalidDoorMode => "Invalid door mode",
            InvalidInterlock => "Invalid interlock",
            InvalidAntiPassback => "Invalid anti-passback",
            BindToReservedPort => "Bind address:port reserved for broadcast",
            BoundToReservedPort => "Bound address:port reserved for broadcast",
            _NoResponse => "No response to request",
            Timeout => "Timeout waiting for response from controller",
            InvalidResponse => "Invalid response from controller",
            CardNotFound => "Card not found",
            CardDeleted => "Card deleted",
            EventNotFound => "Event not found",
            EventOverwritten => "Event overwritten",
            ProfileNotFound => "Time profile not found",
            IO => "I/O",
            Other => "Other",
        }
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt.write_str(self.as_str())
    }
}
