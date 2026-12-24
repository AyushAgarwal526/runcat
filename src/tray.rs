//! The icon next to the clock.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::HICON;
use windows::core::Owned;

const ID: u32 = 1;

pub struct Tray {
    window: HWND,
    message: u32,
    icons: Vec<Owned<HICON>>,
    frame: usize,
    tip: Option<String>,
}

impl Tray {
    pub fn new(window: HWND, message: u32) -> Self {
        Self { window, message, icons: Vec::new(), frame: 0, tip: None }
    }

    fn data(&self, flags: NOTIFY_ICON_DATA_FLAGS) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.window,
            uID: ID,
            uFlags: flags,
            uCallbackMessage: self.message,
            hIcon: self.icons.get(self.frame).map(|icon| **icon).unwrap_or_default(),
            ..Default::default()
        }
    }

    pub fn add(&self) {
        let mut data = self.data(NIF_MESSAGE | NIF_ICON | NIF_TIP);
        copy(&mut data.szTip, "RunCat 365");
        unsafe {
            let _ = Shell_NotifyIconW(NIM_ADD, &data);
            data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            let _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
        }
    }

    pub fn set_icons(&mut self, icons: Vec<Owned<HICON>>) {
        if !icons.is_empty() {
            let old = std::mem::replace(&mut self.icons, icons);
            self.frame = 0;
            self.show_frame();
            drop(old);
        }
    }

    pub fn advance(&mut self) {
        if !self.icons.is_empty() {
            self.frame = (self.frame + 1) % self.icons.len();
            self.show_frame();
        }
    }

    /// Only screen readers see this text: Windows doesn't show it, because the app has its own panel.
    pub fn set_tip(&mut self, tip: String) {
        self.tip = Some(tip);
    }

    fn show_frame(&mut self) {
        let mut data = self.data(NIF_ICON);
        if let Some(tip) = self.tip.take() {
            data.uFlags |= NIF_TIP;
            copy(&mut data.szTip, &tip);
        }
        let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
    }

    pub fn notify(&self, title: &str, text: &str, is_warning: bool) {
        let mut data = self.data(NIF_INFO);
        copy(&mut data.szInfoTitle, title);
        copy(&mut data.szInfo, text);
        data.dwInfoFlags = if is_warning { NIIF_WARNING } else { NIIF_INFO };
        let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
    }

    pub fn area(&self) -> Option<RECT> {
        let identifier =
            NOTIFYICONIDENTIFIER { cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32, hWnd: self.window, uID: ID, ..Default::default() };
        unsafe { Shell_NotifyIconGetRect(&identifier) }.ok()
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &self.data(NOTIFY_ICON_DATA_FLAGS(0))) };
    }
}

/// Copies as much text as fits, always with an end mark and never half a character.
fn copy(target: &mut [u16], text: &str) {
    let mut length = 0;
    for character in text.chars() {
        let mut units = [0; 2];
        let units = character.encode_utf16(&mut units);
        if length + units.len() >= target.len() {
            break;
        }
        target[length..length + units.len()].copy_from_slice(units);
        length += units.len();
    }
    target[length] = 0;
}

#[cfg(test)]
mod tests {
    #[test]
    fn long_text_is_cut_between_characters() {
        let mut target = [9u16; 4];
        super::copy(&mut target, "ab🐈c");
        assert_eq!(target, [b'a' as u16, b'b' as u16, 0, 9]);
    }
}
