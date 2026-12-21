#![windows_subsystem = "windows"]
mod ble;
mod faces;
mod sky;
mod tray;
mod ui;
use std::{env, process::exit};
#[derive(Clone, Copy, PartialEq, Debug)]
enum Command {
    Power(bool),
    Brightness(u8),
    Warmth(u8),
}
impl Command {
    fn packet(self) -> [u8; 9] {
        let body = match self {
            Self::Power(on) => [7, 4, if on { 255 } else { 0 }, 0, on as u8],
            Self::Brightness(n) => [4, 1, n, 5, 255],
            Self::Warmth(n) => [7, 5, 2, n, 100 - n],
        };
        let mut bytes = [126, 0, 0, 0, 0, 0, 2, 1, 239];
        bytes[1..6].copy_from_slice(&body);
        bytes
    }
}
fn parse(args: &[String]) -> Result<Option<Command>, ()> {
    match args {
        [arg] if arg == "probe" => Ok(None),
        [arg] if arg == "on" || arg == "off" => Ok(Some(Command::Power(arg == "on"))),
        [arg, v] => {
            let n = v.parse::<u8>().map_err(|_| ())?;
            match arg.as_str() {
                "brightness" if (1..=100).contains(&n) => Ok(Some(Command::Brightness(n))),
                "warmth" if n <= 100 => Ok(Some(Command::Warmth(n))),
                _ => Err(()),
            }
        }
        _ => Err(()),
    }
}
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() || args == ["--tray"] {
        ui::show(!args.is_empty());
        return;
    }
    if args[0].eq_ignore_ascii_case("sky") || args[0].eq_ignore_ascii_case("skydimo") {
        let Some(action) = sky::parse(&args[1..]) else {
            eprintln!("Lumoz sky [on|off|brightness 1..100|color RRGGBB|probe]");
            exit(2)
        };
        match sky::send(action) {
            Ok(status) => println!("{status}"),
            Err(error) => {
                eprintln!("{error}");
                exit(1)
            }
        }
        return;
    }
    let Ok(command) = parse(&args) else {
        eprintln!("Lumoz [on|off|brightness 1..100|warmth 0..100|probe]");
        exit(2)
    };
    if let Err(e) = ble::send(command.map(Command::packet)) {
        eprintln!("{e}");
        exit(1)
    }
    if let Some(cmd) = command {
        println!("GATT OK {cmd:?}");
    }
}
#[test]
fn trace() {
    assert_eq!(
        Command::Power(true).packet(),
        [126, 7, 4, 255, 0, 1, 2, 1, 239]
    );
    assert_eq!(
        Command::Power(false).packet(),
        [126, 7, 4, 0, 0, 0, 2, 1, 239]
    );
    assert_eq!(
        Command::Brightness(92).packet(),
        [126, 4, 1, 92, 5, 255, 2, 1, 239]
    );
    assert_eq!(
        Command::Warmth(75).packet(),
        [126, 7, 5, 2, 75, 25, 2, 1, 239]
    );
    for args in [["brightness", "0"], ["warmth", "101"], ["brightness", "-1"]] {
        assert!(parse(&args.map(String::from)).is_err());
    }
}
