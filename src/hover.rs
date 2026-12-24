//! The panel that appears while the mouse rests on the cat.

use crate::gfx::{Canvas, contains, rect, scale};
use crate::metrics;
use crate::panel::{Palette, Panel, WIDTH};
use crate::settings::TemperatureUnit;
use crate::window;
use std::cell::Cell;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, InvalidateRect, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint};
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

const GAP: i32 = 10;
const TIMER: usize = 1;
const POLL_MILLISECONDS: u32 = 100;
const DELAY: Duration = Duration::from_millis(400);

thread_local! {
    static WINDOW: Cell<HWND> = Cell::new(HWND::default());
    static SHOWN: Cell<Option<(RECT, TemperatureUnit)>> = const { Cell::new(None) };
    static STARTED: Cell<Option<Instant>> = const { Cell::new(None) };
}

pub fn create() {
    let style = WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT;
    window::register(w!("RunCatPanel"), Some(procedure), CS_DROPSHADOW);
    let created = unsafe { CreateWindowExW(style, w!("RunCatPanel"), None, WS_POPUP, 0, 0, 0, 0, None, None, Some(window::instance()), None) };
    if let Ok(created) = created {
        window::round_corners(created);
        WINDOW.set(created);
    }
}

/// The mouse moved over the icon. Windows doesn't say when it leaves, so from here on the panel watches it.
pub fn start() {
    if STARTED.get().is_none() {
        STARTED.set(Some(Instant::now()));
        unsafe { SetTimer(Some(WINDOW.get()), TIMER, POLL_MILLISECONDS, None) };
    }
}

fn watch() {
    let mut cursor = POINT::default();
    let _ = unsafe { GetCursorPos(&mut cursor) };
    match crate::icon_area_and_unit() {
        Some((icon, unit)) if contains(&icon, cursor.x, cursor.y) => {
            let is_due = STARTED.get().is_some_and(|started| started.elapsed() >= DELAY);
            if is_due && SHOWN.get().is_none() && metrics::latest().is_some() {
                SHOWN.set(Some((icon, unit)));
                refresh();
                let _ = unsafe { ShowWindow(WINDOW.get(), SW_SHOWNOACTIVATE) };
            }
        }
        _ => hide(),
    }
}

pub fn hide() {
    SHOWN.set(None);
    STARTED.set(None);
    unsafe {
        let _ = KillTimer(Some(WINDOW.get()), TIMER);
        let _ = ShowWindow(WINDOW.get(), SW_HIDE);
    }
}

pub fn refresh() {
    let (Some((icon, unit)), Some(stats)) = (SHOWN.get(), metrics::latest()) else { return };
    let dpi = unsafe { GetDpiForSystem() };
    let (width, height) = (scale(WIDTH, dpi), Panel::new(&stats, unit).height(dpi));
    let mut monitor = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        let _ = GetMonitorInfoW(MonitorFromPoint(POINT { x: icon.left, y: icon.top }, MONITOR_DEFAULTTONEAREST), &mut monitor);
        let (x, y) = position(icon, monitor.rcWork, width, height, scale(GAP, dpi));
        let _ = SetWindowPos(WINDOW.get(), Some(HWND_TOPMOST), x, y, width, height, SWP_NOACTIVATE);
        let _ = InvalidateRect(Some(WINDOW.get()), None, false);
    }
}

/// Centred on the icon and above it, or below it when the taskbar is at the top.
fn position(icon: RECT, area: RECT, width: i32, height: i32, gap: i32) -> (i32, i32) {
    let x = (icon.left + icon.right - width) / 2;
    let above = icon.top.min(area.bottom) - height - gap;
    let y = if above < area.top { icon.bottom.max(area.top) + gap } else { above };
    (x.min(area.right - width - gap).max(area.left + gap), y)
}

extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_PAINT => {
            let palette = Palette::current();
            let unit = SHOWN.get().map(|(_, unit)| unit).unwrap_or_default();
            Canvas::paint(window, |canvas| {
                let dpi = unsafe { GetDpiForSystem() };
                canvas.fill(rect(0, 0, i16::MAX as i32, i16::MAX as i32), palette.background);
                Panel::new(&metrics::latest().unwrap_or_default(), unit).draw(canvas, scale(WIDTH, dpi), dpi, &palette);
            });
            LRESULT(0)
        }
        WM_TIMER => {
            watch();
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        _ => unsafe { DefWindowProcW(window, message, w, l) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_next_to_the_taskbar() {
        let screen = |top, bottom| RECT { left: 0, top, right: 1920, bottom };
        let icon = |top| rect(1490, top, 40, 60);
        assert_eq!(position(icon(1020), screen(0, 1020), 270, 247, 12), (1375, 761), "taskbar at the bottom");
        assert_eq!(position(icon(1020), screen(0, 1080), 270, 247, 12), (1375, 761), "taskbar that hides itself");
        assert_eq!(position(icon(0), screen(60, 1080), 270, 247, 12), (1375, 72), "taskbar at the top");
        assert_eq!(position(rect(1900, 1020, 40, 60), screen(0, 1020), 270, 247, 12).0, 1638, "never off the screen");
    }
}
