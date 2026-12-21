# protocol-teltonika

A Rust library for decoding Teltonika AVL packets received over TCP or UDP.
It provides access to the device IMEI, timestamps, GPS coordinates, speed, and IO values.

## Supported codecs

- Codec 8
- Codec 8 Extended
- Codec 16

## Usage examples

[TCP example](examples/decode_tcp.rs) · [UDP example](examples/decode_udp.rs)

## References

The implementation is based on the official [Teltonika AVL protocol specification](https://wiki.teltonika-gps.com/view/Codec).
