//! The few things every window of the app needs.

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::ODS_FLAGS;
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForSystem};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

pub fn instance() -> HINSTANCE {
    unsafe { GetModuleHandleW(None) }.unwrap_or_default().into()
}

pub fn register(class: PCWSTR, procedure: WNDPROC, style: WNDCLASS_STYLES) {
    unsafe {
        RegisterClassW(&WNDCLASSW {
            style,
            lpfnWndProc: procedure,
            hInstance: instance(),
            hIcon: LoadIconW(Some(instance()), PCWSTR(1 as _)).unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: class,
            ..Default::default()
        })
    };
}

/// A window of a fixed size in the middle of the screen, with a title bar that matches its content.
pub fn open_dialog(class: PCWSTR, title: &str, width: i32, height: i32, is_dark: bool) -> Option<HWND> {
    const STYLE: WINDOW_STYLE = WINDOW_STYLE(WS_CAPTION.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0 | WS_CLIPCHILDREN.0);
    let dpi = unsafe { GetDpiForSystem() };
    let (width, height) = outer_size(width, height, STYLE, dpi);
    unsafe {
        let mut area = RECT::default();
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some((&raw mut area).cast()), Default::default());
        let (x, y) = ((area.left + area.right - width) / 2, (area.top + area.bottom - height) / 2);
        let window = CreateWindowExW(Default::default(), class, &HSTRING::from(title), STYLE, x, y, width, height, None, None, Some(instance()), None).ok()?;
        let is_dark = is_dark as i32;
        let _ = DwmSetWindowAttribute(window, DWMWA_USE_IMMERSIVE_DARK_MODE, (&raw const is_dark).cast(), 4);
        let _ = ShowWindow(window, SW_SHOW);
        let _ = SetForegroundWindow(window);
        Some(window)
    }
}

/// The size of a whole window whose content has this size at 96 DPI.
pub fn outer_size(width: i32, height: i32, style: WINDOW_STYLE, dpi: u32) -> (i32, i32) {
    let mut area = crate::gfx::rect(0, 0, crate::gfx::scale(width, dpi), crate::gfx::scale(height, dpi));
    let _ = unsafe { AdjustWindowRectExForDpi(&mut area, style, false, Default::default(), dpi) };
    (area.right - area.left, area.bottom - area.top)
}

pub fn round_corners(window: HWND) {
    let round = DWMWCP_ROUND;
    let _ = unsafe { DwmSetWindowAttribute(window, DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const round).cast(), 4) };
}

/// Whether a control that is being drawn is in this state.
pub fn has(state: ODS_FLAGS, flag: ODS_FLAGS) -> bool {
    state.0 & flag.0 != 0
}

pub fn low(value: isize) -> i32 {
    value as i16 as i32
}

pub fn high(value: isize) -> i32 {
    (value >> 16) as i16 as i32
}

pub fn point(value: LPARAM) -> POINT {
    POINT { x: low(value.0), y: high(value.0) }
}

pub fn open(target: &str) {
    unsafe { windows::Win32::UI::Shell::ShellExecuteW(None, w!("open"), &HSTRING::from(target), None, None, SW_SHOWNORMAL) };
}
