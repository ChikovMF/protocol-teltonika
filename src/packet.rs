use crate::Codec;

#[derive(Debug)]
pub struct TcpPacket {
    pub codec: Codec,
    pub records: Vec<Record>,
}

pub struct UdpPacket;

#[derive(Debug)]
pub struct Record;

pub enum Priority {}

pub struct GpsElement;

pub struct IoElement;

pub struct IoEntry;
