use chrono::{DateTime, Utc};

use crate::{
    Altitude, GpsElement, Latitude, Longitude,
    error::RecordDecodeError,
    packet::{AvlRecord, GenerationType, IoElement, IoEntry, Priority},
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
    let generation_type = GenerationType::from_code(reader.read_u8()?)
        .map_err(RecordDecodeError::InvalidGenerationType)?;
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
            generation_type: Some(GenerationType::Periodical),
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
    fn decodes_generation_type_codes() {
        for (code, expected) in [
            (0, GenerationType::OnExit),
            (1, GenerationType::OnEntrance),
            (2, GenerationType::OnBoth),
            (3, GenerationType::Reserved),
            (4, GenerationType::Hysteresis),
            (5, GenerationType::OnChange),
            (6, GenerationType::Eventual),
            (7, GenerationType::Periodical),
        ] {
            let payload = [0, 0, code, 0, 0, 0, 0, 0];
            let io_element = decode_io_element(&mut Reader::new(&payload)).unwrap();

            assert_eq!(io_element.generation_type, Some(expected), "code {code}");
        }
    }

    #[test]
    fn rejects_undocumented_generation_type_codes() {
        for code in 8..=u8::MAX {
            let payload = [0, 0, code, 0, 0, 0, 0, 0];
            let result = decode_io_element(&mut Reader::new(&payload));

            assert!(matches!(
                result,
                Err(RecordDecodeError::InvalidGenerationType(error)) if error.value == code
            ));
        }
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
