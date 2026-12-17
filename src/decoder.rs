use crc::{CRC_16_ARC, Crc};

use crate::{
    AvlPacket, AvlRecord, Codec, DecodeError, Imei, ImeiPacket, TcpMessage, TcpPacket, UdpMessage,
    codecs, error::MessageDecodeError, reader::Reader,
};

const CRC16: Crc<u16> = Crc::<u16>::new(&CRC_16_ARC);

enum TcpFrame<'a> {
    Imei(&'a [u8]),
    Avl { data_field: &'a [u8], crc: u32 },
}

pub fn decode_tcp(payload: &[u8]) -> Result<TcpMessage, DecodeError> {
    let mut reader = Reader::new(payload);
    let frame = read_tcp_frame(&mut reader)?;
    let message = decode_tcp_frame(frame)?;

    let remaining_bytes = reader.remaining();
    if remaining_bytes != 0 {
        return Err(MessageDecodeError::TrailingBytes { remaining_bytes }.into());
    }

    Ok(message)
}

fn read_tcp_frame<'a>(reader: &mut Reader<'a>) -> Result<TcpFrame<'a>, MessageDecodeError> {
    let prefix = reader.read_u16()?;
    if usize::from(prefix) == Imei::LEN {
        return Ok(TcpFrame::Imei(reader.read_bytes(Imei::LEN)?));
    }

    if prefix != 0 || reader.read_u16()? != 0 {
        return Err(MessageDecodeError::InvalidPreamble);
    }

    let length = reader.read_u32()? as usize;
    let data_field = reader.read_bytes(length)?;
    let crc = reader.read_u32()?;
    Ok(TcpFrame::Avl { data_field, crc })
}

fn decode_tcp_frame(frame: TcpFrame<'_>) -> Result<TcpMessage, DecodeError> {
    match frame {
        TcpFrame::Imei(bytes) => Ok(TcpMessage::Imei(ImeiPacket {
            imei: Imei::try_from(bytes).map_err(MessageDecodeError::from)?,
            response: [0x01],
        })),
        TcpFrame::Avl { data_field, crc } => {
            Ok(TcpMessage::Avl(decode_tcp_avl_message(data_field, crc)?))
        }
    }
}

fn decode_tcp_avl_message(data_field: &[u8], declared_crc: u32) -> Result<TcpPacket, DecodeError> {
    let mut reader = Reader::new(data_field);
    let codec = Codec::try_from(reader.read_u8()?)
        .map_err(|error| DecodeError::UnsupportedCodec { codec: error.value })?;
    let records = decode_records(&mut reader, codec)?;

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

    let response = (records.len() as u32).to_be_bytes();
    Ok(TcpPacket {
        codec,
        records,
        response,
    })
}

fn decode_records(reader: &mut Reader<'_>, codec: Codec) -> Result<Vec<AvlRecord>, DecodeError> {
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

fn decode_imei_field(reader: &mut Reader<'_>) -> Result<Imei, MessageDecodeError> {
    let length = usize::from(reader.read_u16()?);
    let bytes = reader.read_bytes(length)?;

    Ok(Imei::try_from(bytes)?)
}

pub fn decode_udp(payload: &[u8]) -> Result<UdpMessage, DecodeError> {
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

    let codec = Codec::try_from(reader.read_u8()?)
        .map_err(|error| DecodeError::UnsupportedCodec { codec: error.value })?;
    let records = decode_records(&mut reader, codec)?;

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
        records.len() as u8,
    ];

    Ok(UdpMessage {
        packet_id,
        avl_packet_id,
        packet: AvlPacket {
            imei,
            codec,
            records,
        },
        response,
    })
}
