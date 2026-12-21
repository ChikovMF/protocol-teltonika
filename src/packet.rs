use chrono::{DateTime, Utc};

use crate::{
    Altitude, Codec, Imei, Latitude, Longitude,
    error::{InvalidGenerationTypeError, InvalidPriorityError},
};

/// A decoded TCP message and its acknowledgment.
#[derive(Debug)]
pub struct TcpMessage {
    /// The decoded AVL packet, or `None` if the message contains no AVL data.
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

/// Telemetry captured at a point in time.
#[derive(Debug)]
pub struct AvlRecord {
    /// Time the record was created, in UTC.
    pub timestamp: DateTime<Utc>,
    /// Priority assigned by the device.
    pub priority: Priority,
    /// GPS position and movement data.
    pub gps_element: GpsElement,
    /// IO values and event information.
    pub io_element: IoElement,
}

/// Priority assigned to an AVL record.
#[derive(Debug, PartialEq)]
pub enum Priority {
    Low = 0,
    High = 1,
    Panic = 2,
}

impl Priority {
    pub(crate) fn from_code(value: u8) -> Result<Self, InvalidPriorityError> {
        match value {
            0 => Ok(Self::Low),
            1 => Ok(Self::High),
            2 => Ok(Self::Panic),
            _ => Err(InvalidPriorityError { value }),
        }
    }
}

/// GPS position and movement data.
#[derive(Debug)]
pub struct GpsElement {
    pub longitude: Longitude,
    pub latitude: Latitude,
    pub altitude: Altitude,
    /// Heading in degrees from north.
    pub angle: u16,
    /// Number of satellites.
    pub satellites: u8,
    /// GPS speed in kilometers per hour.
    pub speed: u16,
}

/// The rule that triggered an IO event.
#[derive(Debug, PartialEq)]
pub enum GenerationType {
    /// The monitored value left its configured range.
    OnExit,
    /// The monitored value entered its configured range.
    OnEntrance,
    /// The monitored value entered or left its configured range.
    OnBoth,
    /// Reserved by the protocol.
    Reserved,
    /// The configured hysteresis rule triggered the event.
    Hysteresis,
    /// The monitored value changed.
    OnChange,
    /// The record was event-driven.
    Eventual,
    /// The record was generated periodically.
    Periodical,
}

impl GenerationType {
    pub(crate) fn from_code(value: u8) -> Result<Self, InvalidGenerationTypeError> {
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

/// IO values and event information for a record.
#[derive(Debug, PartialEq)]
pub struct IoElement {
    /// ID of the IO property that triggered the record, or zero when no property triggered it.
    pub event_io_id: u16,
    /// The generation type, if included in the record.
    pub generation_type: Option<GenerationType>,
    /// IO values in the record.
    pub entries: Vec<IoEntry>,
}

impl IoElement {
    /// Returns the IO entry with the given ID, or `None` if no matching entry exists.
    pub fn get_entry(&self, id: u16) -> Option<&IoEntry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// Checks for an entry with the given ID and value.
    pub fn contains_entry(&self, id: u16, value: &[u8]) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.id == id && entry.value.as_slice() == value)
    }
}

/// A value reported for one IO property.
#[derive(Debug, PartialEq)]
pub struct IoEntry {
    /// Teltonika IO property ID.
    pub id: u16,
    /// Raw bytes of the IO value.
    pub value: Vec<u8>,
}
