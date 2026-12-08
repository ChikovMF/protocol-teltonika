mod codec8;
mod reader;

use crate::{Codec, avl::TcpAvlDataPacket, decode::reader::Reader, error::DecodeError};

pub fn decode_tcp(payload: &[u8]) -> Result<TcpAvlDataPacket, DecodeError> {
    let mut reader = Reader::new(payload);

    let preamble = reader.read_u32()?;
    if preamble != 0 {
        return Err(DecodeError::InvalidPreamble);
    }

    let _ = reader.read_u32()?;

    let codec = Codec::try_from(reader.read_u8()?)?;

    let amount_of_data = reader.read_u8()?;

    todo!()
}
