use crate::{ble, faces::*, sky, tray};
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
    tray_ready: bool,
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
const HIDE: usize = 5;
const EXIT: usize = 6;
const SHOW: usize = 7;
const STARTUP: usize = 8;
const ALL_ON: usize = 20;
const ALL_OFF: usize = 21;

fn power_indices(on: bool) -> [usize; 2] {
    [
        Button::Lotus(crate::Command::Power(on)),
        Button::Sky(sky::Action::Power(on)),
    ]
    .map(|action| ZONES.iter().position(|zone| zone.4 == action).unwrap())
}

unsafe fn reveal(hwnd: HWND) {
    if IsIconic(hwnd) != 0 {
        ShowWindow(hwnd, SW_RESTORE);
    }
    keep_on_screen(hwnd);
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
}

fn fit_widget(saved: Option<POINT>, area: RECT, width: i32, height: i32) -> POINT {
    let right = (area.right - width).max(area.left);
    let bottom = (area.bottom - height).max(area.top);
    let position = saved.unwrap_or(POINT {
        x: right - 24,
        y: bottom - 24,
    });
    POINT {
        x: position.x.clamp(area.left, right),
        y: position.y.clamp(area.top, bottom),
    }
}

unsafe fn widget_position(saved: Option<RECT>, width: i32, height: i32) -> Option<POINT> {
    let saved_monitor = saved
        .as_ref()
        .map(|bounds| MonitorFromRect(bounds, MONITOR_DEFAULTTONULL))
        .filter(|monitor| !monitor.is_null());
    let monitor = saved_monitor
        .unwrap_or_else(|| MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY));
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(monitor, &mut info) == 0 {
        return None;
    }
    let position = saved_monitor.and(saved).map(|bounds| POINT {
        x: bounds.left,
        y: bounds.top,
    });
    Some(fit_widget(position, info.rcWork, width, height))
}

unsafe fn keep_on_screen(hwnd: HWND) {
    let mut bounds = RECT::default();
    if IsIconic(hwnd) != 0 || GetWindowRect(hwnd, &mut bounds) == 0 {
        return;
    }
    let width = bounds.right - bounds.left;
    let height = bounds.bottom - bounds.top;
    if let Some(position) = widget_position(Some(bounds), width, height) {
        if position.x != bounds.left || position.y != bounds.top {
            SetWindowPos(
                hwnd,
                null_mut(),
                position.x,
                position.y,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
            );
        }
    }
}

unsafe fn hide(hwnd: HWND) {
    if STATE.get().tray_ready {
        save(hwnd, STATE.get());
        ShowWindow(hwnd, SW_HIDE);
    }
}

unsafe fn build_menu(s: State, from_tray: bool, visible: bool, startup: Option<bool>) -> HMENU {
    let m = CreatePopupMenu();
    if m.is_null() {
        return m;
    }
    let busy = s.sending.iter().any(Option::is_some);
    let flag = if busy { MF_GRAYED } else { MF_STRING };
    AppendMenuW(m, flag, ALL_ON, w!("All lights on"));
    AppendMenuW(m, flag, ALL_OFF, w!("All lights off"));
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    if !from_tray {
        let styles = CreatePopupMenu();
        for (i, name) in NAMES.iter().enumerate() {
            AppendMenuW(
                styles,
                if i == s.style { MF_CHECKED } else { MF_STRING },
                i + 1,
                wide(&format!("{name}\t{}", i + 1)).as_ptr(),
            );
        }
        AppendMenuW(m, MF_POPUP, styles as usize, w!("Widget style"));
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
        AppendMenuW(m, MF_POPUP, controls as usize, w!("Color button"));
        AppendMenuW(m, MF_SEPARATOR, 0, null());
    }
    if !visible {
        AppendMenuW(m, MF_STRING, SHOW, w!("Show widget"));
    } else {
        let flag = if s.tray_ready { MF_STRING } else { MF_GRAYED };
        AppendMenuW(m, flag, HIDE, w!("Hide widget\tEsc"));
    }
    let checked = match startup {
        Some(true) => MF_CHECKED,
        Some(false) => MF_STRING,
        None => MF_GRAYED,
    };
    AppendMenuW(m, checked, STARTUP, w!("Start with Windows"));
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    AppendMenuW(m, MF_STRING, EXIT, w!("Exit"));
    m
}

unsafe fn menu(hwnd: HWND, from_tray: bool, at: Option<POINT>) {
    let visible = IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0;
    let m = build_menu(
        STATE.get(),
        from_tray,
        visible,
        tray::starts_with_windows().ok(),
    );
    if m.is_null() {
        return;
    }
    let p = at.unwrap_or_else(|| {
        let mut point = POINT::default();
        GetCursorPos(&mut point);
        point
    });
    SetForegroundWindow(hwnd);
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
    PostMessageW(hwnd, WM_NULL, 0, 0);
    if choice > 0 && IsWindow(hwnd) != 0 {
        menu_action(hwnd, choice as usize);
    }
}

unsafe fn menu_action(hwnd: HWND, choice: usize) {
    let s = STATE.get();
    match choice {
        1..=4 => select(hwnd, choice - 1, s.control),
        10..=13 => select(hwnd, s.style, choice - 10),
        HIDE => hide(hwnd),
        SHOW => reveal(hwnd),
        ALL_ON | ALL_OFF if s.sending.iter().all(Option::is_none) => {
            for index in power_indices(choice == ALL_ON) {
                execute(hwnd, index);
            }
        }
        STARTUP => {
            if tray::toggle_startup().is_err() {
                MessageBoxW(
                    hwnd,
                    w!("Could not change Start with Windows."),
                    w!("Lumoz"),
                    MB_ICONWARNING,
                );
            }
        }
        EXIT => {
            DestroyWindow(hwnd);
        }
        _ => {}
    }
}

unsafe fn install_tray(hwnd: HWND) -> bool {
    let ready = tray::install(hwnd);
    let mut s = STATE.get();
    s.tray_ready = ready;
    STATE.set(s);
    ready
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
        WM_CONTEXTMENU => menu(hwnd, false, None),
        tray::CALLBACK => {
            if IsWindowEnabled(hwnd) == 0 {
                return 0;
            }
            match lp as u16 as u32 {
                tray::SELECT | tray::KEY_SELECT => reveal(hwnd),
                WM_CONTEXTMENU => {
                    let point = POINT {
                        x: wp as i16 as i32,
                        y: (wp >> 16) as i16 as i32,
                    };
                    menu(
                        hwnd,
                        true,
                        (point.x != -1 || point.y != -1).then_some(point),
                    );
                }
                // Older shells send mouse events without a version-4 icon ID.
                WM_LBUTTONUP if lp >> 16 == 0 => reveal(hwnd),
                WM_RBUTTONUP if lp >> 16 == 0 => menu(hwnd, true, None),
                _ => {}
            }
        }
        WM_CLOSE if s.tray_ready => hide(hwnd),
        WM_SYSCOMMAND if wp as u32 & 0xfff0 == SC_MINIMIZE => hide(hwnd),
        WM_DISPLAYCHANGE => keep_on_screen(hwnd),
        WM_SETTINGCHANGE if wp as u32 == SPI_SETWORKAREA => keep_on_screen(hwnd),
        WM_TIMER if wp == tray::RETRY => {
            install_tray(hwnd);
        }
        _ if msg != 0 && msg == tray::taskbar_created() => {
            install_tray(hwnd);
        }
        WM_KEYDOWN => {
            let count = keys(s.open).len();
            match wp as u16 {
                49..=52 => select(hwnd, wp - 49, s.control),
                VK_ESCAPE if s.open => toggle_palette(hwnd, s),
                VK_ESCAPE => hide(hwnd),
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
                let (title, message) = if lp == 1 {
                    (
                        "SkyDIMO unavailable",
                        "Check the USB cable and open SkyDIMO, then try again.",
                    )
                } else {
                    (
                        "Lotus unavailable",
                        "Check Bluetooth, close Lotus LampX and try again.",
                    )
                };
                if IsWindowVisible(hwnd) != 0 || !tray::warn(hwnd, title, message) {
                    MessageBoxW(
                        hwnd,
                        wide(message).as_ptr(),
                        wide(title).as_ptr(),
                        MB_ICONWARNING,
                    );
                }
            }
        }
        WM_TIMER if wp == 1 => {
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
            tray::remove(hwnd);
            save(hwnd, s);
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

pub fn show(start_hidden: bool) {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        let instance = GetModuleHandleW(null());
        let class = w!("LumozGlass");
        let existing = FindWindowW(class, null());
        if !existing.is_null() {
            if !start_hidden {
                reveal(existing);
            }
            return;
        }
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            hIcon: LoadIconW(instance, 1usize as *const u16),
            lpszClassName: class,
            hCursor: LoadCursorW(null_mut(), IDC_HAND),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }
        let dpi = GetDpiForSystem() as i32;
        let (width, height) = (320 * dpi / 96, 148 * dpi / 96);
        let mut style = 0;
        let mut saved = None;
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
            saved = Some(RECT {
                left: a,
                top: b,
                right: a.saturating_add(width),
                bottom: b.saturating_add(height),
            });
        }
        let position = widget_position(saved, width, height).unwrap_or_default();
        STATE.set(State {
            style,
            control,
            rgb: sky::saved_color().unwrap_or(0xff1a1a),
            width,
            height,
            ..State::default()
        });
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW,
            class,
            w!("Lumoz"),
            WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
            position.x,
            position.y,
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
        if !install_tray(hwnd) || !start_hidden {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
#[test]
fn widget_position_fits_the_monitor_work_area() {
    let area = RECT {
        left: -1024,
        top: -768,
        right: 0,
        bottom: -40,
    };
    let fallback = fit_widget(None, area, 320, 148);
    assert_eq!((fallback.x, fallback.y), (-344, -212));
    let saved = POINT { x: -850, y: -640 };
    let restored = fit_widget(Some(saved), area, 320, 148);
    assert_eq!((restored.x, restored.y), (saved.x, saved.y));
    let partly_offscreen = POINT { x: -30, y: -780 };
    let fitted = fit_widget(Some(partly_offscreen), area, 320, 148);
    assert_eq!((fitted.x, fitted.y), (-320, -768));
}
#[test]
fn tray_actions_and_busy_state() {
    unsafe {
        for visible in [false, true] {
            for enabled in [false, true] {
                let mut s = State::default();
                if visible {
                    s.sending[1] = Some(8);
                }
                let m = build_menu(s, true, visible, Some(enabled));
                assert!(!m.is_null());
                assert_eq!(GetMenuItemCount(m), 7);
                for (position, id) in [
                    (0, ALL_ON),
                    (1, ALL_OFF),
                    (3, if visible { HIDE } else { SHOW }),
                    (4, STARTUP),
                    (6, EXIT),
                ] {
                    assert_eq!(GetMenuItemID(m, position), id as u32);
                }
                assert_eq!(
                    GetMenuState(m, STARTUP as u32, MF_BYCOMMAND) & MF_CHECKED != 0,
                    enabled
                );
                for id in [ALL_ON, ALL_OFF] {
                    assert_eq!(
                        GetMenuState(m, id as u32, MF_BYCOMMAND) & MF_GRAYED != 0,
                        s.sending[1].is_some()
                    );
                }
                DestroyMenu(m);
            }
        }
    }
}
#[test]
fn all_lights_targets_both_rows_in_either_view() {
    for on in [true, false] {
        let [lotus, sky] = power_indices(on);
        for open in [true, false] {
            assert_eq!(
                keys(open)[lotus].4,
                Button::Lotus(crate::Command::Power(on))
            );
            assert_eq!(keys(open)[sky].4, Button::Sky(sky::Action::Power(on)));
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
