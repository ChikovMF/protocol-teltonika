mod codec8;
mod reader;

use crate::{AvlCodec, avl::AvlData, decode::reader::Reader, error::DecodeError};

pub fn decode(payload: &[u8]) -> Result<AvlData, DecodeError> {
    let mut reader = Reader::new(payload);

    todo!()
}
