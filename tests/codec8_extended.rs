mod common;

use common::create_tcp_decoder;
use protocol_teltonika::{Codec, Priority, UdpDecoder};

#[test]
fn decode_tcp_fixed_io() {
    // Arrange
    let payload = hex::decode(concat!(
        "000000000000004A8E010000016B412CEE0001000000000000000000000000000000",
        "00010005000100010100010011001D00010010015E2C880002000B000000003544C87A",
        "000E000000001DD7E06A00000100002994",
    ))
    .unwrap();

    let mut decoder = create_tcp_decoder(&payload);

    // Act
    let result = decoder.next_message();

    // Assert
    let Ok(Some(message)) = result else {
        panic!("Ожидалось TCP-сообщение, получено {result:?}");
    };
    let packet = message.packet.as_ref().expect("ожидался AVL-пакет");
    assert_eq!(packet.codec, Codec::Codec8Extended);
    assert_eq!(message.response(), [0x00, 0x00, 0x00, 0x01]);
    assert_eq!(packet.records.len(), 1);

    let record = packet.records.first().unwrap();
    assert_eq!(record.timestamp.timestamp_millis(), 0x0000_016B_412C_EE00);
    assert_eq!(record.priority, Priority::High);

    let gps_element = &record.gps_element;
    assert_eq!(gps_element.latitude.get_degrees(), 0.0);
    assert_eq!(gps_element.longitude.get_degrees(), 0.0);
    assert_eq!(gps_element.altitude.get_meters(), 0);
    assert_eq!(gps_element.angle, 0);
    assert_eq!(gps_element.satellites, 0);
    assert_eq!(gps_element.speed, 0);

    let io_element = &record.io_element;
    assert_eq!(io_element.event_io_id, 1);
    assert_eq!(io_element.entries.len(), 5);
    assert!(io_element.contains_entry(1, &[0x01]));
    assert!(io_element.contains_entry(17, &[0x00, 0x1D]));
    assert!(io_element.contains_entry(16, &[0x01, 0x5E, 0x2C, 0x88]));
    assert!(io_element.contains_entry(11, &[0x00, 0x00, 0x00, 0x00, 0x35, 0x44, 0xC8, 0x7A]));
    assert!(io_element.contains_entry(14, &[0x00, 0x00, 0x00, 0x00, 0x1D, 0xD7, 0xE0, 0x6A]));
}

#[test]
fn decode_udp_fixed_io() {
    // Arrange
    let payload = hex::decode(concat!(
        "005FCAFE0107000F3335323039333038363430333635358E010000016B4F831C68",
        "0100000000000000000000000000000000010005000100010100010011009D0001",
        "0010015E2C880002000B000000003544C87A000E000000001DD7E06A000001",
    ))
    .unwrap();

    // Act
    let result = UdpDecoder::decode(&payload);

    // Assert
    let message = result.unwrap();
    let packet = &message.packet;
    assert_eq!(packet.codec, Codec::Codec8Extended);
    assert_eq!(message.packet_id, 0xCAFE);
    assert_eq!(message.avl_packet_id, 0x07);
    assert_eq!(packet.imei.as_str(), "352093086403655");
    assert_eq!(
        message.response(),
        [0x00, 0x05, 0xCA, 0xFE, 0x01, 0x07, 0x01]
    );
    assert_eq!(packet.records.len(), 1);

    let record = packet.records.first().unwrap();
    assert_eq!(record.timestamp.timestamp_millis(), 0x0000_016B_4F83_1C68);
    assert_eq!(record.priority, Priority::High);

    let io_element = &record.io_element;
    assert_eq!(io_element.event_io_id, 1);
    assert_eq!(io_element.entries.len(), 5);
    assert!(io_element.contains_entry(1, &[0x01]));
    assert!(io_element.contains_entry(17, &[0x00, 0x9D]));
    assert!(io_element.contains_entry(16, &[0x01, 0x5E, 0x2C, 0x88]));
    assert!(io_element.contains_entry(11, &[0x00, 0x00, 0x00, 0x00, 0x35, 0x44, 0xC8, 0x7A]));
    assert!(io_element.contains_entry(14, &[0x00, 0x00, 0x00, 0x00, 0x1D, 0xD7, 0xE0, 0x6A]));
}

#[test]
fn decode_tcp_variable_io() {
    // Arrange
    let payload = hex::decode(concat!(
        "000000000000005A8E010000016B69B0C951000000000000000000000000000000",
        "0001810001000000000000000000010181002D11216B817F8A274D4FBDB62D33E1842F8DF8014D0",
        "22BBF21A579723675064DC396A7C3520129F61900000000BF0100003E5D",
    ))
    .unwrap();
    let beacon_value = hex::decode(concat!(
        "11216B817F8A274D4FBDB62D33E1842F8DF8014D022BBF",
        "21A579723675064DC396A7C3520129F61900000000BF",
    ))
    .unwrap();

    let mut decoder = create_tcp_decoder(&payload);

    // Act
    let result = decoder.next_message();

    // Assert
    let Ok(Some(message)) = result else {
        panic!("Ожидалось TCP-сообщение, получено {result:?}");
    };
    let packet = message.packet.as_ref().expect("ожидался AVL-пакет");
    assert_eq!(packet.codec, Codec::Codec8Extended);
    assert_eq!(message.response(), [0x00, 0x00, 0x00, 0x01]);
    assert_eq!(packet.records.len(), 1);

    let io_element = &packet.records[0].io_element;
    assert_eq!(io_element.event_io_id, 385);
    assert_eq!(io_element.entries.len(), 1);
    assert!(io_element.contains_entry(385, &beacon_value));
}
