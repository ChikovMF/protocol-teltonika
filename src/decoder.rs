use crc::{CRC_16_ARC, Crc};

use crate::{
    Codec, DecodeError, TcpMessage, TcpPacket, codecs,
    error::{DecodeErrorReason, ImeiValidationError, MessageDecodeError},
    packet::{Record, UdpPacket},
    reader::Reader,
};

const CRC16: Crc<u16> = Crc::<u16>::new(&CRC_16_ARC);
const IMEI_LENGTH: u16 = 15;
const PREAMBLE: u32 = 0;

pub fn decode_tcp(payload: &[u8]) -> Result<TcpMessage, DecodeError> {
    if payload.starts_with(&IMEI_LENGTH.to_be_bytes()) {
        decode_tcp_imei_message(payload)
            .map(TcpMessage::Imei)
            .map_err(DecodeErrorReason::from)
    } else {
        decode_tcp_avl_message(payload).map(TcpMessage::Avl)
    }
    .map_err(DecodeError::new)
}

fn decode_tcp_imei_message(payload: &[u8]) -> Result<String, MessageDecodeError> {
    let mut reader = Reader::new(payload);
    let imei = decode_imei_field(&mut reader)?;

    let remaining_bytes = reader.remaining_bytes();
    if remaining_bytes != 0 {
        return Err(MessageDecodeError::TrailingBytes {
            offset: reader.offset(),
            remaining_bytes,
        });
    }

    Ok(imei)
}

fn decode_tcp_avl_message(payload: &[u8]) -> Result<TcpPacket, DecodeErrorReason> {
    let mut reader = Reader::new(payload);

    let preamble = reader.read_u32()?;
    if preamble != PREAMBLE {
        return Err(MessageDecodeError::InvalidPreamble {
            expected: PREAMBLE,
            actual: preamble,
        }
        .into());
    }

    let declared = reader.read_u32()? as usize;
    let data_field_start = reader.offset();
    let codec = Codec::try_from(reader.read_u8()?)?;
    let record_count = reader.read_u8()?;
    let records = decode_records(&mut reader, codec, record_count)?;

    let data_field = &payload[data_field_start..reader.offset()];
    if data_field.len() != declared {
        return Err(MessageDecodeError::InvalidDataFieldLength {
            declared,
            actual: data_field.len(),
        }
        .into());
    }

    if reader.remaining() != 0 {
        return Err(DecodeError::TrailingBytes);
    }

    Ok(TcpPacket {
        codec,
        records,
        response: u32::from(record_count).to_be_bytes(),
    })
}

fn decode_imei(reader: &mut Reader) -> Result<String, DecodeError> {
    let length = reader.read_u16()? as usize;

    if length != 15 {
        return Err(DecodeError::InvalidImei);
    }

    let bytes = reader.read_bytes(length)?;

    if !bytes.iter().all(u8::is_ascii_digit) {
        return Err(DecodeError::InvalidImei);
    }

    let imei = String::from_utf8(bytes.to_vec()).map_err(|_| DecodeError::InvalidImei)?;

    Ok(imei)
}

pub fn decode_udp(payload: &[u8]) -> Result<UdpPacket, DecodeError> {
    let mut reader = Reader::new(payload);

    let expected_packet_length = reader.read_u16()? as usize;
    let actual_packet_length = reader.remaining();

    if actual_packet_length != expected_packet_length {
        return Err(DecodeError::InvalidPacketLength {
            actual: actual_packet_length,
            expected: expected_packet_length,
        });
    }

    let packet_id = reader.read_u16()?;
    let _not_usable_byte = reader.read_u8()?;
    let avl_packet_id = reader.read_u8()?;
    let imei = decode_imei(&mut reader)?;

    let codec = Codec::try_from(reader.read_u8()?)?;
    let record_count = reader.read_u8()?;

    let codec_decoder = codecs::resolve(codec)?;
    let mut records = Vec::with_capacity(record_count as usize);

    for _ in 0..record_count {
        records.push(codec_decoder(&mut reader)?);
    }

    let repeated_record_count = reader.read_u8()?;
    if record_count != repeated_record_count {
        return Err(DecodeError::RecordCountMismatch);
    }

    if reader.remaining() != 0 {
        return Err(DecodeError::TrailingBytes);
    }

    let [packet_id_high, packet_id_low] = packet_id.to_be_bytes();
    let response: [u8; 7] = [
        0x00,
        0x05,
        packet_id_high,
        packet_id_low,
        0x01,
        avl_packet_id,
        record_count,
    ];

    Ok(UdpPacket {
        packet_id,
        avl_packet_id,
        imei,
        codec,
        records,
        response,
    })
}
