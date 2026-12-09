use crate::{
    DecodeError,
    packet::{GpsElement, IoElement, IoEntry, Priority, Record},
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
    let event_io_id = reader.read_u8()?;
    let total_io_count = usize::from(reader.read_u8()?);

    let mut entries = Vec::with_capacity(total_io_count);

    for value_size in [1, 2, 4, 8] {
        let io_count = reader.read_u8()?;

        for _ in 0..io_count {
            let id = reader.read_u8()?;
            let value = reader.read_bytes(value_size)?.to_vec();

            entries.push(IoEntry { id, value });
        }
    }

    if entries.len() != total_io_count {
        return Err(DecodeError::IoCountMismatch {
            declared: total_io_count,
            actual: entries.len(),
        });
    }

    Ok(IoElement {
        event_io_id,
        entries,
    })
}
