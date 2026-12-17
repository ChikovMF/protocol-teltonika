use chrono::{DateTime, Utc};

use crate::{
    Altitude, Codec, Imei, InvalidGenerationTypeError, InvalidPriorityError, Latitude, Longitude,
};

/// A decoded TCP message and its acknowledgment.
#[derive(Debug)]
pub struct TcpMessage {
    /// The decoded AVL packet, if present.
    pub packet: Option<AvlPacket>,
    pub(crate) avl_response: Option<[u8; 4]>,
}

impl TcpMessage {
    /// Returns the acknowledgment to send to the device on the same connection.
    pub fn response(&self) -> &[u8] {
        match &self.avl_response {
            Some(response) => response,
            None => &[0x01],
        }
    }
}

/// A decoded UDP packet and its acknowledgment.
#[derive(Debug)]
pub struct UdpMessage {
    /// Packet ID from the Teltonika UDP header.
    pub packet_id: u16,
    /// Identifier of the AVL packet within the UDP packet.
    pub avl_packet_id: u8,
    /// The decoded AVL packet.
    pub packet: AvlPacket,
    pub(crate) response: [u8; 7],
}

impl UdpMessage {
    /// Returns the acknowledgment to send to the sender.
    pub fn response(&self) -> &[u8] {
        &self.response
    }
}

/// Decoded AVL telemetry.
#[derive(Debug)]
pub struct AvlPacket {
    /// IMEI of the device that sent the packet.
    pub imei: Imei,
    /// Packet codec.
    pub codec: Codec,
    /// Telemetry records.
    pub records: Vec<AvlRecord>,
}

#[derive(Debug)]
pub struct AvlRecord {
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
pub enum GenerationType {
    OnExit,
    OnEntrance,
    OnBoth,
    Reserved,
    Hysteresis,
    OnChange,
    Eventual,
    Periodical,
}

impl TryFrom<u8> for GenerationType {
    type Error = InvalidGenerationTypeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::OnExit),
            1 => Ok(Self::OnEntrance),
            2 => Ok(Self::OnBoth),
            3 => Ok(Self::Reserved),
            4 => Ok(Self::Hysteresis),
            5 => Ok(Self::OnChange),
            6 => Ok(Self::Eventual),
            7 => Ok(Self::Periodical),
            _ => Err(InvalidGenerationTypeError { value }),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct IoElement {
    pub event_io_id: u16,
    pub generation_type: Option<GenerationType>,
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
