#[derive(Debug)]
pub enum Codec {
    Codec8 = 0x08,
    Codec8Extended = 0x8E,
    Codec16 = 0x10,
    Codec12 = 0x0C,
    Codec13 = 0x0D,
    Codec14 = 0x0E,
}

#[derive(Debug)]
pub struct TcpAvlDataPacket {
    pub codec: Codec,
    pub records: Vec<AvlRecord>,
}

#[derive(Debug)]
pub struct AvlRecord {}
