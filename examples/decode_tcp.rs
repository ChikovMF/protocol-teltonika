mod common;

use std::{
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    thread,
};

use common::print_records;
use protocol_teltonika::TcpDecoder;

fn main() -> io::Result<()> {
    let address = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:5000".into());
    let listener = TcpListener::bind(address)?;
    println!("TCP listening on {}", listener.local_addr()?);

    loop {
        let (stream, peer) = listener.accept()?;
        thread::spawn(move || {
            if let Err(error) = handle_connection(stream, peer) {
                eprintln!("TCP connection to {peer} failed: {error}");
            }
        });
    }
}

fn handle_connection(mut stream: TcpStream, peer: SocketAddr) -> io::Result<()> {
    let mut decoder = TcpDecoder::new();
    let mut buffer = [0; 4096];

    loop {
        let size = stream.read(&mut buffer)?;
        if size == 0 {
            return Ok(());
        }

        decoder.push(&buffer[..size]);
        loop {
            let message = match decoder.next_message() {
                Ok(Some(message)) => message,
                Ok(None) => break,
                Err(error) => {
                    eprintln!("Invalid TCP message from {peer}: {error}");
                    continue;
                }
            };

            if let Some(packet) = &message.packet {
                print_records(packet);
            }
            stream.write_all(message.response())?;
        }
    }
}
