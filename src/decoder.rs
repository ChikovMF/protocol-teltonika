use crate::{Codec, DecodeError, TcpPacket, codecs, packet::Record, reader::Reader};

pub fn decode_tcp(payload: &[u8]) -> Result<TcpPacket, DecodeError> {
    let mut reader = Reader::new(payload);

    let preamble = reader.read_u32()?;
    if preamble != 0 {
        return Err(DecodeError::InvalidPreamble);
    }

    let data_field_length = reader.read_u32()?;
    let codec = Codec::try_from(reader.read_u8()?)?;
    let amount_of_data = reader.read_u8()?;

    let codec_decoder = codecs::resolve(codec);

    todo!()
}

fn decode_record(reader: &mut Reader<'_>, codec: Codec) -> Result<Record, DecodeError> {
    todo!()
}
