use crc::{CRC_16_ARC, Crc};

use crate::{Codec, DecodeError, TcpMessage, TcpPacket, codecs, packet::UdpPacket, reader::Reader};

const CRC16: Crc<u16> = Crc::<u16>::new(&CRC_16_ARC);

pub fn decode_tcp(payload: &[u8]) -> Result<TcpMessage, DecodeError> {
    if payload.starts_with(&[0x00, 0x0F]) {
        let mut reader = Reader::new(payload);

        let imei = decode_imei(&mut reader)?;

        if reader.remaining() != 0 {
            return Err(DecodeError::TrailingBytes);
        }

        return Ok(TcpMessage::Imei(imei));
    } else {
        decode_avl(payload).map(TcpMessage::Avl)
    }
}

fn decode_avl(payload: &[u8]) -> Result<TcpPacket, DecodeError> {
    let mut reader = Reader::new(payload);

    let preamble = reader.read_u32()?;
    if preamble != 0 {
        return Err(DecodeError::InvalidPreamble);
    }

    let expected_data_field_length = reader.read_u32()? as usize;
    let data_field_start = reader.offset();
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

    let data_field_end = reader.offset();
    let actual_data_field_length = data_field_end - data_field_start;
    if actual_data_field_length != expected_data_field_length {
        return Err(DecodeError::InvalidDataFieldLength {
            actual: actual_data_field_length,
            expected: expected_data_field_length,
        });
    }

    let checksum = reader.read_u32()?;

    let data_field = &payload[data_field_start..data_field_end];

    if checksum != u32::from(CRC16.checksum(data_field)) {
        return Err(DecodeError::InvalidChecksum);
    }

    if reader.remaining() != 0 {
        return Err(DecodeError::TrailingBytes);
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
