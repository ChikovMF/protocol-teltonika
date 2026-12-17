use protocol_teltonika::TcpDecoder;

pub fn create_tcp_decoder(payload: &[u8]) -> TcpDecoder {
    let imei_message = hex::decode("000F333532303933303836343033363535").unwrap();
    let mut decoder = TcpDecoder::new();
    decoder.push(&imei_message);
    decoder.push(payload);

    let result = decoder.next_message();
    let Ok(Some(message)) = result else {
        panic!("Ожидалось подтверждение IMEI, получено {result:?}");
    };
    assert_eq!(message.response(), [0x01]);
    decoder
}
