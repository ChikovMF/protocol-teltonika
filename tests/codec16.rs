mod common;

use common::create_tcp_decoder;
use protocol_teltonika::{Codec, GenerationType, Priority, UdpDecoder};

#[test]
fn decode_tcp() {
    // Arrange
    let payload = hex::decode(concat!(
        "000000000000005F10020000016BDBC7833000000000000000000000000000000000000B050402",
        "00010000030002000B00270042563A00000000016BDBC78718",
        "00000000000000000000000000000000000B05040200010000030002000B00260042563A00000200005FB3",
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
    assert_eq!(packet.codec, Codec::Codec16);
    assert_eq!(message.response(), [0x00, 0x00, 0x00, 0x02]);
    assert_eq!(packet.records.len(), 2);

    for (record, (timestamp, iccid)) in packet
        .records
        .iter()
        .zip([(0x0000_016B_DBC7_8330, 0x27), (0x0000_016B_DBC7_8718, 0x26)])
    {
        assert_eq!(record.timestamp.timestamp_millis(), timestamp);
        assert_eq!(record.priority, Priority::Low);

        let gps_element = &record.gps_element;
        assert_eq!(gps_element.longitude.get_degrees(), 0.0);
        assert_eq!(gps_element.latitude.get_degrees(), 0.0);
        assert_eq!(gps_element.altitude.get_meters(), 0);
        assert_eq!(gps_element.angle, 0);
        assert_eq!(gps_element.satellites, 0);
        assert_eq!(gps_element.speed, 0);

        let io_element = &record.io_element;
        assert_eq!(io_element.event_io_id, 11);
        assert_eq!(io_element.generation_type, Some(GenerationType::OnChange));
        assert_eq!(io_element.entries.len(), 4);
        assert!(io_element.contains_entry(1, &[0x00]));
        assert!(io_element.contains_entry(3, &[0x00]));
        assert!(io_element.contains_entry(11, &[0x00, iccid]));
        assert!(io_element.contains_entry(66, &[0x56, 0x3A]));
    }
}

#[test]
fn decode_udp() {
    // Arrange
    let payload = hex::decode(concat!(
        "0048CAFE0101000F33353230393430383532333135393210010000015117E40FE8",
        "0000000000000000000000000000000000EF05050400010000030000B40000EF01",
        "010042111A000001",
    ))
    .unwrap();

    // Act
    let result = UdpDecoder::decode(&payload);

    // Assert
    let message = result.unwrap();
    let packet = &message.packet;
    assert_eq!(packet.codec, Codec::Codec16);
    assert_eq!(message.packet_id, 0xCAFE);
    assert_eq!(message.avl_packet_id, 0x01);
    assert_eq!(packet.imei.as_str(), "352094085231592");
    assert_eq!(
        message.response(),
        [0x00, 0x05, 0xCA, 0xFE, 0x01, 0x01, 0x01]
    );
    assert_eq!(packet.records.len(), 1);

    let record = packet.records.first().unwrap();
    assert_eq!(record.timestamp.timestamp_millis(), 0x0000_0151_17E4_0FE8);
    assert_eq!(record.priority, Priority::Low);

    let io_element = &record.io_element;
    assert_eq!(io_element.event_io_id, 239);
    assert_eq!(io_element.generation_type, Some(GenerationType::OnChange));
    assert_eq!(io_element.entries.len(), 5);
    assert!(io_element.contains_entry(1, &[0x00]));
    assert!(io_element.contains_entry(3, &[0x00]));
    assert!(io_element.contains_entry(180, &[0x00]));
    assert!(io_element.contains_entry(239, &[0x01]));
    assert!(io_element.contains_entry(66, &[0x11, 0x1A]));
}
