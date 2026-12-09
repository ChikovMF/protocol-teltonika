use crate::{
    DecodeError,
    packet::{GpsElement, IoElement, Priority, Record},
    reader::Reader,
};

pub(super) fn decode_record(reader: &mut Reader<'_>) -> Result<Record, DecodeError> {
    let timestamp = reader.read_u64()?;
    let priority = Priority::try_from(reader.read_u8()?)?;

    let gps_element = GpsElement {
        longitude: reader.read_i32()?,
        latitude: reader.read_i32()?,
        altitude: reader.read_i16()?,
        angle: reader.read_u16()?,
        satellites: reader.read_u8()?,
        speed: reader.read_u16()?,
    };

    let io_element = decode_io_element(reader)?;

    Ok(Record {
        timestamp,
        priority,
        gps_element,
        io_element,
    })
}

fn decode_io_element(reader: &mut Reader<'_>) -> Result<IoElement, DecodeError> {
    let event_io_id = u16::from(reader.read_u8()?);
    let total_io_count = usize::from(reader.read_u8()?);

    Ok(IoElement { event_io_id })
}
