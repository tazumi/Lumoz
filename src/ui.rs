use crate::{ble, faces::*, sky};
use std::{
    cell::Cell,
    fs,
    mem::size_of,
    path::PathBuf,
    ptr::{null, null_mut},
    thread,
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{Controls::Dialogs::*, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

#[derive(Default, Copy, Clone)]
struct State {
    style: usize,
    control: usize,
    rgb: u32,
    pending_rgb: Option<u32>,
    open: bool,
    focus: Option<usize>,
    sending: [Option<usize>; 2],
    ok: Option<usize>,
    width: i32,
    height: i32,
}
thread_local! {static STATE:Cell<State>=Cell::new(State::default());}
fn settings() -> PathBuf {
    let mut path = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default());
    path.push("Lumoz");
    path.push("widget.txt");
    path
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn hit(open: bool, x: i32, y: i32) -> Option<usize> {
    keys(open)
        .iter()
        .position(|&(a, b, w, h, _)| x >= a && x < a + w && y >= b && y < b + h)
}
// Keep the translucent rounded rim, including at fractional Windows display scales.
unsafe fn paint(hwnd: HWND, s: State) {
    let (width, height) = (s.width, s.height);
    let mut info = BITMAPINFO::default();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = width;
    info.bmiHeader.biHeight = -height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    let dc = CreateCompatibleDC(null_mut());
    let mut pixels = null_mut();
    let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
    if bitmap.is_null() {
        DeleteDC(dc);
        return;
    }
    let old = SelectObject(dc, bitmap);
    let buf = std::slice::from_raw_parts_mut(pixels as *mut u8, (width * height * 4) as usize);
    let src = ART[s.style];
    for y in 0..height {
        let busy = s.sending[usize::from(y >= height / 2)];
        let highlighted = busy
            .or(s.ok)
            .or(s.focus)
            .and_then(|i| keys(s.open).get(i).copied());
        for x in 0..width {
            let at = ((y * width + x) * 4) as usize;
            let pixel = &mut buf[at..at + 4];
            pixel.copy_from_slice(&sample(
                src,
                (x * 960 / width) as usize,
                (y * 444 / height) as usize,
                s.control,
                s.open,
                s.rgb,
            ));
            if let Some((a, b, w, h, _)) = highlighted {
                let dx = x * 320 / width - a;
                let dy = y * 148 / height - b;
                if dx >= 0 && dx < w && dy >= 0 && dy < h {
                    let r = if h <= 34 { h / 2 - 2 } else { 8 };
                    let ax = (dx - w / 2).abs() - (w / 2 - r - 2);
                    let ay = (dy - h / 2).abs() - (h / 2 - r - 2);
                    let dist = ax.max(0).pow(2) + ay.max(0).pow(2);
                    if dist < r * r && dist >= (r - 2).pow(2) {
                        pixel.copy_from_slice(if busy.is_none() && s.ok.is_some() {
                            &[180, 255, 86, 255]
                        } else {
                            &[95, 198, 255, 255]
                        });
                    } else if busy.is_some() && dist < r * r {
                        for v in &mut pixel[0..3] {
                            *v = (*v as u16 * 3 / 4) as u8;
                        }
                    }
                }
            }
        }
    }
    let blend = BLENDFUNCTION {
        BlendOp: 0,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: 1,
    };
    UpdateLayeredWindow(
        hwnd,
        null_mut(),
        null(),
        &SIZE {
            cx: width,
            cy: height,
        },
        dc,
        &POINT::default(),
        0,
        &blend,
        ULW_ALPHA,
    );
    SelectObject(dc, old);
    DeleteObject(bitmap);
    DeleteDC(dc);
}
unsafe fn save(hwnd: HWND, s: State) {
    let mut rect = RECT::default();
    if GetWindowRect(hwnd, &mut rect) != 0 && IsIconic(hwnd) == 0 {
        let path = settings();
        let _ = fs::create_dir_all(path.parent().unwrap());
        let _ = fs::write(
            path,
            format!("{} {} {} {}", s.style, rect.left, rect.top, s.control),
        );
    }
}
unsafe fn select(hwnd: HWND, style: usize, control: usize) {
    let s = STATE.get();
    let s = State {
        style,
        control,
        open: false,
        focus: None,
        ok: None,
        ..s
    };
    STATE.set(s);
    paint(hwnd, s);
    save(hwnd, s);
}
unsafe fn choose_color(hwnd: HWND) -> Option<u32> {
    let mut palette = [
        0xff1a1au32,
        0xff8822,
        0xffd8a8,
        0xfff2dc,
        0xffffff,
        0xadebff,
        0x487bff,
        0x2929ff,
        0x00ffbb,
        0x06ce81,
        0xaafa44,
        0xffee00,
        0xf255b9,
        0xac49fc,
        0x8056ff,
        0x5d00ff,
    ]
    .map(|rgb| rgb.swap_bytes() >> 8);
    let mut cc = CHOOSECOLORW {
        lStructSize: size_of::<CHOOSECOLORW>() as u32,
        hwndOwner: hwnd,
        rgbResult: sky::saved_color().unwrap_or(0xff1a1a).swap_bytes() >> 8,
        lpCustColors: palette.as_mut_ptr(),
        Flags: CC_RGBINIT | CC_FULLOPEN | CC_ANYCOLOR,
        ..Default::default()
    };
    (ChooseColorW(&mut cc) != 0).then(|| cc.rgbResult.swap_bytes() >> 8)
}
unsafe fn toggle_palette(hwnd: HWND, mut s: State) {
    s.open = !s.open;
    s.ok = None;
    s.focus = s.focus.map(|_| if s.open { 10 } else { 14 });
    STATE.set(s);
    paint(hwnd, s);
}
unsafe fn execute(hwnd: HWND, mut index: usize) {
    let mut s = STATE.get();
    let mut action = keys(s.open)[index].4;
    let row = action.row();
    if s.sending[row].is_some() {
        return;
    }
    if action == Button::Palette {
        toggle_palette(hwnd, s);
        return;
    }
    if action == Button::More {
        let Some(rgb) = choose_color(hwnd) else {
            return;
        };
        action = Button::Sky(sky::Action::Color(rgb));
        s = STATE.get();
    }
    if let Button::Sky(sky::Action::Color(rgb)) = action {
        s.pending_rgb = Some(rgb);
        index = 14;
    }
    if s.open {
        s.open = false;
        s.focus = s.focus.map(|_| index);
    }
    s.sending[row] = Some(index);
    s.ok = None;
    STATE.set(s);
    paint(hwnd, s);
    let window = hwnd as usize;
    thread::spawn(move || {
        let ok = match action {
            Button::Lotus(cmd) => ble::send(Some(cmd.packet())).is_ok(),
            Button::Sky(cmd) => sky::send(cmd).is_ok(),
            Button::Palette | Button::More => false,
        };
        PostMessageW(window as HWND, WM_APP, ok as usize, row as isize);
    });
}
unsafe fn menu(hwnd: HWND, s: State) {
    let m = CreatePopupMenu();
    for (i, name) in NAMES.iter().enumerate() {
        AppendMenuW(
            m,
            if i == s.style { MF_CHECKED } else { MF_STRING },
            i + 1,
            wide(&format!("{name}\t{}", i + 1)).as_ptr(),
        );
    }
    let controls = CreatePopupMenu();
    for (i, name) in CONTROLS.iter().enumerate() {
        AppendMenuW(
            controls,
            if i == s.control {
                MF_CHECKED
            } else {
                MF_STRING
            },
            10 + i,
            wide(name).as_ptr(),
        );
    }
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    AppendMenuW(m, MF_POPUP, controls as usize, w!("Color button"));
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    AppendMenuW(m, MF_STRING, 5, w!("Minimize"));
    AppendMenuW(m, MF_STRING, 6, w!("Close\tEsc"));
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    let choice = TrackPopupMenu(
        m,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        p.x,
        p.y,
        0,
        hwnd,
        null(),
    );
    DestroyMenu(m);
    match choice {
        1..=4 => select(hwnd, choice as usize - 1, s.control),
        10..=13 => select(hwnd, s.style, choice as usize - 10),
        5 => {
            ShowWindow(hwnd, SW_MINIMIZE);
        }
        6 => {
            DestroyWindow(hwnd);
        }
        _ => {}
    }
}
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    let mut s = STATE.get();
    match msg {
        WM_LBUTTONDOWN => {
            let x = (lp as i16 as i32) * 320 / s.width;
            let y = ((lp >> 16) as i16 as i32) * 148 / s.height;
            if let Some(i) = hit(s.open, x, y) {
                s.focus = None;
                STATE.set(s);
                execute(hwnd, i);
            } else if s.open {
                toggle_palette(hwnd, s);
            } else {
                SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
            }
        }
        WM_CONTEXTMENU => menu(hwnd, s),
        WM_KEYDOWN => {
            let count = keys(s.open).len();
            match wp as u16 {
                49..=52 => select(hwnd, wp - 49, s.control),
                VK_ESCAPE if s.open => toggle_palette(hwnd, s),
                VK_ESCAPE => {
                    DestroyWindow(hwnd);
                }
                VK_RETURN | VK_SPACE => {
                    if let Some(i) = s.focus {
                        execute(hwnd, i);
                    }
                }
                VK_TAB | VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => {
                    let back = matches!(wp as u16, VK_LEFT | VK_UP)
                        || (wp as u16 == VK_TAB && GetKeyState(VK_SHIFT as i32) < 0);
                    s.focus = Some(if back {
                        (s.focus.unwrap_or(0) + count - 1) % count
                    } else {
                        (s.focus.unwrap_or(count - 1) + 1) % count
                    });
                    s.ok = None;
                    STATE.set(s);
                    paint(hwnd, s);
                }
                _ => {}
            }
        }
        WM_APP => {
            let Some(slot) = s.sending.get_mut(lp as usize) else {
                return 0;
            };
            let previous = slot.take();
            if lp == 1 {
                if let Some(rgb) = s.pending_rgb.take() {
                    if wp != 0 {
                        s.rgb = rgb;
                    }
                }
            }
            if wp != 0 {
                s.ok = previous;
                SetTimer(hwnd, 1, 650, None);
            }
            STATE.set(s);
            paint(hwnd, s);
            if wp == 0 {
                MessageBoxW(
                    hwnd,
                    if lp == 1 {
                        w!("Check the USB cable and open SkyDIMO, then try again.")
                    } else {
                        w!("Check Bluetooth, close Lotus LampX and try again.")
                    },
                    if lp == 1 {
                        w!("SkyDIMO unavailable")
                    } else {
                        w!("Lotus unavailable")
                    },
                    MB_ICONWARNING,
                );
            }
        }
        WM_TIMER => {
            KillTimer(hwnd, 1);
            s.ok = None;
            STATE.set(s);
            paint(hwnd, s);
        }
        WM_SETFOCUS => {
            if let Some(rgb) = sky::saved_color() {
                if s.rgb != rgb {
                    s.rgb = rgb;
                    STATE.set(s);
                    paint(hwnd, s);
                }
            }
        }
        WM_EXITSIZEMOVE => save(hwnd, s),
        WM_DESTROY => {
            save(hwnd, s);
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

pub fn show() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        let instance = GetModuleHandleW(null());
        let class = w!("LumozGlass");
        let existing = FindWindowW(class, null());
        if !existing.is_null() {
            ShowWindow(existing, SW_RESTORE);
            SetForegroundWindow(existing);
            return;
        }
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            lpszClassName: class,
            hCursor: LoadCursorW(null_mut(), IDC_HAND),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }
        let dpi = GetDpiForSystem() as i32;
        let (width, height) = (320 * dpi / 96, 148 * dpi / 96);
        let mut area = RECT::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut area as *mut RECT).cast(), 0);
        let mut x = area.right - width - 24;
        let mut y = area.bottom - height - 24;
        let mut style = 0;
        let raw = fs::read_to_string(settings()).unwrap_or_default();
        let values: Vec<_> = raw
            .split_whitespace()
            .filter_map(|s| s.parse::<i32>().ok())
            .collect();
        let control = values
            .get(3)
            .copied()
            .filter(|n| (0..4).contains(n))
            .unwrap_or_default() as usize;
        if let [v, a, b, ..] = values[..] {
            if (0..4).contains(&v) {
                style = v as usize;
            }
            if !MonitorFromPoint(POINT { x: a, y: b }, MONITOR_DEFAULTTONULL).is_null() {
                x = a;
                y = b;
            }
        }
        STATE.set(State {
            style,
            control,
            rgb: sky::saved_color().unwrap_or(0xff1a1a),
            width,
            height,
            ..State::default()
        });
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_APPWINDOW,
            class,
            w!("Lumoz"),
            WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
            x,
            y,
            width,
            height,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            return;
        }
        paint(hwnd, STATE.get());
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
#[test]
fn geometry() {
    for art in ART {
        assert_eq!(art.len(), ART_SIZE);
        for control in 0..4 {
            assert_ne!(
                sample(art, 420, 273, control, true, 0),
                sample(art, 420, 273, control, false, 0)
            );
        }
        let blue = sample(art, 309, 261, 0, false, 0x0000ff);
        assert!(blue[0] > blue[2]);
    }
    for open in [true, false] {
        for (i, &(x, y, w, h, button)) in keys(open).iter().enumerate() {
            assert_eq!(button.row(), usize::from(y >= 74));
            for px in x..x + w {
                for py in y..y + h {
                    assert_eq!(hit(open, px, py), Some(i));
                }
            }
        }
    }
    assert_eq!(hit(false, 104, 87), Some(14));
    assert_eq!(hit(true, 290, 119), Some(21));
    assert_eq!(hit(false, 52, 21), None);
}
