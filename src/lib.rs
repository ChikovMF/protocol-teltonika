//! Decode Teltonika AVL packets in Codec 8, Codec 8 Extended, and Codec 16.
//!
//! Use [`TcpDecoder`] for a TCP connection or [`UdpDecoder::decode`] for a UDP packet.

mod codecs;
mod coordinates;
mod decoder;
mod error;
mod imei;
mod packet;
mod reader;

pub use codecs::codec::Codec;
pub use coordinates::{Altitude, Latitude, Longitude};
pub use decoder::{TcpDecoder, UdpDecoder};
pub use error::{
    DecodeError, ImeiValidationError, InvalidCodecError, InvalidGenerationTypeError,
    InvalidMessageReason, InvalidPriorityError,
};
pub use imei::Imei;
pub use packet::{
    AvlPacket, AvlRecord, GenerationType, GpsElement, IoElement, IoEntry, Priority, TcpMessage,
    UdpMessage,
};
