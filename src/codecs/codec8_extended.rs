use chrono::{DateTime, Utc};

use crate::{
    Altitude, GpsElement, Latitude, Longitude,
    error::RecordDecodeError,
    packet::{AvlRecord, IoElement, IoEntry, Priority},
    reader::Reader,
};

pub(super) fn decode_record(reader: &mut Reader<'_>) -> Result<AvlRecord, RecordDecodeError> {
    let timestamp = decode_timestamp(reader)?;
    let priority =
        Priority::from_code(reader.read_u8()?).map_err(RecordDecodeError::InvalidPriority)?;

    let gps_element = GpsElement {
        longitude: Longitude::from_raw(reader.read_i32()?),
        latitude: Latitude::from_raw(reader.read_i32()?),
        altitude: Altitude::from_raw(reader.read_i16()?),
        angle: reader.read_u16()?,
        satellites: reader.read_u8()?,
        speed: reader.read_u16()?,
    };

    let io_element = decode_io_element(reader)?;

    Ok(AvlRecord {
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
    let total_io_count = usize::from(reader.read_u16()?);

    let capacity = total_io_count.min(reader.remaining() / 3);
    let mut entries = Vec::with_capacity(capacity);

    for value_size in [1, 2, 4, 8] {
        let io_count = reader.read_u16()?;
        for _ in 0..io_count {
            let id = reader.read_u16()?;
            let value = reader.read_bytes(value_size)?.to_vec();
            entries.push(IoEntry { id, value });
        }
    }

    let variable_io_count = reader.read_u16()?;
    for _ in 0..variable_io_count {
        let id = reader.read_u16()?;
        let value_size = usize::from(reader.read_u16()?);
        let value = reader.read_bytes(value_size)?.to_vec();
        entries.push(IoEntry { id, value });
    }

    if entries.len() != total_io_count {
        return Err(RecordDecodeError::IoCountMismatch {
            declared: total_io_count,
            actual: entries.len(),
        });
    }

    Ok(IoElement {
        event_io_id,
        generation_type: None,
        entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_truncated_variable_io() {
        // Arrange
        let payload = hex::decode("018100010000000000000000000101810002AA").unwrap();
        let mut reader = Reader::new(&payload);

        // Act
        let result = decode_io_element(&mut reader);

        // Assert
        assert!(matches!(result, Err(RecordDecodeError::UnexpectedEof(_))));
    }

    #[test]
    fn counts_variable_io_in_total() {
        // Arrange
        let payload = hex::decode("018100000000000000000000000101810001AA").unwrap();
        let mut reader = Reader::new(&payload);

        // Act
        let result = decode_io_element(&mut reader);

        // Assert
        assert!(matches!(
            result,
            Err(RecordDecodeError::IoCountMismatch {
                declared: 0,
                actual: 1,
            })
        ));
    }
}
