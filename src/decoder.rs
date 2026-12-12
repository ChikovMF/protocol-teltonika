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
        Ok(TcpMessage::Imei(decode_tcp_imei_message(payload)?))
    } else {
        Ok(TcpMessage::Avl(decode_tcp_avl_message(payload)?))
    }
    .map_err(DecodeError::new)
}

fn decode_tcp_imei_message(payload: &[u8]) -> Result<String, MessageDecodeError> {
    let mut reader = Reader::new(payload);
    let imei = decode_imei_field(&mut reader)?;

    let remaining_bytes = reader.remaining();
    if remaining_bytes != 0 {
        return Err(MessageDecodeError::TrailingBytes {
            offset: reader.offset(),
            remaining_bytes,
        });
    }

    Ok(imei)
}

fn decode_tcp_avl_message(payload: &[u8]) -> Result<TcpPacket, DecodeError> {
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
    let codec = Codec::try_from(reader.read_u8()?).map_err(|error| {
        DecodeError::new(DecodeErrorReason::UnsupportedCodec { id: error.value })
    })?;
    let records = decode_records(&mut reader, codec)?;

    let data_field = &payload[data_field_start..reader.offset()];
    if data_field.len() != declared {
        return Err(MessageDecodeError::InvalidDataFieldLength {
            declared,
            actual: data_field.len(),
        }
        .into());
    }

    let declared_crc = reader.read_u32()?;
    let actual_crc = u32::from(CRC16.checksum(data_field));
    if declared_crc != actual_crc {
        return Err(MessageDecodeError::InvalidChecksum {
            declared: declared_crc,
            actual: actual_crc,
        }
        .into());
    }

    let remaining_bytes = reader.remaining();
    if remaining_bytes != 0 {
        return Err(MessageDecodeError::TrailingBytes {
            offset: reader.offset(),
            remaining_bytes,
        }
        .into());
    }

    let response = (records.len() as u32).to_be_bytes();
    Ok(TcpPacket {
        codec,
        records,
        response,
    })
}

fn decode_records(reader: &mut Reader<'_>, codec: Codec) -> Result<Vec<Record>, DecodeError> {
    let record_count = reader.read_u8()?;
    let decode_record = codecs::resolve_record_decoder(codec)?;
    let mut records = Vec::with_capacity(usize::from(record_count));
    for record_index in 0..usize::from(record_count) {
        let record = decode_record(reader).map_err(|reason| MessageDecodeError::InvalidRecord {
            record_index,
            reason,
        })?;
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
