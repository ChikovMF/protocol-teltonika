use chrono::{DateTime, Utc};

use crate::{
    Altitude, GpsElement, Latitude, Longitude,
    error::RecordDecodeError,
    packet::{IoElement, IoEntry, Priority, Record},
    reader::Reader,
};

pub(super) fn decode_record(reader: &mut Reader<'_>) -> Result<Record, RecordDecodeError> {
    let timestamp = decode_timestamp(reader)?;
    let priority =
        Priority::try_from(reader.read_u8()?).map_err(RecordDecodeError::InvalidPriority)?;

    let gps_element = GpsElement {
        longitude: Longitude::from_raw(reader.read_i32()?),
        latitude: Latitude::from_raw(reader.read_i32()?),
        altitude: Altitude::from_raw(reader.read_i16()?),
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

fn decode_timestamp(reader: &mut Reader<'_>) -> Result<DateTime<Utc>, RecordDecodeError> {
    let value = reader.read_u64()?;
    i64::try_from(value)
        .ok()
        .and_then(DateTime::from_timestamp_millis)
        .ok_or(RecordDecodeError::InvalidTimestamp { value })
}

fn decode_io_element(reader: &mut Reader<'_>) -> Result<IoElement, RecordDecodeError> {
    let event_io_id = reader.read_u16()?;
    let generation_type = reader.read_u8()?;
    let total_io_count = usize::from(reader.read_u8()?);

    let mut entries = Vec::with_capacity(total_io_count);

    for value_size in [1, 2, 4, 8] {
        let io_count = reader.read_u8()?;

        for _ in 0..io_count {
            let id = reader.read_u16()?;
            let value = reader.read_bytes(value_size)?.to_vec();

            entries.push(IoEntry { id, value });
        }
    }

    if entries.len() != total_io_count {
        return Err(RecordDecodeError::IoCountMismatch {
            declared: total_io_count,
            actual: entries.len(),
        });
    }

    Ok(IoElement {
        event_io_id,
        generation_type: Some(generation_type),
        entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_wide_io_ids() {
        // Arrange
        let payload = hex::decode("0181070200000101811122334401018200000000000000FF").unwrap();
        let mut reader = Reader::new(&payload);
        let expected = IoElement {
            event_io_id: 385,
            generation_type: Some(7),
            entries: vec![
                IoEntry {
                    id: 385,
                    value: vec![0x11, 0x22, 0x33, 0x44],
                },
                IoEntry {
                    id: 386,
                    value: vec![0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF],
                },
            ],
        };

        // Act
        let actual = decode_io_element(&mut reader).unwrap();

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn rejects_io_count_mismatch() {
        // Arrange
        let payload = hex::decode("0181070100000000").unwrap();
        let mut reader = Reader::new(&payload);

        // Act
        let result = decode_io_element(&mut reader);

        // Assert
        assert!(matches!(
            result,
            Err(RecordDecodeError::IoCountMismatch {
                declared: 1,
                actual: 0,
            })
        ));
    }
}
