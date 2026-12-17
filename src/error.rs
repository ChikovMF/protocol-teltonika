use std::{error::Error, fmt};

use crate::reader::UnexpectedEof;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidPriorityError {
    pub value: u8,
}

impl fmt::Display for InvalidPriorityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Invalid priority {}", self.value)
    }
}

impl Error for InvalidPriorityError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidGenerationTypeError {
    pub value: u8,
}

impl fmt::Display for InvalidGenerationTypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Invalid generation type {}", self.value)
    }
}

impl Error for InvalidGenerationTypeError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidCodecError {
    pub value: u8,
}

impl fmt::Display for InvalidCodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Invalid codec {}", self.value)
    }
}

impl Error for InvalidCodecError {}

#[derive(Debug)]
pub enum DecodeError {
    InvalidMessage { reason: InvalidMessageReason },
    UnsupportedCodec { codec: u8 },
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMessage { reason } => reason.fmt(f),
            Self::UnsupportedCodec { codec } => write!(f, "Unsupported codec {codec}"),
        }
    }
}

impl Error for DecodeError {}

#[derive(Debug)]
pub struct InvalidMessageReason(MessageDecodeError);

impl fmt::Display for InvalidMessageReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl From<MessageDecodeError> for DecodeError {
    fn from(error: MessageDecodeError) -> Self {
        Self::InvalidMessage {
            reason: InvalidMessageReason(error),
        }
    }
}

impl From<UnexpectedEof> for DecodeError {
    fn from(error: UnexpectedEof) -> Self {
        MessageDecodeError::UnexpectedEof(error).into()
    }
}

impl From<ImeiValidationError> for DecodeError {
    fn from(error: ImeiValidationError) -> Self {
        MessageDecodeError::InvalidImei(error).into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImeiValidationError {
    InvalidLength { expected: usize, actual: usize },
    InvalidCharacter { value: char },
    InvalidEncoding,
}

impl fmt::Display for ImeiValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLength { expected, actual } => {
                write!(f, "Invalid IMEI length {actual} (expected {expected})")
            }
            Self::InvalidCharacter { value } => write!(f, "Invalid IMEI character {value:?}"),
            Self::InvalidEncoding => f.write_str("Invalid IMEI encoding"),
        }
    }
}

impl Error for ImeiValidationError {}

#[derive(Debug)]
pub(crate) enum MessageDecodeError {
    UnexpectedEof(UnexpectedEof),
    InvalidImei(ImeiValidationError),
    InvalidPreamble,
    InvalidDataFieldLength {
        declared: usize,
        actual: usize,
    },
    DataFieldLengthOutOfRange {
        length: usize,
    },
    InvalidPacketLength {
        declared: usize,
        actual: usize,
    },
    InvalidChecksum {
        declared: u32,
        actual: u32,
    },
    TrailingBytes {
        remaining_bytes: usize,
    },
    RecordCountMismatch {
        declared: u8,
        repeated: u8,
    },
    InvalidRecord {
        number: u8,
        reason: RecordDecodeError,
    },
}

impl From<UnexpectedEof> for MessageDecodeError {
    fn from(error: UnexpectedEof) -> Self {
        Self::UnexpectedEof(error)
    }
}

impl fmt::Display for MessageDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof(error) => error.fmt(f),
            Self::InvalidImei(error) => error.fmt(f),
            Self::InvalidPreamble => f.write_str("Invalid AVL packet header"),
            Self::InvalidDataFieldLength { declared, actual } => {
                write!(f, "Invalid data length {actual} (declared {declared})")
            }
            Self::DataFieldLengthOutOfRange { length } => {
                write!(f, "AVL data length out of range ({length} bytes)")
            }
            Self::InvalidPacketLength { declared, actual } => {
                write!(
                    f,
                    "Invalid UDP packet length (declared {declared}, received {actual})"
                )
            }
            Self::InvalidChecksum { declared, actual } => {
                write!(
                    f,
                    "AVL checksum mismatch (received {declared:#06X}, calculated {actual:#06X})"
                )
            }
            Self::TrailingBytes { remaining_bytes } => {
                write!(
                    f,
                    "Unexpected bytes after the AVL records ({remaining_bytes} extra)"
                )
            }
            Self::RecordCountMismatch { declared, repeated } => {
                write!(
                    f,
                    "AVL record count mismatch (declared {declared}, repeated {repeated})"
                )
            }
            Self::InvalidRecord { number, reason } => write!(f, "{reason} (AVL record {number})"),
        }
    }
}

#[derive(Debug)]
pub(crate) enum RecordDecodeError {
    UnexpectedEof(UnexpectedEof),
    InvalidTimestamp { value: u64 },
    InvalidPriority(InvalidPriorityError),
    InvalidGenerationType(InvalidGenerationTypeError),
    IoCountMismatch { declared: usize, actual: usize },
}

impl From<UnexpectedEof> for RecordDecodeError {
    fn from(error: UnexpectedEof) -> Self {
        Self::UnexpectedEof(error)
    }
}

impl fmt::Display for RecordDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof(error) => error.fmt(f),
            Self::InvalidTimestamp { value } => write!(f, "Invalid timestamp {value}"),
            Self::InvalidPriority(error) => error.fmt(f),
            Self::InvalidGenerationType(error) => error.fmt(f),
            Self::IoCountMismatch { declared, actual } => {
                write!(f, "Invalid IO count {actual} (declared {declared})")
            }
        }
    }
}

impl fmt::Display for UnexpectedEof {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Incomplete message")
    }
}
