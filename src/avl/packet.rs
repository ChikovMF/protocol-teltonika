use crate::{AvlRecord, Codec};

#[derive(Debug)]
pub struct TcpAvlDataPacket {
    pub codec: Codec,
    pub records: Vec<AvlRecord>,
}
