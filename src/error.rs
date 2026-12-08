pub enum DecodeError {
    UnexpectedEof,
    InvalidPreamble,
    UnsupportedCodec { codec: u8 },
    RecordCountMismatch,
}
