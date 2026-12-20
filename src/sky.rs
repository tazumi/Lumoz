use serde_json::{json, Value};
use std::{
    error::Error,
    io,
    net::{Ipv4Addr, TcpStream},
    os::windows::process::CommandExt,
    process::{Command, Stdio},
    ptr::null_mut,
    thread,
    time::{Duration, Instant},
};
use tungstenite::{client, Message, WebSocket};
use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_INSUFFICIENT_BUFFER},
    NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, TCP_TABLE_OWNER_PID_LISTENER,
    },
    System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, CREATE_NO_WINDOW,
        PROCESS_QUERY_LIMITED_INFORMATION,
    },
};

const CORE: &str = r"C:\Program Files\Skydimo\skydimo-core.exe";
const SERIAL: &str = env!("LUMOZ_SERIAL");
type Result<T> = std::result::Result<T, Box<dyn Error>>;
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Power(bool),
    Brightness(u8),
    Color(u32),
    Probe,
}
pub fn parse(args: &[String]) -> Option<Action> {
    match args {
        [cmd] if cmd == "on" || cmd == "off" => Some(Action::Power(cmd == "on")),
        [cmd] if cmd == "probe" => Some(Action::Probe),
        [cmd, v] if cmd == "brightness" => v
            .parse::<u8>()
            .ok()
            .filter(|n| (1..=100).contains(n))
            .map(Action::Brightness),
        [cmd, v] if cmd == "color" => {
            let hex = v.strip_prefix('#').unwrap_or(v);
            (hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
                .then(|| Action::Color(u32::from_str_radix(hex, 16).unwrap()))
        }
        _ => None,
    }
}

// Core has a fixed single-instance socket and a separate dynamic WebSocket.
// Only use a loopback listener owned by the installed vendor executable.
fn is_core(pid: u32) -> bool {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return false;
        }
        let mut path = [0u16; 512];
        let mut len = path.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len);
        CloseHandle(process);
        ok != 0 && String::from_utf16_lossy(&path[..len as usize]).eq_ignore_ascii_case(CORE)
    }
}
fn port() -> Result<Option<u16>> {
    let mut bytes = 0;
    let mut table = Vec::<u32>::new();
    loop {
        let p = if table.is_empty() {
            null_mut()
        } else {
            table.as_mut_ptr().cast()
        };
        let code =
            unsafe { GetExtendedTcpTable(p, &mut bytes, 0, 2, TCP_TABLE_OWNER_PID_LISTENER, 0) };
        if code == 0 {
            break;
        }
        if code != ERROR_INSUFFICIENT_BUFFER || bytes > 16_000_000 {
            return Err(io::Error::from_raw_os_error(code as i32).into());
        }
        table.resize(bytes.div_ceil(4) as usize, 0);
    }
    let count = table[0] as usize;
    if count * size_of::<MIB_TCPROW_OWNER_PID>() > (table.len() - 1) * 4 {
        return Err("Invalid listener table".into());
    }
    // MIB_TCPTABLE_OWNER_PID starts with a DWORD count, followed by DWORD-aligned rows.
    let rows = unsafe {
        std::slice::from_raw_parts(table.as_ptr().add(1).cast::<MIB_TCPROW_OWNER_PID>(), count)
    };
    let local = |r: &&MIB_TCPROW_OWNER_PID| r.dwLocalAddr.to_ne_bytes() == [127, 0, 0, 1];
    let number = |r: &MIB_TCPROW_OWNER_PID| u16::from_be(r.dwLocalPort as u16);
    let Some(owner) = rows.iter().filter(local).find(|r| number(r) == 38967) else {
        return Ok(None);
    };
    if !is_core(owner.dwOwningPid) {
        return Err("SkyDIMO control socket is unavailable".into());
    }
    Ok(rows
        .iter()
        .filter(local)
        .find(|r| r.dwOwningPid == owner.dwOwningPid && number(r) != 38967)
        .map(number))
}

struct Rpc {
    ws: WebSocket<TcpStream>,
    next: u64,
}
impl Rpc {
    fn open() -> Result<Self> {
        let mut endpoint = port()?;
        if endpoint.is_none() {
            Command::new(CORE)
                .arg("--simple")
                .current_dir(r"C:\Program Files\Skydimo")
                .creation_flags(CREATE_NO_WINDOW)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?;
            for _ in 0..50 {
                thread::sleep(Duration::from_millis(150));
                endpoint = port()?;
                if endpoint.is_some() {
                    break;
                }
            }
        }
        let port = endpoint.ok_or("SkyDIMO did not start")?;
        let socket = TcpStream::connect_timeout(
            &(Ipv4Addr::LOCALHOST, port).into(),
            Duration::from_secs(2),
        )?;
        socket.set_read_timeout(Some(Duration::from_secs(3)))?;
        socket.set_write_timeout(Some(Duration::from_secs(3)))?;
        let (ws, _) = client(format!("ws://127.0.0.1:{port}/"), socket)?;
        Ok(Self { ws, next: 0 })
    }
    fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        self.next += 1;
        let request = json!({"jsonrpc":"2.0","method":method,"params":params,"id":self.next});
        self.ws.send(Message::text(request.to_string()))?;
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(5) {
            let Message::Text(text) = self.ws.read()? else {
                continue;
            };
            let reply: Value = serde_json::from_str(&text)?;
            if reply["id"] != self.next {
                continue;
            }
            if let Some(err) = reply.get("error") {
                return Err(format!("{method}: {err}").into());
            }
            return reply
                .get("result")
                .cloned()
                .ok_or_else(|| "Missing RPC result".into());
        }
        Err("No response from SkyDIMO".into())
    }
    fn device(&mut self) -> Result<Value> {
        for _ in 0..24 {
            let devices = self.call("get_devices", json!({}))?;
            if let Some(d) = target(&devices) {
                return Ok(d.clone());
            }
            thread::sleep(Duration::from_millis(200));
        }
        Err("SkyDIMO SK0134 not found. Check the USB cable.".into())
    }
}
impl Drop for Rpc {
    fn drop(&mut self) {
        let _ = self.ws.close(None);
    }
}
fn target(devices: &Value) -> Option<&Value> {
    devices.as_array()?.iter().find(|d| {
        d["serial_id"] == SERIAL
            && d["manufacturer"] == "Skydimo"
            && d["disabled"] != true
            && d["outputs"][0]["id"] == "out1"
            && d["port"].is_string()
    })
}

pub fn saved_color() -> Option<u32> {
    let path = std::path::PathBuf::from(std::env::var_os("APPDATA")?)
        .join("com.skydimo.desktop/devices")
        .join(format!("Skydimo-Skydimo_SK0134-{SERIAL}.json"));
    let config: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    let hex = config["effects"]["outputs"][0]["params"]["SingleColor"]["color"].as_str()?;
    u32::from_str_radix(hex.trim_start_matches('#'), 16).ok()
}
pub fn send(action: Action) -> Result<String> {
    if SERIAL.is_empty() {
        return Err("Set SKYDIMO_SERIAL in devices.properties and rebuild.".into());
    }
    let mut rpc = Rpc::open()?;
    let device = rpc.device()?;
    let port = &device["port"];
    let mut args = json!({"port":port,"outputId":"out1"});
    let out = &device["outputs"][0];
    match action {
        Action::Probe => {}
        Action::Power(on) => {
            args["off"] = json!(!on);
            rpc.call("set_scope_power", args)?;
            if on && device["power"]["effective_is_off"] == true {
                let fresh = rpc.device()?;
                if fresh["power"]["effective_is_off"] == true {
                    rpc.call("set_scope_power", json!({"port":port,"off":false}))?;
                }
            }
        }
        Action::Brightness(n) => {
            args["brightness"] = json!(n);
            rpc.call("set_scope_brightness", args)?;
        }
        Action::Color(rgb) => {
            if out["mode"]["selected_effect_id"] != "SingleColor" {
                let mut mode = args.clone();
                mode["effectId"] = json!("SingleColor");
                rpc.call("set_scope_effect", mode)?;
            }
            args["params"] = json!({"color":format!("#{rgb:06x}")});
            rpc.call("update_scope_effect_params", args)?;
        }
    }
    let device = if action == Action::Probe {
        device
    } else {
        rpc.device()?
    };
    let out = &device["outputs"][0];
    let off = &out["power"]["effective_is_off"];
    let level = &out["brightness"]["effective_value"];
    let color = &out["mode"]["effective_params"]["color"];
    let applied = match action {
        Action::Probe => true,
        Action::Power(on) => *off != on && off.is_boolean(),
        Action::Brightness(n) => *level == n,
        Action::Color(rgb) => color
            .as_str()
            .is_some_and(|s| s.eq_ignore_ascii_case(&format!("#{rgb:06x}"))),
    };
    if !applied {
        return Err("SkyDIMO did not confirm the requested setting".into());
    }
    Ok(format!(
        "SkyDIMO {} off={off} brightness={level} effect={} color={color}",
        device["port"], out["mode"]["effective_effect_id"]
    ))
}
#[test]
fn filter_and_parse() {
    assert_eq!(
        parse(&["color".into(), "#FF1a1a".into()]),
        Some(Action::Color(0xff1a1a))
    );
    assert_eq!(parse(&["color".into(), "#FFF".into()]), None);
    assert_eq!(parse(&["brightness".into(), "101".into()]), None);
    let mut d = json!([{"serial_id":"other","manufacturer":"Skydimo","port":"COM7","outputs":[{"id":"out1"}]}]);
    assert!(target(&d).is_none());
    d[0]["serial_id"] = json!(SERIAL);
    d[0]["port"] = json!("COM9");
    assert_eq!(target(&d).unwrap()["port"], "COM9");
}
