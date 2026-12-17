use protocol_teltonika::AvlPacket;

pub fn print_records(packet: &AvlPacket) {
    for record in &packet.records {
        let gps = &record.gps_element;
        println!(
            "{} | {} | lat {:.7}°, lon {:.7}° | {} km/h | {} m | heading {}° | {} satellites",
            packet.imei,
            record.timestamp,
            gps.latitude,
            gps.longitude,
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
