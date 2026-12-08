mod codec8;
mod reader;

use crate::{avl::TcpAvlDataPacket, decode::reader::Reader, error::DecodeError};

pub fn decode_tcp(payload: &[u8]) -> Result<TcpAvlDataPacket, DecodeError> {
    let mut reader = Reader::new(payload);

    todo!()
}
