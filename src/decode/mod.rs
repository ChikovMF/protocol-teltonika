mod codec8;
mod reader;

use crate::{avl::AvlDataPacket, decode::reader::Reader, error::DecodeError};

pub fn decode(payload: &[u8]) -> Result<AvlDataPacket, DecodeError> {
    let mut reader = Reader::new(payload);

    todo!()
}
