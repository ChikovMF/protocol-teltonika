use chrono::DateTime;
use protocol_teltonika::{Codec, Priority};

#[test]
fn decode_tcp_single_record_all_io_sizes() {
    // Arrange
    let payload = hex::decode(
        "000000000000003608010000016B40D8EA30010000000000000000000000000000000105021503010101425E0F01F10000601A014E0000000000000000010000C7CF",
    ).unwrap();

    // Act
    let result = protocol_teltonika::decode_tcp(&payload);

    // Assert
    let packet = result.unwrap();
    assert_eq!(packet.codec, Codec::Codec8);
    assert_eq!(packet.records.len(), 1);

    let record = packet.records.first().unwrap();
    assert_eq!(
        record.timestamp,
        DateTime::from_timestamp_millis(0x0000016B40D8EA30).unwrap()
    ); // GMT: Monday, June 10, 2019, 10:04:46 AM
    assert_eq!(record.priority, Priority::High);

    let gps_element = &record.gps_element;
    assert_eq!(gps_element.latitude, 0);
    assert_eq!(gps_element.longitude, 0);
    assert_eq!(gps_element.altitude, 0);
    assert_eq!(gps_element.angle, 0);
    assert_eq!(gps_element.satellites, 0);
    assert_eq!(gps_element.speed, 0);

    let io_element = &record.io_element;
    assert_eq!(io_element.event_io_id, 1);
    assert_eq!(io_element.entries.len(), 5);
    assert!(io_element.contains_entry(21, vec![03].as_ref()));
    assert!(io_element.contains_entry(1, vec![01].as_ref()));
    assert!(io_element.contains_entry(66, vec![0x5E, 0x0F].as_ref()));
    assert!(io_element.contains_entry(241, vec![0x00, 0x00, 0x60, 0x1A].as_ref()));
    assert!(io_element.contains_entry(
        78,
        vec![0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00].as_ref()
    ));
}

#[test]
fn decode_tcp_single_record_partial_io_sizes() {
    // let bytes = "000000000000002808010000016B40D9AD80010000000000000000000000000000000103021503010101425E100000010000F22A".as_bytes();
}

#[test]
fn decode_tcp_multiple_records() {
    // let bytes = "000000000000004308020000016B40D57B480100000000000000000000000000000001010101000000000000016B40D5C198010000000000000000000000000000000101010101000000020000252C".as_bytes();
}

#[test]
fn decode_udp_single_record() {}
