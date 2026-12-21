use protocol_teltonika::{DecodeError, UdpDecoder};

const ONE_RECORD_MESSAGE: &str = concat!(
    "003D", // Packet length excluding this field.
    "CAFE0105000F",
    "333532303933303836343033363535", // IMEI as ASCII digits.
    "08",
    "01", // First record count.
    "0000016B4F815B300100000000000000000000000000000103021503010101425DBC0000",
    "01", // Second record count.
);

#[test]
fn reject_invalid_imei() {
    // Arrange
    let mut payload = hex::decode(ONE_RECORD_MESSAGE).unwrap();
    let imei = &mut payload[8..23];
    imei.copy_from_slice(b"not-a-real-imei");

    // Act
    let result = UdpDecoder::decode(&payload);

    // Assert
    let error = result.unwrap_err();
    assert!(
        matches!(error, DecodeError::InvalidMessage { .. }),
        "{error:?}"
    );
}

#[test]
fn reject_unsupported_codec() {
    // Arrange
    let payload = hex::decode(concat!(
        "003DCAFE0105000F333532303933303836343033363535",
        "FF", // Unsupported codec ID.
        "010000016B4F815B30",
        "010000000000000000000000000000000103021503010101425DBC000001",
    ))
    .unwrap();

    // Act
    let result = UdpDecoder::decode(&payload);

    // Assert
    assert!(
        matches!(result, Err(DecodeError::UnsupportedCodec { codec: 0xFF })),
        "{result:?}",
    );
}

#[test]
fn reject_invalid_packet_length() {
    // Arrange
    let mut payload = hex::decode(ONE_RECORD_MESSAGE).unwrap();
    let declared_length = 0x003E_u16; // One byte longer than the packet body.
    payload[..2].copy_from_slice(&declared_length.to_be_bytes());

    // Act
    let result = UdpDecoder::decode(&payload);

    // Assert
    let error = result.unwrap_err();
    assert!(
        matches!(error, DecodeError::InvalidMessage { .. }),
        "{error:?}"
    );
}

#[test]
fn reject_record_count_mismatch() {
    // Arrange
    let mut payload = hex::decode(ONE_RECORD_MESSAGE).unwrap();
    *payload.last_mut().unwrap() = 0x02; // Second record count.

    // Act
    let result = UdpDecoder::decode(&payload);

    // Assert
    let error = result.unwrap_err();
    assert!(
        matches!(error, DecodeError::InvalidMessage { .. }),
        "{error:?}"
    );
}

#[test]
fn reject_trailing_bytes() {
    // Arrange
    let mut payload = hex::decode(ONE_RECORD_MESSAGE).unwrap();
    payload.push(0x01); // Extra byte after the second record count.
    let declared_length = 0x003E_u16; // Includes the extra byte.
    payload[..2].copy_from_slice(&declared_length.to_be_bytes());

    // Act
    let result = UdpDecoder::decode(&payload);

    // Assert
    let error = result.unwrap_err();
    assert!(
        matches!(error, DecodeError::InvalidMessage { .. }),
        "{error:?}"
    );
}
