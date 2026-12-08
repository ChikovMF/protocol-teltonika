pub enum DecodeError {
    UnexpectedEof,
    InvalidPreamble,
    UnsupportedCodec { codec_value: u8 },
    RecordCountMismatch,
}
