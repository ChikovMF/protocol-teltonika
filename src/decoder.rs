use crc::{CRC_16_ARC, Crc};

use crate::{
    AvlPacket, AvlRecord, Codec, DecodeError, Imei, TcpMessage, UdpMessage, codecs,
    error::{ImeiValidationError, MessageDecodeError},
    reader::Reader,
};

const CRC16: Crc<u16> = Crc::<u16>::new(&CRC_16_ARC);
const MAX_TCP_FRAME_LENGTH: usize = 32 * 1024;
const AVL_FRAME_OVERHEAD: usize = 12;
const MAX_AVL_DATA_LENGTH: usize = MAX_TCP_FRAME_LENGTH - AVL_FRAME_OVERHEAD;

/// Decodes Teltonika messages from a TCP connection.
///
/// After each read, pass the bytes to [`push`](Self::push) and retrieve all
/// complete messages with [`next_message`](Self::next_message).
/// Each decoded message provides a [response](TcpMessage::response) for the device.
///
/// # Examples
///
/// Handle a connection from a Teltonika device.
///
/// ```no_run
/// use std::io::{Read, Write};
/// use std::net::TcpStream;
/// use protocol_teltonika::TcpDecoder;
///
/// fn handle_connection(mut stream: TcpStream) -> Result<(), Box<dyn std::error::Error>> {
///     let mut decoder = TcpDecoder::new();
///     let mut buffer = [0; 4096];
///
///     loop {
///         let bytes_read = stream.read(&mut buffer)?;
///         if bytes_read == 0 {
///             return Ok(());
///         }
///
///         decoder.push(&buffer[..bytes_read]);
///         while let Some(message) = decoder.next_message()? {
///             if let Some(packet) = &message.packet {
///                 for record in &packet.records {
///                     println!("{record:?}");
///                 }
///             }
///             stream.write_all(message.response())?;
///         }
///     }
/// }
/// ```
///
/// See the [complete TCP server example](https://github.com/ChikovMF/protocol-teltonika/blob/master/examples/decode_tcp.rs).
#[derive(Default)]
pub struct TcpDecoder {
    buffer: Vec<u8>,
    offset: usize,
    imei: Option<Imei>,
}

enum TcpFrame<'a> {
    Imei(&'a [u8]),
    Avl {
        imei: Imei,
        data_field: &'a [u8],
        crc: u32,
    },
}

impl TcpDecoder {
    /// Creates a decoder for data received over TCP.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the device IMEI, or `None` if the device has yet to be identified.
    pub fn imei(&self) -> Option<Imei> {
        self.imei
    }

    /// Supplies bytes received on the connection.
    pub fn push(&mut self, bytes: &[u8]) {
        if self.offset != 0 {
            self.buffer.drain(..self.offset);
            self.offset = 0;
        }
        self.buffer.extend_from_slice(bytes);
    }

    /// Returns the next complete message, or `Ok(None)` when more bytes are needed.
    ///
    /// # Errors
    ///
    /// Returns [`DecodeError`] if the message cannot be decoded.
    pub fn next_message(&mut self) -> Result<Option<TcpMessage>, DecodeError> {
        let mut reader = Reader::new(&self.buffer[self.offset..]);
        let frame = match read_tcp_frame(&mut reader, self.imei) {
            Ok(frame) => frame,
            Err(MessageDecodeError::UnexpectedEof(_)) => return Ok(None),
            Err(error) => {
                self.buffer.clear();
                self.offset = 0;
                return Err(error.into());
            }
        };
        self.offset += reader.offset();

        let packet = match frame {
            TcpFrame::Imei(bytes) => {
                self.imei = Some(Imei::from_bytes(bytes)?);
                None
            }
            TcpFrame::Avl {
                imei,
                data_field,
                crc,
            } => Some(decode_tcp_avl_message(imei, data_field, crc)?),
        };
        let avl_response = packet
            .as_ref()
            .map(|packet| (packet.records.len() as u32).to_be_bytes());
        Ok(Some(TcpMessage {
            packet,
            avl_response,
        }))
    }
}

fn read_tcp_frame<'a>(
    reader: &mut Reader<'a>,
    imei: Option<Imei>,
) -> Result<TcpFrame<'a>, MessageDecodeError> {
    match imei {
        None => {
            let length = usize::from(reader.read_u16()?);
            if length != Imei::LEN {
                return Err(MessageDecodeError::InvalidImei(
                    ImeiValidationError::InvalidLength {
                        expected: Imei::LEN,
                        actual: length,
                    },
                ));
            }
            Ok(TcpFrame::Imei(reader.read_bytes(Imei::LEN)?))
        }
        Some(imei) => {
            if reader.read_u32()? != 0 {
                return Err(MessageDecodeError::InvalidPreamble);
            }
            let length = reader.read_u32()? as usize;
            if !(3..=MAX_AVL_DATA_LENGTH).contains(&length) {
                return Err(MessageDecodeError::DataFieldLengthOutOfRange { length });
            }
            let data_field = reader.read_bytes(length)?;
            let crc = reader.read_u32()?;
            Ok(TcpFrame::Avl {
                imei,
                data_field,
                crc,
            })
        }
    }
}

fn decode_tcp_avl_message(
    imei: Imei,
    data_field: &[u8],
    declared_crc: u32,
) -> Result<AvlPacket, DecodeError> {
    let mut reader = Reader::new(data_field);
    let packet = decode_avl_packet(&mut reader, imei)?;
    if reader.remaining() != 0 {
        return Err(MessageDecodeError::InvalidDataFieldLength {
            declared: data_field.len(),
            actual: reader.offset(),
        }
        .into());
    }

    let actual_crc = u32::from(CRC16.checksum(data_field));
    if declared_crc != actual_crc {
        return Err(MessageDecodeError::InvalidChecksum {
            declared: declared_crc,
            actual: actual_crc,
        }
        .into());
    }
    Ok(packet)
}

fn decode_avl_packet(reader: &mut Reader<'_>, imei: Imei) -> Result<AvlPacket, DecodeError> {
    let codec_id = reader.read_u8()?;
    let codec =
        Codec::from_code(codec_id).ok_or(DecodeError::UnsupportedCodec { codec: codec_id })?;
    let records = decode_records(reader, codec)?;

    Ok(AvlPacket {
        imei,
        codec,
        records,
    })
}

fn decode_records(reader: &mut Reader<'_>, codec: Codec) -> Result<Vec<AvlRecord>, DecodeError> {
    let record_count = reader.read_u8()?;
    let decode_record = codecs::resolve_record_decoder(codec)?;
    let mut records = Vec::with_capacity(usize::from(record_count));
    for number in 1..=record_count {
        let record = decode_record(reader)
            .map_err(|reason| MessageDecodeError::InvalidRecord { number, reason })?;
        records.push(record);
    }

    let repeated_record_count = reader.read_u8()?;
    if record_count != repeated_record_count {
        return Err(MessageDecodeError::RecordCountMismatch {
            declared: record_count,
            repeated: repeated_record_count,
        }
        .into());
    }
    Ok(records)
}

fn decode_imei_field(reader: &mut Reader<'_>) -> Result<Imei, DecodeError> {
    let length = usize::from(reader.read_u16()?);
    let bytes = reader.read_bytes(length)?;

    Ok(Imei::from_bytes(bytes)?)
}

/// Decodes Teltonika messages received over UDP.
pub struct UdpDecoder;

impl UdpDecoder {
    /// Decodes one complete UDP packet from a Teltonika device.
    ///
    /// The decoded message provides a [response](UdpMessage::response) for the sender.
    ///
    /// # Errors
    ///
    /// Returns [`DecodeError`] if the packet cannot be decoded.
    ///
    /// # Examples
    ///
    /// Receive a packet from a device and reply on the same socket.
    ///
    /// ```no_run
    /// use std::net::UdpSocket;
    /// use protocol_teltonika::UdpDecoder;
    ///
    /// fn receive_packet(socket: &UdpSocket) -> Result<(), Box<dyn std::error::Error>> {
    ///     let mut buffer = [0; 65_535];
    ///     let (bytes_read, sender) = socket.recv_from(&mut buffer)?;
    ///     let message = UdpDecoder::decode(&buffer[..bytes_read])?;
    ///
    ///     println!("Device: {}", message.packet.imei.as_str());
    ///     for record in &message.packet.records {
    ///         println!("{record:?}");
    ///     }
    ///     socket.send_to(message.response(), sender)?;
    ///     Ok(())
    /// }
    /// ```
    ///
    /// See the [complete UDP server example](https://github.com/ChikovMF/protocol-teltonika/blob/master/examples/decode_udp.rs).
    pub fn decode(payload: &[u8]) -> Result<UdpMessage, DecodeError> {
        let mut reader = Reader::new(payload);

        let declared = usize::from(reader.read_u16()?);
        let actual = reader.remaining();
        if actual != declared {
            return Err(MessageDecodeError::InvalidPacketLength { declared, actual }.into());
        }

        let packet_id = reader.read_u16()?;
        let _not_usable_byte = reader.read_u8()?;
        let avl_packet_id = reader.read_u8()?;
        let imei = decode_imei_field(&mut reader)?;
        let packet = decode_avl_packet(&mut reader, imei)?;
        let remaining_bytes = reader.remaining();
        if remaining_bytes != 0 {
            return Err(MessageDecodeError::TrailingBytes { remaining_bytes }.into());
        }

        let [packet_id_high, packet_id_low] = packet_id.to_be_bytes();
        let response: [u8; 7] = [
            0x00,
            0x05,
            packet_id_high,
            packet_id_low,
            0x01,
            avl_packet_id,
            packet.records.len() as u8,
        ];

        Ok(UdpMessage {
            packet_id,
            avl_packet_id,
            packet,
            response,
        })
    }
}
