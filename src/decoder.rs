use crate::{Codec, DecodeError, TcpPacket, codecs, packet::Record, reader::Reader};

pub fn decode_tcp(payload: &[u8]) -> Result<TcpPacket, DecodeError> {
    let mut reader = Reader::new(payload);

    let preamble = reader.read_u32()?;
    if preamble != 0 {
        return Err(DecodeError::InvalidPreamble);
    }

    let data_field_length = reader.read_u32()?;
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

    let checksum = reader.read_u32()?;

    Ok(TcpPacket { codec, records })
}

fn decode_record(reader: &mut Reader<'_>, codec: Codec) -> Result<Record, DecodeError> {
    todo!()
}
