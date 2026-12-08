use crate::DecodeError;

#[derive(Debug, Clone, Copy)]
pub enum Codec {
    Codec8 = 0x08,
    Codec8Extended = 0x8E,
    Codec16 = 0x10,
    Codec12 = 0x0C,
    Codec13 = 0x0D,
    Codec14 = 0x0E,
}

impl TryFrom<u8> for Codec {
    type Error = DecodeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x08 => Ok(Codec::Codec8),
            0x8E => Ok(Codec::Codec8Extended),
            0x10 => Ok(Codec::Codec16),
            0x0C => Ok(Codec::Codec12),
            0x0D => Ok(Codec::Codec13),
            0x0E => Ok(Codec::Codec14),
            codec_value => Err(DecodeError::UnsupportedCodec { codec_value }),
        }
    }
}

impl Into<u8> for Codec {
    fn into(self) -> u8 {
        self as u8
    }
}
