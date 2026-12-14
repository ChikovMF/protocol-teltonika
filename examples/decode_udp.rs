use std::{
    io,
    net::{SocketAddr, UdpSocket},
};

use protocol_teltonika::{UdpPacket, decode_udp};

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
    let packet = match decode_udp(bytes) {
        Ok(packet) => packet,
        Err(error) => {
            eprintln!("Invalid UDP packet from {peer}: {error}");
            return;
        }
    };

    print_records(&packet);

    if let Err(error) = socket.send_to(&packet.response, peer) {
        eprintln!("UDP response to {peer} failed: {error}");
    }
}

fn print_records(packet: &UdpPacket) {
    for record in &packet.records {
        let gps = &record.gps_element;
        // Teltonika encodes coordinates in units of 10^-7 degrees.
        let latitude = f64::from(gps.latitude) / 10_000_000.0;
        let longitude = f64::from(gps.longitude) / 10_000_000.0;
        println!(
            "{} | {} | lat {:.7}, lon {:.7} | {} km/h | {} m | heading {}° | {} satellites",
            packet.imei,
            record.timestamp,
            latitude,
            longitude,
            gps.speed,
            gps.altitude,
            gps.angle,
            gps.satellites,
        );
        for entry in &record.io_element.entries {
            println!("I/O {}: {}", entry.id, hex::encode(&entry.value));
        }
    }
}
