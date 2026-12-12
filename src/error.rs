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
    RecordCountMismatch,
    UnsupportedPriority { priority: u8 },
    IoCountMismatch { declared: usize, actual: usize },
    InvalidTimestamp { timestamp: u64 },
    InvalidDataFieldLength { actual: usize, expected: usize },
    TrailingBytes,
    InvalidChecksum,
    InvalidImei,
    InvalidPacketLength { actual: usize, expected: usize },
}
