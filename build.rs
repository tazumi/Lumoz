use std::{fs, io};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=devices.properties");
    let config = match fs::read_to_string("devices.properties") {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let mut address = "";
    let mut serial = "";
    for line in config.trim_start_matches('\u{feff}').lines() {
        if let Some((key, value)) = line.split_once('=') {
            match key.trim() {
                "LOTUS_ADDRESS" => address = value.trim(),
                "SKYDIMO_SERIAL" => serial = value.trim(),
                _ => continue,
            }
        }
    }
    assert!(
        address.is_empty()
            || (address.split(':').count() == 6
                && address
                    .split(':')
                    .all(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_hexdigit()))),
        "Expected LOTUS_ADDRESS in XX:XX:XX:XX:XX:XX format"
    );
    assert!(
        serial
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')),
        "Invalid SKYDIMO_SERIAL"
    );
    println!("cargo:rustc-env=LUMOZ_ADDRESS={}", address.replace(':', ""));
    println!("cargo:rustc-env=LUMOZ_SERIAL={serial}");
    Ok(())
}
