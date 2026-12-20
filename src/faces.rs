use crate::{sky, Command};
pub const NAMES: [&str; 4] = ["Tide", "Honey", "Mint", "Pearl"];
pub const CONTROLS: [&str; 4] = ["Dot", "Swatches", "Spectrum", "Chevron"];
pub const COLORS: [u32; 11] = [
    0xff1a1a, 0xff8822, 0xffd8a8, 0xfff2dc, 0xffffff, 0xadebff, 0x00ce81, 0x00e3de, 0x337dff,
    0x904bff, 0xff579d,
];
pub static ART: [&[u8; ART_SIZE]; 4] = [
    include_bytes!("../art/tide.bgra"),
    include_bytes!("../art/honey.bgra"),
    include_bytes!("../art/mint.bgra"),
    include_bytes!("../art/pearl.bgra"),
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    Lotus(Command),
    Sky(sky::Action),
    Palette,
    More,
}
use Button::*;

impl Button {
    pub fn row(self) -> usize {
        if matches!(self, Lotus(_)) {
            0
        } else {
            1
        }
    }
}
pub type Zone = (i32, i32, i32, i32, Button);
pub const ZONES: [Zone; 15] = [
    (13, 33, 51, 34, Lotus(Command::Power(true))),
    (64, 33, 52, 34, Lotus(Command::Power(false))),
    (125, 12, 37, 54, Lotus(Command::Brightness(10))),
    (162, 12, 35, 54, Lotus(Command::Brightness(25))),
    (197, 12, 35, 54, Lotus(Command::Brightness(50))),
    (232, 12, 35, 54, Lotus(Command::Brightness(75))),
    (267, 12, 39, 54, Lotus(Command::Brightness(100))),
    (13, 100, 51, 34, Sky(sky::Action::Power(true))),
    (64, 100, 52, 34, Sky(sky::Action::Power(false))),
    (125, 78, 37, 54, Sky(sky::Action::Brightness(10))),
    (162, 78, 35, 54, Sky(sky::Action::Brightness(25))),
    (197, 78, 35, 54, Sky(sky::Action::Brightness(50))),
    (232, 78, 35, 54, Sky(sky::Action::Brightness(75))),
    (267, 78, 39, 54, Sky(sky::Action::Brightness(100))),
    (90, 74, 29, 26, Palette),
];
const fn open_zones() -> [Zone; 22] {
    let mut keys = [ZONES[14]; 22];
    let mut i = 0;
    while i < 9 {
        keys[i] = ZONES[i];
        i += 1;
    }
    // Key 9 is the palette toggle. Keys 10..21 replace the SkyDIMO brightness controls.
    i = 0;
    while i < 12 {
        let button = if i == 11 {
            More
        } else {
            Sky(sky::Action::Color(COLORS[i]))
        };
        keys[10 + i] = (
            125 + 30 * (i as i32 % 6),
            77 + 28 * (i as i32 / 6),
            30,
            28,
            button,
        );
        i += 1;
    }
    keys
}
pub const OPEN: [Zone; 22] = open_zones();
pub fn keys(open: bool) -> &'static [Zone] {
    if open {
        &OPEN
    } else {
        &ZONES
    }
}

// Glass.java writes the base image, five small color controls, then the open palette.
const BASE: usize = 960 * 444 * 4;
const ICON: usize = 31 * 24 * 9 * 4;
pub const ART_SIZE: usize = BASE + 5 * ICON + 184 * 59 * 9 * 4;
pub fn sample(src: &[u8], x: usize, y: usize, control: usize, open: bool, rgb: u32) -> [u8; 4] {
    let mut p = (y * 960 + x) * 4;
    if (267..360).contains(&x) && (225..297).contains(&y) {
        p = BASE + control * ICON + ((y - 225) * 93 + x - 267) * 4;
        if control == 0 {
            let mut out = [0u8; 4];
            for k in 0..3 {
                let low = src[p + k] as u32;
                let high = src[p + 4 * ICON + k] as u32;
                let weight = (rgb >> (8 * k)) & 255;
                out[k] = ((low * (255 - weight) + high * weight + 127) / 255) as u8;
            }
            out[3] = src[p + 3];
            return out;
        }
    } else if open && (372..924).contains(&x) && (228..405).contains(&y) {
        p = BASE + 5 * ICON + ((y - 228) * 552 + x - 372) * 4;
    }
    src[p..p + 4].try_into().unwrap()
}
