use chrono::{DateTime, Utc};

use crate::{Altitude, Codec, Imei, InvalidPriorityError, Latitude, Longitude};

#[derive(Debug)]
pub enum TcpMessage {
    Imei(Imei),
    Avl(TcpPacket),
}

#[derive(Debug)]
pub struct TcpPacket {
    pub codec: Codec,
    pub records: Vec<Record>,
    pub response: [u8; 4],
}

pub struct UdpPacket {
    pub packet_id: u16,
    pub avl_packet_id: u8,
    pub imei: Imei,
    pub codec: Codec,
    pub records: Vec<Record>,
    pub response: [u8; 7],
}

#[derive(Debug)]
pub struct Record {
    pub timestamp: DateTime<Utc>,
    pub priority: Priority,
    pub gps_element: GpsElement,
    pub io_element: IoElement,
}

#[derive(Debug, PartialEq)]
pub enum Priority {
    Low = 0,
    High = 1,
    Panic = 2,
}

impl TryFrom<u8> for Priority {
    type Error = InvalidPriorityError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Low),
            1 => Ok(Self::High),
            2 => Ok(Self::Panic),
            _ => Err(InvalidPriorityError { value }),
        }
    }
}

#[derive(Debug)]
pub struct GpsElement {
    pub longitude: Longitude,
    pub latitude: Latitude,
    pub altitude: Altitude,
    pub angle: u16,
    pub satellites: u8,
    pub speed: u16,
}

#[derive(Debug, PartialEq)]
pub struct IoElement {
    pub event_io_id: u16,
    pub generation_type: Option<u8>,
    pub entries: Vec<IoEntry>,
}

impl IoElement {
    pub fn contains_entry(&self, id: u16, value: &[u8]) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.id == id && entry.value.as_slice() == value)
    }
}

#[derive(Debug, PartialEq)]
pub struct IoEntry {
    pub id: u16,
    pub value: Vec<u8>,
}
