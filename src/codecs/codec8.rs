use crate::{
    DecodeError,
    packet::{GpsElement, Record},
    reader::Reader,
};

pub(super) fn decode_record(reader: &mut Reader<'_>) -> Result<Record, DecodeError> {
    let timestamp = reader.read_u64()?;
    let priority = reader.read_u8()?;

    let gps_element = GpsElement {
        longitude: reader.read_i32()?,
        latitude: reader.read_i32()?,
        altitude: reader.read_i16()?,
        angle: reader.read_u16()?,
        satellites: reader.read_u8()?,
        speed: reader.read_u16()?,
    };

    todo!()
}
