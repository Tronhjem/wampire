use std::{fmt, sync::mpsc::SendError};

use parity_ws::Error as WSError;
use rmp_serde::decode::Error as MsgPackError;
use serde_json::Error as JSONError;
use url::ParseError;

use crate::messages::{self, Reason};

use super::{ErrorType, Message, ID};

#[derive(Debug)]
pub struct Error {
    pub kind: ErrorKind,
}

#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum ErrorKind {
    WSError(WSError),
    URLError(ParseError),
    HandshakeError(Reason),
    UnexpectedMessage(&'static str), // Used when a peer receives another message before Welcome or Hello
    ThreadError(SendError<messages::Message>),
    ConnectionLost,
    Closing(String),
    JSONError(JSONError),
    MsgPackError(MsgPackError),
    MalformedData,
    InvalidMessageType(Message),
    InvalidState(&'static str),
    Timeout,
    ErrorReason(ErrorType, ID, Reason),
}
impl Error {
    pub fn new(kind: ErrorKind) -> Error {
        Error { kind }
    }

    fn get_description(&self) -> String {
        format!("WAMP Error: {}", self.kind)
    }

    #[inline]
    pub fn get_kind(self) -> ErrorKind {
        self.kind
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.get_description())
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorKind::WSError(e) => write!(f, "{}", e),
            ErrorKind::URLError(e) => write!(f, "{}", e),
            ErrorKind::HandshakeError(r) => write!(f, "{}", r),
            ErrorKind::ThreadError(e) => write!(f, "{}", e),
            ErrorKind::JSONError(e) => write!(f, "{}", e),
            ErrorKind::MsgPackError(e) => write!(f, "{}", e),
            ErrorKind::ErrorReason(_, _, s) => write!(f, "{}", s),
            ErrorKind::Closing(s) => write!(f, "{}", s),
            ErrorKind::UnexpectedMessage(s) | ErrorKind::InvalidState(s) => write!(f, "{}", s),
            ErrorKind::ConnectionLost => write!(f, "Connection Lost"),
            ErrorKind::MalformedData => write!(f, "Malformed Data"),
            ErrorKind::Timeout => write!(f, "Connection timed out"),
            ErrorKind::InvalidMessageType(t) => write!(f, "Invalid Message Type: {:?}", t),
        }
    }
}
