mod common;

use common::create_tcp_decoder;
use protocol_teltonika::{DecodeError, TcpDecoder};

const ONE_RECORD_MESSAGE: &str = concat!(
    "000000000000002808",
    "01", // First record count.
    "0000016B40D9AD80010000000000000000000000000000000103021503010101425E100000",
    "01",       // Second record count.
    "0000F22A", // CRC-16.
);
const TWO_RECORD_MESSAGE: &str = concat!(
    "000000000000004308",
    "02", // First record count.
    "0000016B40D57B48010000000000000000000000000000000101010100000000",
    "0000016B40D5C198010000000000000000000000000000000101010101000000",
    "02",       // Second record count.
    "0000252C", // CRC-16.
);
const INVALID_CRC_MESSAGE: &str = concat!(
    "000000000000002808010000016B40D9AD800100000000000000000000000000000001",
    "03021503010101425E10000001",
    "0000F22B", // Incorrect CRC-16 (expected 0000F22A).
);

#[test]
fn decode_fragmented_tcp_message() {
    // Arrange
    let payload = hex::decode(ONE_RECORD_MESSAGE).unwrap();
    let mut decoder = create_tcp_decoder(&[]);
    let (first, last) = payload.split_at(payload.len() - 2); // Split inside the CRC field.
    decoder.push(first);
    assert!(decoder.next_message().unwrap().is_none());
    decoder.push(last);

    // Act
    let result = decoder.next_message();

    // Assert
    let message = result.unwrap().expect("expected a TCP message");
    assert_eq!(message.response(), [0x00, 0x00, 0x00, 0x01]);
}

#[test]
fn decode_multiple_tcp_messages() {
    // Arrange
    let first_payload = hex::decode(ONE_RECORD_MESSAGE).unwrap();
    let second_payload = hex::decode(TWO_RECORD_MESSAGE).unwrap();
    let payload = [first_payload, second_payload].concat();
    let mut decoder = create_tcp_decoder(&payload);

    // Act
    let messages = std::array::from_fn(|_| decoder.next_message());

    // Assert
    let [Ok(Some(first)), Ok(Some(second)), Ok(None)] = messages else {
        panic!("Expected two TCP messages, got {messages:?}");
    };
    assert_eq!(first.response(), [0x00, 0x00, 0x00, 0x01]);
    assert_eq!(second.response(), [0x00, 0x00, 0x00, 0x02]);
}

#[test]
fn decode_fragmented_imei() {
    // Arrange
    let payload = concat!(
        "\x00\x0F", // IMEI length in bytes.
        "352093086403655",
    )
    .as_bytes();
    let mut decoder = TcpDecoder::new();
    let (first, last) = payload.split_at(9);
    decoder.push(first);
    assert!(decoder.next_message().unwrap().is_none());
    decoder.push(last);

    // Act
    let result = decoder.next_message();

    // Assert
    let message = result.unwrap().expect("expected an IMEI acknowledgment");
    assert_eq!(message.response(), [0x01]);
    assert_eq!(decoder.imei().unwrap().as_str(), "352093086403655");
}

#[test]
fn reject_invalid_imei() {
    // Arrange
    let payload = concat!(
        "\x00\x0F", // IMEI length in bytes.
        "not-a-real-imei",
    )
    .as_bytes();
    let mut decoder = TcpDecoder::new();
    decoder.push(payload);

    // Act
    let result = decoder.next_message();

    // Assert
    let error = result.unwrap_err();
    assert!(
        matches!(error, DecodeError::InvalidMessage { .. }),
        "{error:?}"
    );
}

#[test]
fn reject_invalid_crc() {
    // Arrange
    let payload = hex::decode(INVALID_CRC_MESSAGE).unwrap();
    let mut decoder = create_tcp_decoder(&payload);

    // Act
    let result = decoder.next_message();

    // Assert
    let error = result.unwrap_err();
    assert!(
        matches!(error, DecodeError::InvalidMessage { .. }),
        "{error:?}"
    );
}

#[test]
fn reject_invalid_preamble() {
    // Arrange
    let mut payload = hex::decode(ONE_RECORD_MESSAGE).unwrap();
    payload[0] = 0x01; // First preamble byte.
    let mut decoder = create_tcp_decoder(&payload);

    // Act
    let result = decoder.next_message();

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
        "0000000000000028",
        "FF", // Unsupported codec ID.
        "010000016B40D9AD800100000000000000000000000000000001",
        "03021503010101425E100000010000E129",
    ))
    .unwrap();
    let mut decoder = create_tcp_decoder(&payload);

    // Act
    let result = decoder.next_message();

    // Assert
    assert!(
        matches!(result, Err(DecodeError::UnsupportedCodec { codec: 0xFF })),
        "{result:?}",
    );
}

#[test]
fn reject_invalid_packet_length() {
    // Arrange
    let payload = hex::decode(concat!(
        "00000000",
        "00000002", // Data field length. Two bytes leave no room for the second count.
        "08",       // Codec 8.
        "01",       // First record count.
        "000000C6", // CRC-16.
    ))
    .unwrap();
    let mut decoder = create_tcp_decoder(&payload);

    // Act
    let result = decoder.next_message();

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
    let payload = hex::decode(concat!(
        "000000000000002808",
        "01", // First record count.
        "0000016B40D9AD80010000000000000000000000000000000103021503010101425E100000",
        "02", // Second record count.
        "0000F36A",
    ))
    .unwrap();
    let mut decoder = create_tcp_decoder(&payload);

    // Act
    let result = decoder.next_message();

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
    let payload = hex::decode(concat!(
        "00000000",
        "00000029", // Data field length including the extra byte.
        "08010000016B40D9AD80010000000000000000000000000000000103021503010101425E100000",
        "01", // Second record count.
        "01", // Extra byte.
        "00001FB2",
    ))
    .unwrap();
    let mut decoder = create_tcp_decoder(&payload);

    // Act
    let result = decoder.next_message();

    // Assert
    let error = result.unwrap_err();
    assert!(
        matches!(error, DecodeError::InvalidMessage { .. }),
        "{error:?}"
    );
}

#[test]
fn decode_valid_message_after_error() {
    // Arrange
    let invalid_payload = hex::decode(INVALID_CRC_MESSAGE).unwrap();
    let valid_payload = hex::decode(TWO_RECORD_MESSAGE).unwrap();
    let payload = [invalid_payload, valid_payload].concat();
    let mut decoder = create_tcp_decoder(&payload);
    decoder.next_message().unwrap_err();

    // Act
    let result = decoder.next_message();

    // Assert
    let message = result.unwrap().expect("expected a TCP message");
    assert_eq!(message.response(), [0x00, 0x00, 0x00, 0x02]);
}
