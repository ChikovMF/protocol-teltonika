/// A Teltonika protocol codec identifier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Codec {
    Codec8 = 0x08,
    Codec8Extended = 0x8E,
    Codec16 = 0x10,
    Codec12 = 0x0C,
    Codec13 = 0x0D,
    Codec14 = 0x0E,
}

impl Codec {
    pub(crate) fn from_code(value: u8) -> Option<Self> {
        match value {
            0x08 => Some(Self::Codec8),
            0x8E => Some(Self::Codec8Extended),
            0x10 => Some(Self::Codec16),
            0x0C => Some(Self::Codec12),
            0x0D => Some(Self::Codec13),
            0x0E => Some(Self::Codec14),
            _ => None,
        }
    }
}
