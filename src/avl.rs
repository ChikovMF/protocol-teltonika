#[derive(Debug)]
pub enum AvlCodec {
    Codec8 = 0x08,
    Codec8Extended = 0x8E,
    Codec16 = 0x10,
}

#[derive(Debug)]
pub struct AvlData {
    pub codec: AvlCodec,
}
