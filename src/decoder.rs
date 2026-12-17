use crc::{CRC_16_ARC, Crc};

use crate::{
    AvlPacket, AvlRecord, Codec, DecodeError, Imei, ImeiValidationError, TcpMessage, UdpMessage,
    codecs, error::MessageDecodeError, reader::Reader,
};

const CRC16: Crc<u16> = Crc::<u16>::new(&CRC_16_ARC);
const MAX_TCP_FRAME_LENGTH: usize = 32 * 1024;
const AVL_FRAME_OVERHEAD: usize = 12;
const MAX_AVL_DATA_LENGTH: usize = MAX_TCP_FRAME_LENGTH - AVL_FRAME_OVERHEAD;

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
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, bytes: &[u8]) {
        if self.offset != 0 {
            self.buffer.drain(..self.offset);
            self.offset = 0;
        }
        self.buffer.extend_from_slice(bytes);
    }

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
                self.imei = Some(Imei::try_from(bytes)?);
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
    let codec = Codec::try_from(reader.read_u8()?)
        .map_err(|error| DecodeError::UnsupportedCodec { codec: error.value })?;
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

    Ok(Imei::try_from(bytes)?)
}

pub struct UdpDecoder;

impl UdpDecoder {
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
