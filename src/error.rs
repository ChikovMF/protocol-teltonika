#[derive(Debug)]
pub enum DecodeError {
    UnexpectedEof,
    InvalidPreamble,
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
