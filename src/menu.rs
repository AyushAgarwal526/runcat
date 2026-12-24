//! The right-click menu: a real Windows menu, so the keyboard and screen readers work, drawn in the app's own style.

use crate::gfx::{Align, Canvas, Font, Image, colorref, rect, scale};
use crate::metrics;
use crate::panel::{FONT_POINTS, PADDING, Palette, Panel, WIDTH, is_high_contrast};
use crate::settings::TemperatureUnit;
use crate::window;
use std::cell::Cell;
use std::ffi::c_void;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::Win32::UI::Accessibility::{MSAA_MENU_SIG, MSAAMENUINFO};
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_SELECTED};
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Owned, PCSTR, PWSTR, w};

const ITEM_SPACE: i32 = 8;
const SEPARATOR_HEIGHT: i32 = 9;
const MARGIN_WIDTH: i32 = 32;
const PICTURE_SIZE: i32 = 16;
const HOVER_INSET: i32 = 4;

pub enum Entry {
    Panel,
    Separator,
    Item(Item),
    Submenu(&'static str, Vec<Entry>),
}

pub struct Item {
    pub id: u32,
    pub text: String,
    pub is_checked: bool,
    pub is_enabled: bool,
    pub picture: Option<Image>,
}

impl Entry {
    pub fn item(id: u32, text: impl Into<String>) -> Self {
        Self::choice(id, text, false)
    }

    pub fn choice(id: u32, text: impl Into<String>, is_checked: bool) -> Self {
        Self::Item(Item { id, text: text.into(), is_checked, is_enabled: true, picture: None })
    }
}

enum Kind {
    Panel,
    Separator,
    Item(Item),
    Submenu,
}

/// What Windows hands back for each entry it asks to draw. The first field lets screen readers find the text.
#[repr(C)]
struct Node {
    accessible: MSAAMENUINFO,
    text: Vec<u16>,
    kind: Kind,
    is_top_level: bool,
}

thread_local! {
    static SHOWN: Cell<Option<Shown>> = const { Cell::new(None) };
    static UNIT: Cell<TemperatureUnit> = const { Cell::new(TemperatureUnit::System) };
}

#[derive(Clone, Copy)]
struct Shown {
    menu: HMENU,
    window: Option<HWND>,
    panel_height: i32,
}

/// Shows the menu until the user picks something. `None` means that they didn't.
pub fn show(owner: HWND, at: POINT, unit: TemperatureUnit, entries: impl Fn() -> Vec<Entry>) -> Option<u32> {
    UNIT.set(unit);
    loop {
        let mut nodes = Vec::new();
        unsafe {
            let menu = build(entries(), true, &mut nodes);
            let brush = Owned::new(CreateSolidBrush(colorref(Palette::current().background)));
            let info = MENUINFO {
                cbSize: size_of::<MENUINFO>() as u32,
                fMask: MIM_STYLE | MIM_BACKGROUND | MIM_APPLYTOSUBMENUS,
                dwStyle: MNS_NOCHECK,
                hbrBack: *brush,
                ..Default::default()
            };
            let _ = SetMenuInfo(menu, &info);
            let panel_height = current_panel().height(GetDpiForSystem());
            SHOWN.set(Some(Shown { menu, window: None, panel_height }));
            // Windows only closes the menu on an outside click if its owner is in front.
            let _ = SetForegroundWindow(owner);
            let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN;
            let id = TrackPopupMenuEx(menu, flags.0, at.x, at.y, owner, None).0 as u32;
            let _ = PostMessageW(Some(owner), WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(menu);
            let is_outdated = SHOWN.take().is_none();
            if id != 0 || !is_outdated {
                return (id != 0).then_some(id);
            }
        }
    }
}

/// Boxed nodes stay where they are while Windows points to them.
#[allow(clippy::vec_box)]
fn build(entries: Vec<Entry>, is_top_level: bool, nodes: &mut Vec<Box<Node>>) -> HMENU {
    let menu = unsafe { CreatePopupMenu() }.unwrap_or_default();
    for entry in entries {
        let mut info = MENUITEMINFOW { cbSize: size_of::<MENUITEMINFOW>() as u32, fMask: MIIM_FTYPE | MIIM_DATA | MIIM_STATE, fType: MFT_OWNERDRAW, ..Default::default() };
        let (text, kind) = match entry {
            Entry::Panel => {
                info.fState = MFS_DISABLED;
                (current_panel().summary(), Kind::Panel)
            }
            Entry::Separator => {
                info.fType |= MFT_SEPARATOR;
                (String::new(), Kind::Separator)
            }
            Entry::Submenu(text, children) => {
                info.fMask |= MIIM_SUBMENU;
                info.hSubMenu = build(children, false, nodes);
                (text.to_string(), Kind::Submenu)
            }
            Entry::Item(item) => {
                info.fMask |= MIIM_ID;
                info.wID = item.id;
                info.fState = if item.is_checked { MFS_CHECKED } else { MFS_UNCHECKED } | if item.is_enabled { MFS_ENABLED } else { MFS_DISABLED };
                (item.text.clone(), Kind::Item(item))
            }
        };
        let mut text: Vec<u16> = text.encode_utf16().chain([0]).collect();
        let accessible = MSAAMENUINFO { dwMSAASignature: MSAA_MENU_SIG as u32, cchWText: text.len() as u32 - 1, pszWText: PWSTR(text.as_mut_ptr()) };
        let node = Box::new(Node { accessible, text, kind, is_top_level });
        info.dwItemData = &raw const *node as usize;
        nodes.push(node);
        let _ = unsafe { InsertMenuItemW(menu, u32::MAX, true, &info) };
    }
    menu
}

fn current_panel() -> Panel {
    Panel::new(&metrics::latest().unwrap_or_default(), UNIT.get())
}

impl Node {
    fn label(&self) -> String {
        String::from_utf16_lossy(&self.text[..self.accessible.cchWText as usize])
    }
}

pub fn measure(request: LPARAM) {
    let request = unsafe { &mut *(request.0 as *mut MEASUREITEMSTRUCT) };
    let Some(node) = (unsafe { (request.itemData as *const Node).as_ref() }) else { return };
    let dpi = unsafe { GetDpiForSystem() };
    let font = Font::menu(FONT_POINTS, dpi);
    let height = match node.kind {
        Kind::Panel => current_panel().height(dpi),
        Kind::Separator => scale(SEPARATOR_HEIGHT, dpi),
        _ => font.height + scale(ITEM_SPACE, dpi),
    };
    let width = if node.is_top_level {
        scale(WIDTH, dpi)
    } else {
        Canvas::new(1, 1).measure(&node.label(), &font) + scale(2 * MARGIN_WIDTH, dpi)
    };
    // Windows adds the width of a check mark to every entry that an app draws itself.
    request.itemWidth = (width - unsafe { GetSystemMetrics(SM_CXMENUCHECK) }).max(1) as u32;
    request.itemHeight = height as u32;
}

pub fn draw(request: LPARAM) {
    let request = unsafe { &*(request.0 as *const DRAWITEMSTRUCT) };
    let Some(node) = (unsafe { (request.itemData as *const Node).as_ref() }) else { return };
    let area = request.rcItem;
    let (width, height) = (area.right - area.left, area.bottom - area.top);
    let canvas = Canvas::new(width, height);
    draw_node(node, &canvas, width, height, window::has(request.itemState, ODS_SELECTED), &Palette::current());
    canvas.present(request.hDC, area.left, area.top);
    // Windows would draw its own black arrow over an entry with a submenu.
    unsafe { ExcludeClipRect(request.hDC, area.left, area.top, area.right, area.bottom) };
}

fn draw_node(node: &Node, canvas: &Canvas, width: i32, height: i32, is_selected: bool, palette: &Palette) {
    let dpi = unsafe { GetDpiForSystem() };
    let padding = scale(PADDING, dpi);
    canvas.fill(rect(0, 0, width, height), palette.background);
    let item = match &node.kind {
        Kind::Panel => return current_panel().draw(canvas, width, dpi, palette),
        Kind::Separator => return canvas.fill(rect(padding, height / 2, width - 2 * padding, 1), palette.line),
        Kind::Item(item) => Some(item),
        Kind::Submenu => None,
    };
    let is_enabled = item.is_none_or(|item| item.is_enabled);
    let inset = scale(HOVER_INSET, dpi);
    if is_selected && is_enabled {
        canvas.rounded(rect(inset, 0, width - 2 * inset, height), inset, palette.hover);
    }
    let color = match (is_selected && is_enabled && is_high_contrast(), is_enabled) {
        (true, _) => colorref(unsafe { GetSysColor(COLOR_HIGHLIGHTTEXT) }).0,
        (_, true) => palette.text,
        (_, false) => palette.muted,
    };
    let font = Font::menu(FONT_POINTS, dpi);
    let margin = scale(MARGIN_WIDTH, dpi);
    let text_left = if node.is_top_level { padding } else { margin };
    canvas.text(&node.label(), &font, rect(text_left, 0, width - text_left - padding, height), color, Align::Left);
    match item {
        None => draw_arrow(canvas, width - padding, height / 2, dpi, palette),
        Some(item) => {
            let size = scale(PICTURE_SIZE, dpi);
            let picture_area = rect((margin - size) / 2 + inset / 2, (height - size) / 2, size, size);
            if let Some(picture) = &item.picture {
                if item.is_checked {
                    let grown = RECT { left: picture_area.left - inset, top: picture_area.top - inset, right: picture_area.right + inset, bottom: picture_area.bottom + inset };
                    canvas.rounded(grown, inset, palette.line);
                }
                canvas.image(picture, picture_area);
            } else if item.is_checked {
                canvas.text("\u{2713}", &font, rect(0, 0, margin, height), color, Align::Center);
            }
        }
    }
}

fn draw_arrow(canvas: &Canvas, right: i32, center: i32, dpi: u32, palette: &Palette) {
    let size = scale(4, dpi);
    for step in 0..size {
        canvas.fill(rect(right - size + step, center - (size - 1 - step), 1, 2 * (size - 1 - step) + 1), palette.muted);
    }
}

/// Called while the menu waits, which is the only way to learn which window Windows made for it.
pub fn remember_window(window: HWND) {
    if let Some(shown) = SHOWN.get().filter(|shown| shown.window.is_none()) {
        SHOWN.set(Some(Shown { window: Some(window), ..shown }));
    }
}

/// Redraws the stats in an open menu. If a drive came or went, the menu has to open again at its new size.
pub fn refresh() {
    let Some(shown) = SHOWN.get() else { return };
    if current_panel().height(unsafe { GetDpiForSystem() }) != shown.panel_height {
        SHOWN.set(None);
        let _ = unsafe { EndMenu() };
        return;
    }
    let Some(window) = shown.window else { return };
    let mut area = RECT::default();
    unsafe {
        if GetMenuItemRect(None, shown.menu, 0, &mut area).is_ok() {
            let mut corners = [POINT { x: area.left, y: area.top }, POINT { x: area.right, y: area.bottom }];
            MapWindowPoints(None, Some(window), &mut corners);
            let area = RECT { left: corners[0].x, top: corners[0].y, right: corners[1].x, bottom: corners[1].y };
            let _ = InvalidateRect(Some(window), Some(&area), false);
        }
    }
}

/// Lets Windows draw the border of menus dark in dark mode. Only an unnamed function in uxtheme.dll does this.
pub fn follow_dark_mode() {
    const SET_PREFERRED_APP_MODE: usize = 135;
    const ALLOW_DARK: i32 = 1;
    unsafe {
        let Ok(library) = LoadLibraryExW(w!("uxtheme.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) else { return };
        if let Some(function) = GetProcAddress(library, PCSTR(SET_PREFERRED_APP_MODE as *const u8)) {
            let set_preferred_app_mode: extern "system" fn(i32) -> i32 = std::mem::transmute::<*const c_void, _>(function as *const c_void);
            set_preferred_app_mode(ALLOW_DARK);
        }
    }
}
