use crate::{Codec, DecodeError, TcpPacket, packet::Record, reader::Reader};

pub fn decode_tcp(payload: &[u8]) -> Result<TcpPacket, DecodeError> {
    let mut reader = Reader::new(payload);

    let preamble = reader.read_u32()?;
    if preamble != 0 {
        return Err(DecodeError::InvalidPreamble);
    }

    let _ = reader.read_u32()?;

    let codec = Codec::try_from(reader.read_u8()?)?;

    let amount_of_data = reader.read_u8()?;

    todo!()
}

fn decode_record(reader: &mut Reader<'_>, codec: Codec) -> Result<Record, DecodeError> {
    todo!()
}
