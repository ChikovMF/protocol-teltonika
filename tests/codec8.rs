mod common;

use common::create_tcp_decoder;
use protocol_teltonika::{Codec, Priority, UdpDecoder};

#[test]
fn decode_udp_single_record_partial_io_sizes() {
    // Arrange
    let payload = hex::decode(concat!(
        "003DCAFE0105000F33353230393330383634303336353508010000016B4F815B30",
        "010000000000000000000000000000000103021503010101425DBC000001",
    ))
    .unwrap();

    // Act
    let result = UdpDecoder::decode(&payload);

    // Assert
    let message = result.unwrap();
    let packet = &message.packet;
    assert_eq!(packet.codec, Codec::Codec8);
    assert_eq!(message.packet_id, 0xCAFE);
    assert_eq!(message.avl_packet_id, 0x05);
    assert_eq!(packet.imei.as_str(), "352093086403655");
    assert_eq!(
        message.response(),
        [0x00, 0x05, 0xCA, 0xFE, 0x01, 0x05, 0x01]
    );
    assert_eq!(packet.records.len(), 1);

    let record = packet.records.first().unwrap();
    assert_eq!(record.timestamp.timestamp_millis(), 0x0000_016B_4F81_5B30);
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
    assert_eq!(io_element.entries.len(), 3);
    assert!(io_element.contains_entry(21, &[0x03]));
    assert!(io_element.contains_entry(1, &[0x01]));
    assert!(io_element.contains_entry(66, &[0x5D, 0xBC]));
}

#[test]
fn decode_tcp_single_record_all_io_sizes() {
    // Arrange
    let payload = hex::decode(
        "000000000000003608010000016B40D8EA30010000000000000000000000000000000105021503010101425E0F01F10000601A014E0000000000000000010000C7CF",
    ).unwrap();

    let mut decoder = create_tcp_decoder(&payload);

    // Act
    let result = decoder.next_message();

    // Assert
    let Ok(Some(message)) = result else {
        panic!("Ожидалось TCP-сообщение, получено {result:?}");
    };
    let packet = message.packet.as_ref().expect("ожидался AVL-пакет");
    assert_eq!(packet.codec, Codec::Codec8);
    assert_eq!(packet.records.len(), 1);

    let record = packet.records.first().unwrap();
    assert_eq!(
        packet.records[0].timestamp.timestamp_millis(),
        0x0000_016B_40D8_EA30
    ); // GMT: Monday, June 10, 2019, 10:04:46 AM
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
    assert!(io_element.contains_entry(21, &vec![03]));
    assert!(io_element.contains_entry(1, &vec![01]));
    assert!(io_element.contains_entry(66, &vec![0x5E, 0x0F]));
    assert!(io_element.contains_entry(241, &vec![0x00, 0x00, 0x60, 0x1A]));
    assert!(io_element.contains_entry(78, &vec![0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]));
}

#[test]
fn decode_tcp_single_record_partial_io_sizes() {
    // Arrange
    let payload = hex::decode(
        "000000000000002808010000016B40D9AD80010000000000000000000000000000000103021503010101425E100000010000F22A",
    ).unwrap();

    let mut decoder = create_tcp_decoder(&payload);

    // Act
    let result = decoder.next_message();

    // Assert
    let Ok(Some(message)) = result else {
        panic!("Ожидалось TCP-сообщение, получено {result:?}");
    };
    let packet = message.packet.as_ref().expect("ожидался AVL-пакет");
    assert_eq!(packet.codec, Codec::Codec8);
    assert_eq!(packet.records.len(), 1);

    let record = packet.records.first().unwrap();
    assert_eq!(
        packet.records[0].timestamp.timestamp_millis(),
        0x0000_016B_40D9_AD80
    ); // GMT: Monday, June 10, 2019, 10:05:36 AM
    assert_eq!(record.priority, Priority::High);

    let io_element = &record.io_element;
    assert_eq!(io_element.event_io_id, 1);
    assert_eq!(io_element.entries.len(), 3);
    assert!(io_element.contains_entry(21, &vec![03]));
    assert!(io_element.contains_entry(1, &vec![01]));
    assert!(io_element.contains_entry(66, &vec![0x5E, 0x10]));
}

#[test]
fn decode_tcp_multiple_records() {
    // Arrange
    let payload = hex::decode(
        "000000000000004308020000016B40D57B480100000000000000000000000000000001010101000000000000016B40D5C198010000000000000000000000000000000101010101000000020000252C",
    ).unwrap();

    let mut decoder = create_tcp_decoder(&payload);

    // Act
    let result = decoder.next_message();

    // Assert
    let Ok(Some(message)) = result else {
        panic!("Ожидалось TCP-сообщение, получено {result:?}");
    };
    let packet = message.packet.as_ref().expect("ожидался AVL-пакет");
    assert_eq!(packet.codec, Codec::Codec8);
    assert_eq!(packet.records.len(), 2);

    assert_eq!(
        packet.records[0].timestamp.timestamp_millis(),
        0x0000_016B_40D5_7B48
    ); // GMT: Monday, June 10, 2019 10:01:01 AM
    assert_eq!(
        packet.records[1].timestamp.timestamp_millis(),
        0x0000_016B_40D5_C198
    ); // GMT: Monday, June 10, 2019 10:01:19 AM

    let first_io = &packet.records[0].io_element;
    assert_eq!(first_io.entries.len(), 1);
    assert!(first_io.contains_entry(1, &[0x00]));

    let second_io = &packet.records[1].io_element;
    assert_eq!(second_io.entries.len(), 1);
    assert!(second_io.contains_entry(1, &[0x01]));
}
