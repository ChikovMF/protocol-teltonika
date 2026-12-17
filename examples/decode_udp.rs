mod common;

use std::{
    io,
    net::{SocketAddr, UdpSocket},
};

use common::print_records;
use protocol_teltonika::UdpDecoder;

fn main() -> io::Result<()> {
    let socket = create_udp_socket()?;

    let mut buffer = vec![0; 65_535];
    loop {
        let (size, peer) = socket.recv_from(&mut buffer)?;
        handle_packet(&socket, peer, &buffer[..size]);
    }
}

fn create_udp_socket() -> io::Result<UdpSocket> {
    let address = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:5000".into());
    let socket = UdpSocket::bind(address)?;
    println!("UDP listening on {}", socket.local_addr()?);

    Ok(socket)
}

fn handle_packet(socket: &UdpSocket, peer: SocketAddr, bytes: &[u8]) {
    let message = match UdpDecoder::decode(bytes) {
        Ok(message) => message,
        Err(error) => {
            eprintln!("Invalid UDP packet from {peer}: {error}");
            return;
        }
    };

    print_records(&message.packet);

    if let Err(error) = socket.send_to(message.response(), peer) {
        eprintln!("UDP response to {peer} failed: {error}");
    }
}
