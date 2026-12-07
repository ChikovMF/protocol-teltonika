mod codec8;
mod reader;

use crate::{avl::AvlData, error::DecodeError};

pub fn decode(payload: &[u8]) -> Result<AvlData, DecodeError> {
    todo!()
}
