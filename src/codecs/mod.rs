use crate::{Codec, DecodeError, packet::Record, reader::Reader};

pub(super) mod codec;
pub(super) mod codec8;

pub(super) type RecordDecoder = fn(&mut Reader<'_>) -> Result<Record, DecodeError>;

pub(super) fn resolve(codec: Codec) -> Result<RecordDecoder, DecodeError> {
    match codec {
        Codec::Codec8 => Ok(codec8::decode_record),
        // Codec::Codec8Extended => Ok(codec8_extended::decode_record),
        // Codec::Codec16 => Ok(codec16::decode_record),
        _ => Err(DecodeError::UnsupportedCodec {
            codec_value: codec.into(),
        }),
    }
}
