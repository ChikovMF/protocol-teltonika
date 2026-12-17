use crate::{Codec, DecodeError, error::RecordDecodeError, packet::AvlRecord, reader::Reader};

pub(super) mod codec;
mod codec16;
pub(super) mod codec8;
mod codec8_extended;

pub(super) type RecordDecoder = fn(&mut Reader<'_>) -> Result<AvlRecord, RecordDecodeError>;

pub(super) fn resolve_record_decoder(codec: Codec) -> Result<RecordDecoder, DecodeError> {
    match codec {
        Codec::Codec8 => Ok(codec8::decode_record),
        Codec::Codec8Extended => Ok(codec8_extended::decode_record),
        Codec::Codec16 => Ok(codec16::decode_record),
        _ => Err(DecodeError::UnsupportedCodec {
            codec: codec.into(),
        }),
    }
}
