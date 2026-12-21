use std::{
    env, io, mem::size_of, os::windows::ffi::OsStrExt, path::Path, ptr::null_mut, sync::OnceLock,
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, HWND},
        System::Registry::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

pub const CALLBACK: u32 = WM_APP + 1;
pub const RETRY: usize = 2;
pub const SELECT: u32 = NIN_SELECT;
pub const KEY_SELECT: u32 = NIN_SELECT | 1;

pub fn taskbar_created() -> u32 {
    static MESSAGE: OnceLock<u32> = OnceLock::new();
    *MESSAGE.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

fn data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        ..Default::default()
    }
}

fn label<const N: usize>(text: &str) -> [u16; N] {
    let mut buffer = [0; N];
    for (out, ch) in buffer[..N - 1].iter_mut().zip(text.encode_utf16()) {
        *out = ch;
    }
    buffer
}

pub unsafe fn install(hwnd: HWND) -> bool {
    let mut icon = NOTIFYICONDATAW {
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP,
        uCallbackMessage: CALLBACK,
        hIcon: GetClassLongPtrW(hwnd, GCLP_HICON) as HICON,
        szTip: label("Lumoz"),
        ..data(hwnd)
    };
    if Shell_NotifyIconW(NIM_ADD, &icon) == 0 && Shell_NotifyIconW(NIM_MODIFY, &icon) == 0 {
        // Explorer may still be starting at sign-in.
        SetTimer(hwnd, RETRY, 3000, None);
        return false;
    }
    KillTimer(hwnd, RETRY);
    icon.Anonymous.uVersion = NOTIFYICON_VERSION_4;
    Shell_NotifyIconW(NIM_SETVERSION, &icon);
    true
}

pub unsafe fn remove(hwnd: HWND) {
    KillTimer(hwnd, RETRY);
    Shell_NotifyIconW(NIM_DELETE, &data(hwnd));
}

pub unsafe fn warn(hwnd: HWND, title: &str, message: &str) -> bool {
    let info = NOTIFYICONDATAW {
        uFlags: NIF_INFO,
        szInfoTitle: label(title),
        szInfo: label(message),
        dwInfoFlags: NIIF_WARNING | NIIF_NOSOUND,
        ..data(hwnd)
    };
    Shell_NotifyIconW(NIM_MODIFY, &info) != 0
}

const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: *const u16 = w!("Lumoz");

fn launch_command(path: &Path) -> Vec<u16> {
    std::iter::once(b'"' as u16)
        .chain(path.as_os_str().encode_wide())
        .chain("\" --tray\0".encode_utf16())
        .collect()
}

// Use the actual per-user entry as the source of truth. Leave a conflicting entry alone.
pub fn starts_with_windows() -> io::Result<bool> {
    let expected = launch_command(&env::current_exe()?);
    let mut value = vec![0u16; expected.len()];
    let mut size = (value.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            RRF_RT_REG_SZ,
            null_mut(),
            value.as_mut_ptr().cast(),
            &mut size,
        )
    };
    match status {
        ERROR_FILE_NOT_FOUND => Ok(false),
        ERROR_SUCCESS if value == expected => Ok(true),
        ERROR_SUCCESS => Err(io::Error::from(io::ErrorKind::AlreadyExists)),
        code => Err(io::Error::from_raw_os_error(code as i32)),
    }
}

pub fn toggle_startup() -> io::Result<()> {
    let status = if starts_with_windows()? {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME) }
    } else {
        let command = launch_command(&env::current_exe()?);
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                NAME,
                REG_SZ,
                command.as_ptr().cast(),
                (command.len() * 2) as u32,
            )
        }
    };
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(status as i32))
    }
}

#[test]
fn quoted_startup_command() {
    let path = Path::new(r"C:\My programs\Свет\Lumoz.exe");
    assert_eq!(
        String::from_utf16(&launch_command(path)).unwrap(),
        "\"C:\\My programs\\Свет\\Lumoz.exe\" --tray\0"
    );
}
