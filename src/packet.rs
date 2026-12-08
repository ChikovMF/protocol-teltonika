use crate::Codec;

#[derive(Debug)]
pub struct TcpPacket {
    pub codec: Codec,
    pub records: Vec<Record>,
}

pub struct UdpPacket;

#[derive(Debug)]
pub struct Record;

pub enum Priority {
    Low = 0,
    High = 1,
    Panic = 2,
}

pub struct GpsElement {
    pub longitude: i32,
    pub latitude: i32,
    pub altitude: i16,
    pub angle: u16,
    pub satellites: u8,
    pub speed: u16,
}

pub struct IoElement;

pub struct IoEntry;
