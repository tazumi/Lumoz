use std::{env, fs, io, path::PathBuf, process::Command};

fn embed_icon() -> io::Result<()> {
    println!("cargo:rerun-if-changed=design/Lumoz.rc");
    println!("cargo:rerun-if-changed=design/Lumoz.ico");
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("Lumoz.res");
    // Outside a developer shell, look for the resource compiler in the Windows SDK.
    let sdk = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join("Windows Kits/10/bin");
    let compiler = fs::read_dir(sdk)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path().join("x64/rc.exe"))
        .filter(|file| file.is_file())
        .max()
        .unwrap_or_else(|| PathBuf::from("rc.exe"));
    let status = Command::new(compiler)
        .args(["/nologo", "/fo"])
        .arg(&output)
        .arg("design/Lumoz.rc")
        .status()?;
    if !status.success() {
        return Err(io::Error::other("Could not compile the Lumoz icon"));
    }
    println!("cargo:rustc-link-arg-bins={}", output.display());
    Ok(())
}

fn main() -> io::Result<()> {
    embed_icon()?;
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
