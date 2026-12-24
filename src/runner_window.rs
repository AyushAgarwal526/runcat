//! The window where the user makes their own runners from pictures.

use crate::gfx::{Align, Canvas, Color, Font, Image, colorref, contains, rect, scale};
use crate::runners::{MAX_FRAMES, MIN_FRAMES, with_library};
use crate::strings as text;
use crate::window::{self, high, instance, low, point};
use std::cell::RefCell;
use std::path::PathBuf;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Controls::Dialogs::*;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Owned, PCWSTR, PWSTR, w};

const CLASS: PCWSTR = w!("RunCatRunners");
const GRID_CLASS: PCWSTR = w!("RunCatFrames");
const SIZE: (i32, i32) = (600, 456);
const NAME_LIMIT: usize = 30;

const BACKGROUND: Color = 0x2D2D2D;
const CONTROL: Color = 0x3C3C3C;
const BUTTON: Color = 0x464646;
const GRID: Color = 0x373737;
const THUMBNAIL: Color = 0x282828;
const SELECTED: Color = 0x4B5F7D;
const TEXT: Color = 0xFFFFFF;
const SECONDARY: Color = 0xC8C8C8;
const DISABLED: Color = 0x919191;
const LINE: Color = 0x646464;
const DANGER: Color = 0x782828;
const ACCENT: Color = 0x325AA0;

const LIST: i32 = 1;
const NAME: i32 = 2;
const FRAMES: i32 = 3;
const ADD: i32 = 4;
const REMOVE: i32 = 5;
const SLIDER: i32 = 6;
const DELETE: i32 = 7;
const SAVE: i32 = 8;

const LABEL_LEFT: i32 = 212;
const LABEL_WIDTH: i32 = 80;
const FIELD_LEFT: i32 = 300;
const PREVIEW: (i32, i32, i32) = (FIELD_LEFT, 340, 64);
const TILE: (i32, i32) = (67, 72);
const TILES_PER_ROW: i32 = 4;

struct Editor {
    window: HWND,
    font: Font,
    control_brush: Owned<HBRUSH>,
    background_brush: Owned<HBRUSH>,
    turtle: Option<Image>,
    rabbit: Option<Image>,
    frames: Vec<Image>,
    shown: Vec<Image>,
    selected: usize,
    dragged: Option<(usize, POINT)>,
    drop_at: Option<usize>,
    scroll: i32,
    preview_frame: usize,
}

thread_local! {
    static EDITOR: RefCell<Option<Editor>> = const { RefCell::new(None) };
}

/// Does nothing if the editor is in use, which happens when Windows calls back in the middle of a change.
fn edit<R>(action: impl FnOnce(&mut Editor) -> R) -> Option<R> {
    EDITOR.with(|editor| editor.try_borrow_mut().ok()?.as_mut().map(action))
}

pub fn handle() -> Option<HWND> {
    EDITOR.with_borrow(|editor| editor.as_ref().map(|editor| editor.window))
}

pub fn open() {
    if let Some(window) = handle() {
        let _ = unsafe { SetForegroundWindow(window) };
        return;
    }
    window::register(CLASS, Some(procedure), Default::default());
    window::register(GRID_CLASS, Some(grid_procedure), CS_DBLCLKS);
    let title = text::WINDOW_CUSTOM_RUNNERS.get();
    let Some(window) = window::open_dialog(CLASS, title, SIZE.0, SIZE.1, true) else { return };
    let white = |bytes: &[u8]| Image::from_png(bytes);
    EDITOR.set(Some(Editor {
        window,
        font: Font::menu(9.0, unsafe { GetDpiForSystem() }),
        control_brush: unsafe { Owned::new(CreateSolidBrush(colorref(CONTROL))) },
        background_brush: unsafe { Owned::new(CreateSolidBrush(colorref(BACKGROUND))) },
        turtle: white(include_bytes!("../assets/turtle.png")),
        rabbit: white(include_bytes!("../assets/rabbit.png")),
        frames: Vec::new(),
        shown: Vec::new(),
        selected: 0,
        dragged: None,
        drop_at: None,
        scroll: 0,
        preview_frame: 0,
    }));
    create_controls(window);
    arrange(window);
    fill_list(window, None);
    update_buttons(window);
    unsafe {
        let _ = SetFocus(Some(control(window, NAME)));
        SetTimer(Some(window), 1, 100, None);
        let _ = InvalidateRect(Some(window), None, true);
    }
}

fn control(window: HWND, id: i32) -> HWND {
    unsafe { GetDlgItem(Some(window), id) }.unwrap_or_default()
}

fn send(window: HWND, message: u32, w: usize, l: isize) -> isize {
    unsafe { SendMessageW(window, message, Some(WPARAM(w)), Some(LPARAM(l))) }.0
}

fn create_controls(window: HWND) {
    let create = |id: i32, class: PCWSTR, label: &str, style: u32| unsafe {
        let style = WINDOW_STYLE(style) | WS_CHILD | WS_VISIBLE | WS_TABSTOP;
        let menu = Some(HMENU(id as isize as _));
        let _ = CreateWindowExW(Default::default(), class, &HSTRING::from(label), style, 0, 0, 0, 0, Some(window), menu, Some(instance()), None);
    };
    let owner_drawn = BS_OWNERDRAW as u32;
    create(LIST, w!("LISTBOX"), text::CUSTOM_RUNNER_ADDED_RUNNERS.get(), LBS_NOTIFY as u32 | LBS_NOINTEGRALHEIGHT as u32 | WS_VSCROLL.0);
    create(NAME, w!("EDIT"), "", ES_AUTOHSCROLL as u32);
    create(FRAMES, GRID_CLASS, text::CUSTOM_RUNNER_FRAMES_LABEL.get(), WS_VSCROLL.0);
    create(ADD, w!("BUTTON"), text::CUSTOM_RUNNER_ADD_FRAMES.get(), owner_drawn);
    create(REMOVE, w!("BUTTON"), text::CUSTOM_RUNNER_REMOVE_FRAME.get(), owner_drawn);
    create(SLIDER, TRACKBAR_CLASSW, text::CUSTOM_RUNNER_PREVIEW_SPEED.get(), TBS_NOTICKS);
    create(DELETE, w!("BUTTON"), text::CUSTOM_RUNNER_DELETE.get(), owner_drawn);
    create(SAVE, w!("BUTTON"), text::CUSTOM_RUNNER_SAVE.get(), owner_drawn);
    send(control(window, NAME), EM_LIMITTEXT, NAME_LIMIT, 0);
    send(control(window, SLIDER), TBM_SETRANGE, 1, 10 << 16 | 1);
    send(control(window, SLIDER), TBM_SETPOS, 1, 5);
    for id in [LIST, FRAMES] {
        let _ = unsafe { SetWindowTheme(control(window, id), w!("DarkMode_Explorer"), None) };
    }
}

fn arrange(window: HWND) {
    let dpi = unsafe { GetDpiForWindow(window) };
    edit(|editor| editor.font = Font::menu(9.0, dpi));
    let places = [
        (LIST, 20, 42, 160, 318),
        (DELETE, 20, 370, 32, 28),
        (NAME, FIELD_LEFT + 6, 24, 268, 18),
        (FRAMES, FIELD_LEFT, 78, 286, 224),
        (ADD, FIELD_LEFT, 308, 28, 26),
        (REMOVE, FIELD_LEFT + 32, 308, 28, 26),
        (SLIDER, 404, 360, 146, 24),
        (SAVE, 496, 408, 84, 28),
    ];
    let font = edit(|editor| editor.font.handle()).unwrap_or_default();
    for (id, x, y, width, height) in places {
        let child = control(window, id);
        send(child, WM_SETFONT, font.0 as usize, 1);
        let (x, y, width, height) = (scale(x, dpi), scale(y, dpi), scale(width, dpi), scale(height, dpi));
        let _ = unsafe { SetWindowPos(child, None, x, y, width, height, SWP_NOZORDER | SWP_NOACTIVATE) };
    }
}

fn name(window: HWND) -> String {
    let mut buffer = [0; NAME_LIMIT + 1];
    let length = unsafe { GetWindowTextW(control(window, NAME), &mut buffer) };
    String::from_utf16_lossy(&buffer[..length as usize]).trim().to_string()
}

fn fill_list(window: HWND, selected: Option<&str>) {
    let list = control(window, LIST);
    send(list, LB_RESETCONTENT, 0, 0);
    let names = with_library(|library| library.names());
    for name in &names {
        send(list, LB_ADDSTRING, 0, HSTRING::from(name).as_ptr() as isize);
    }
    if let Some(index) = names.iter().position(|name| Some(name.as_str()) == selected) {
        send(list, LB_SETCURSEL, index, 0);
        load_selected(window);
    }
}

fn selected_name(window: HWND) -> Option<String> {
    let index = send(control(window, LIST), LB_GETCURSEL, 0, 0);
    with_library(|library| library.names()).get(usize::try_from(index).ok()?).cloned()
}

fn load_selected(window: HWND) {
    if let Some(name) = selected_name(window) {
        let _ = unsafe { SetWindowTextW(control(window, NAME), &HSTRING::from(&name)) };
        set_frames(window, with_library(|library| library.frames(&name)), 0);
    }
}

fn set_frames(window: HWND, frames: Vec<Image>, selected: usize) {
    edit(|editor| {
        editor.shown = frames.iter().map(|frame| frame.recolor(TEXT)).collect();
        editor.selected = selected.min(frames.len().saturating_sub(1));
        editor.frames = frames;
        editor.preview_frame = 0;
    });
    scroll_to(control(window, FRAMES), None);
    update_buttons(window);
    unsafe {
        let _ = InvalidateRect(Some(window), None, false);
    }
}

fn change_frames(window: HWND, change: impl FnOnce(&mut Vec<Image>, &mut usize)) {
    let Some((mut frames, mut selected)) = edit(|editor| (std::mem::take(&mut editor.frames), editor.selected)) else { return };
    change(&mut frames, &mut selected);
    set_frames(window, frames, selected);
}

fn update_buttons(window: HWND) {
    let count = edit(|editor| editor.frames.len()).unwrap_or(0);
    let has_selection = send(control(window, LIST), LB_GETCURSEL, 0, 0) >= 0;
    let states = [(SAVE, count >= MIN_FRAMES && !name(window).is_empty()), (REMOVE, count > 0), (DELETE, has_selection), (ADD, count < MAX_FRAMES)];
    for (id, is_enabled) in states {
        unsafe {
            let _ = EnableWindow(control(window, id), is_enabled);
            let _ = InvalidateRect(Some(control(window, id)), None, false);
        }
    }
}

fn ask(window: HWND, question: &str, icon: MESSAGEBOX_STYLE, buttons: MESSAGEBOX_STYLE) -> bool {
    let title = HSTRING::from(text::MESSAGE_WARNING.get());
    unsafe { MessageBoxW(Some(window), &HSTRING::from(question), &title, buttons | icon) == IDYES }
}

fn save(window: HWND) {
    let name = name(window);
    let is_known = with_library(|library| library.contains(&name));
    if is_known && !ask(window, text::CUSTOM_RUNNER_CONFIRM_OVERWRITE.get(), MB_ICONQUESTION, MB_YESNO) {
        return;
    }
    let is_saved = edit(|editor| with_library(|library| library.save(&name, &editor.frames))).unwrap_or(false);
    if is_saved {
        fill_list(window, Some(&name));
        crate::runner_changed(&name);
    } else {
        ask(window, text::CUSTOM_RUNNER_SAVE_FAILED.get(), MB_ICONWARNING, MB_OK);
    }
    update_buttons(window);
}

fn delete(window: HWND) {
    let Some(name) = selected_name(window) else { return };
    if ask(window, &text::CUSTOM_RUNNER_CONFIRM_DELETE.with(&name), MB_ICONWARNING, MB_YESNO) {
        with_library(|library| library.delete(&name));
        crate::runner_changed(&name);
        let _ = unsafe { SetWindowTextW(control(window, NAME), w!("")) };
        fill_list(window, None);
        set_frames(window, Vec::new(), 0);
    }
}

fn add(window: HWND) {
    let mut paths = choose_pictures(window);
    paths.sort();
    let pictures = paths.iter().filter_map(|path| Image::from_png(&std::fs::read(path).ok()?));
    let pictures: Vec<Image> = pictures.collect();
    change_frames(window, |frames, _| {
        frames.extend(pictures);
        frames.truncate(MAX_FRAMES);
    });
}

fn choose_pictures(window: HWND) -> Vec<PathBuf> {
    let title = HSTRING::from(text::CUSTOM_RUNNER_ADD_FRAMES.get());
    let mut buffer = vec![0u16; 32 * 1024];
    let mut request = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: window,
        lpstrFilter: w!("PNG\0*.png\0"),
        lpstrFile: PWSTR(buffer.as_mut_ptr()),
        nMaxFile: buffer.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        Flags: OFN_ALLOWMULTISELECT | OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    if !unsafe { GetOpenFileNameW(&mut request) }.as_bool() {
        return Vec::new();
    }
    parse_selection(&buffer)
}

/// Windows returns one full path, or a folder followed by the names of the files in it.
fn parse_selection(buffer: &[u16]) -> Vec<PathBuf> {
    let parts: Vec<PathBuf> = buffer.split(|unit| *unit == 0).take_while(|part| !part.is_empty()).map(|part| String::from_utf16_lossy(part).into()).collect();
    match parts.as_slice() {
        [folder, names @ ..] if !names.is_empty() => names.iter().map(|name| folder.join(name)).collect(),
        _ => parts,
    }
}

extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_COMMAND => match (w.0 as i32 & 0xFFFF, (w.0 >> 16) as u32) {
            (LIST, LBN_SELCHANGE) => load_selected(window),
            (NAME, EN_CHANGE) => update_buttons(window),
            (ADD, BN_CLICKED) => add(window),
            (REMOVE, BN_CLICKED) => remove_selected(window),
            (DELETE, BN_CLICKED) => delete(window),
            (SAVE, BN_CLICKED) => save(window),
            _ => {}
        },
        WM_HSCROLL => {
            let interval = (500 / send(control(window, SLIDER), WM_USER, 0, 0).max(1)).max(20);
            unsafe { SetTimer(Some(window), 1, interval as u32, None) };
        }
        WM_TIMER => {
            edit(|editor| editor.preview_frame = (editor.preview_frame + 1) % editor.shown.len().max(1));
            let dpi = unsafe { GetDpiForWindow(window) };
            let area = rect(scale(PREVIEW.0, dpi), scale(PREVIEW.1, dpi), scale(PREVIEW.2, dpi), scale(PREVIEW.2, dpi));
            let _ = unsafe { InvalidateRect(Some(window), Some(&area), false) };
        }
        WM_PAINT => {
            EDITOR.with_borrow(|editor| Canvas::paint(window, |canvas| if let Some(editor) = editor { editor.draw(canvas, unsafe { GetDpiForWindow(window) }) }));
        }
        WM_DRAWITEM => {
            let request = unsafe { &*(l.0 as *const DRAWITEMSTRUCT) };
            EDITOR.with_borrow(|editor| if let Some(editor) = editor { editor.draw_button(request, unsafe { GetDpiForWindow(window) }) });
        }
        WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORSTATIC => {
            let is_field = message != WM_CTLCOLORSTATIC;
            let dc = HDC(w.0 as _);
            unsafe {
                SetTextColor(dc, colorref(TEXT));
                SetBkColor(dc, colorref(if is_field { CONTROL } else { BACKGROUND }));
            }
            let brush = edit(|editor| if is_field { *editor.control_brush } else { *editor.background_brush });
            return LRESULT(brush.unwrap_or_default().0 as isize);
        }
        WM_DPICHANGED => {
            let area = unsafe { &*(l.0 as *const RECT) };
            let _ = unsafe { SetWindowPos(window, None, area.left, area.top, area.right - area.left, area.bottom - area.top, SWP_NOZORDER | SWP_NOACTIVATE) };
            arrange(window);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_DESTROY => EDITOR.set(None),
        _ => return unsafe { DefWindowProcW(window, message, w, l) },
    }
    LRESULT(0)
}

impl Editor {
    fn draw(&self, canvas: &Canvas, dpi: u32) {
        let area = |left, top, width, height| rect(scale(left, dpi), scale(top, dpi), scale(width, dpi), scale(height, dpi));
        canvas.fill(area(0, 0, SIZE.0 + 1, SIZE.1 + 1), BACKGROUND);
        canvas.fill(area(200, 20, 1, SIZE.1 - 40), LINE);
        canvas.fill(area(FIELD_LEFT, 20, 280, 26), CONTROL);
        let label = |label: &str, top| canvas.text(label, &self.font, area(LABEL_LEFT, top, LABEL_WIDTH, 20), SECONDARY, Align::Right);
        canvas.text(text::CUSTOM_RUNNER_ADDED_RUNNERS.get(), &self.font, area(20, 20, 172, 18), SECONDARY, Align::Left);
        label(text::CUSTOM_RUNNER_NAME.get(), 23);
        label(text::CUSTOM_RUNNER_REQUIREMENTS_LABEL.get(), 52);
        label(text::CUSTOM_RUNNER_FRAMES_LABEL.get(), 78);
        label(text::CUSTOM_RUNNER_PREVIEW.get(), PREVIEW.1);
        canvas.text(text::CUSTOM_RUNNER_REQUIREMENTS.get(), &self.font, area(FIELD_LEFT, 52, 290, 20), SECONDARY, Align::Left);
        let preview = area(PREVIEW.0, PREVIEW.1, PREVIEW.2, PREVIEW.2);
        canvas.fill(preview, GRID);
        if let Some(frame) = self.shown.get(self.preview_frame) {
            canvas.image(frame, fit(frame, preview));
        }
        for (image, left) in [(&self.turtle, 376), (&self.rabbit, 554)] {
            if let Some(image) = image {
                canvas.image(image, area(left, 360, 24, 24));
            }
        }
    }

    fn draw_button(&self, request: &DRAWITEMSTRUCT, dpi: u32) {
        let (label, fill) = match request.CtlID as i32 {
            ADD => ("+", BUTTON),
            REMOVE => ("\u{2212}", BUTTON),
            DELETE => ("\u{00D7}", DANGER),
            _ => (text::CUSTOM_RUNNER_SAVE.get(), ACCENT),
        };
        let area = request.rcItem;
        let canvas = Canvas::new(area.right, area.bottom);
        let is_disabled = window::has(request.itemState, ODS_DISABLED);
        canvas.fill(area, BACKGROUND);
        if window::has(request.itemState, ODS_FOCUS) {
            canvas.rounded(area, scale(5, dpi), TEXT);
        }
        let inset = scale(2, dpi);
        let inner = RECT { left: inset, top: inset, right: area.right - inset, bottom: area.bottom - inset };
        let fill = if is_disabled { CONTROL } else if window::has(request.itemState, ODS_SELECTED) { LINE } else { fill };
        canvas.rounded(inner, scale(3, dpi), fill);
        canvas.text(label, &self.font, area, if is_disabled { DISABLED } else { TEXT }, Align::Center);
        canvas.present(request.hDC, 0, 0);
    }

    fn draw_grid(&self, canvas: &Canvas, width: i32, height: i32, dpi: u32) {
        canvas.fill(rect(0, 0, width, height), GRID);
        for (index, frame) in self.shown.iter().enumerate() {
            let tile = tile_area(index, self.scroll, dpi);
            if index == self.selected {
                canvas.rounded(tile, scale(4, dpi), SELECTED);
            }
            let size = scale(44, dpi);
            let picture = rect((tile.left + tile.right - size) / 2, tile.top + scale(6, dpi), size, size);
            canvas.fill(picture, THUMBNAIL);
            canvas.image(frame, fit(frame, picture));
            canvas.text(&index.to_string(), &self.font, RECT { top: picture.bottom, ..tile }, SECONDARY, Align::Center);
        }
        if let Some(index) = self.drop_at {
            let tile = tile_area(index, self.scroll, dpi);
            canvas.fill(rect(tile.left - scale(1, dpi), tile.top, scale(2, dpi), tile.bottom - tile.top), TEXT);
        }
    }
}

fn fit(image: &Image, area: RECT) -> RECT {
    let (width, height) = (area.right - area.left, area.bottom - area.top);
    let ratio = (width as f32 / image.width() as f32).min(height as f32 / image.height() as f32);
    let (fitted_width, fitted_height) = ((image.width() as f32 * ratio) as i32, (image.height() as f32 * ratio) as i32);
    rect(area.left + (width - fitted_width) / 2, area.top + (height - fitted_height) / 2, fitted_width, fitted_height)
}

fn tile_area(index: usize, scroll: i32, dpi: u32) -> RECT {
    let (column, row) = (index as i32 % TILES_PER_ROW, index as i32 / TILES_PER_ROW);
    rect(scale(column * TILE.0 + 2, dpi), scale(row * TILE.1 + 2, dpi) - scroll, scale(TILE.0 - 4, dpi), scale(TILE.1 - 4, dpi))
}

fn remove_selected(window: HWND) {
    change_frames(window, |frames, selected| {
        if *selected < frames.len() {
            frames.remove(*selected);
        }
    });
}

/// Moves a frame so that it ends up before the one that was at `target`.
fn move_item<T>(items: &mut Vec<T>, from: usize, target: usize) -> usize {
    let item = items.remove(from);
    let target = if from < target { target - 1 } else { target }.min(items.len());
    items.insert(target, item);
    target
}

fn scroll_to(grid: HWND, position: Option<i32>) {
    let dpi = unsafe { GetDpiForWindow(grid) };
    let mut client = RECT::default();
    let _ = unsafe { GetClientRect(grid, &mut client) };
    let info = edit(|editor| {
        let rows = (editor.shown.len() as i32 + TILES_PER_ROW - 1) / TILES_PER_ROW;
        let content = scale(rows * TILE.1, dpi);
        editor.scroll = position.unwrap_or(editor.scroll).clamp(0, (content - client.bottom).max(0));
        SCROLLINFO { cbSize: size_of::<SCROLLINFO>() as u32, fMask: SIF_RANGE | SIF_PAGE | SIF_POS, nMax: (content - 1).max(0), nPage: client.bottom as u32, nPos: editor.scroll, ..Default::default() }
    });
    if let Some(info) = info {
        unsafe {
            SetScrollInfo(grid, SB_VERT, &info, true);
            let _ = InvalidateRect(Some(grid), None, false);
        }
    }
}

fn select(grid: HWND, index: usize) {
    let dpi = unsafe { GetDpiForWindow(grid) };
    let mut client = RECT::default();
    let _ = unsafe { GetClientRect(grid, &mut client) };
    let scroll = edit(|editor| {
        editor.selected = index.min(editor.shown.len().saturating_sub(1));
        let tile = tile_area(editor.selected, editor.scroll, dpi);
        editor.scroll + tile.top.min(0) + (tile.bottom - client.bottom).max(0)
    });
    scroll_to(grid, scroll);
}

extern "system" fn grid_procedure(grid: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let dpi = unsafe { GetDpiForWindow(grid) };
    let tile_at = |at: POINT| edit(|editor| (0..editor.shown.len()).find(|index| contains(&tile_area(*index, editor.scroll, dpi), at.x, at.y))).flatten();
    let line = scale(TILE.1, dpi);
    let scroll = || edit(|editor| editor.scroll).unwrap_or(0);
    match message {
        WM_PAINT => {
            let mut client = RECT::default();
            let _ = unsafe { GetClientRect(grid, &mut client) };
            EDITOR.with_borrow(|editor| Canvas::paint(grid, |canvas| if let Some(editor) = editor { editor.draw_grid(canvas, client.right, client.bottom, dpi) }));
        }
        WM_LBUTTONDOWN => {
            let _ = unsafe { SetFocus(Some(grid)) };
            if let Some(index) = tile_at(point(l)) {
                select(grid, index);
                edit(|editor| editor.dragged = Some((index, point(l))));
                unsafe { SetCapture(grid) };
            }
        }
        WM_MOUSEMOVE => {
            let at = point(l);
            let over = tile_at(at);
            edit(|editor| {
                if let Some((_, from)) = editor.dragged {
                    let is_far = (at.x - from.x).abs() > scale(4, dpi) || (at.y - from.y).abs() > scale(4, dpi);
                    editor.drop_at = is_far.then_some(over.unwrap_or(editor.shown.len()));
                    let _ = unsafe { InvalidateRect(Some(grid), None, false) };
                }
            });
        }
        WM_LBUTTONUP => {
            let _ = unsafe { ReleaseCapture() };
        }
        WM_CAPTURECHANGED => {
            let drop = edit(|editor| Some((editor.dragged.take()?.0, editor.drop_at.take()?))).flatten();
            if let (Some((from, target)), Ok(parent)) = (drop, unsafe { GetParent(grid) }) {
                change_frames(parent, |frames, selected| *selected = move_item(frames, from, target));
            }
        }
        WM_MOUSEWHEEL => scroll_to(grid, Some(scroll() - high(w.0 as isize) * line / 120)),
        WM_VSCROLL => {
            let mut info = SCROLLINFO { cbSize: size_of::<SCROLLINFO>() as u32, fMask: SIF_TRACKPOS, ..Default::default() };
            let _ = unsafe { GetScrollInfo(grid, SB_VERT, &mut info) };
            let scroll = scroll();
            let position = match SCROLLBAR_COMMAND(low(w.0 as isize)) {
                SB_LINEUP => scroll - line,
                SB_LINEDOWN => scroll + line,
                SB_PAGEUP => scroll - 3 * line,
                SB_PAGEDOWN => scroll + 3 * line,
                SB_THUMBTRACK => info.nTrackPos,
                _ => scroll,
            };
            scroll_to(grid, Some(position));
        }
        WM_KEYDOWN => {
            let selected = edit(|editor| editor.selected).unwrap_or(0);
            match VIRTUAL_KEY(w.0 as u16) {
                VK_LEFT => select(grid, selected.saturating_sub(1)),
                VK_RIGHT => select(grid, selected + 1),
                VK_UP => select(grid, selected.saturating_sub(TILES_PER_ROW as usize)),
                VK_DOWN => select(grid, selected + TILES_PER_ROW as usize),
                VK_DELETE => {
                    if let Ok(parent) = unsafe { GetParent(grid) } {
                        remove_selected(parent);
                    }
                }
                _ => {}
            }
        }
        WM_GETDLGCODE => return LRESULT(DLGC_WANTARROWS as isize),
        WM_ERASEBKGND => return LRESULT(1),
        _ => return unsafe { DefWindowProcW(grid, message, w, l) },
    }
    LRESULT(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_move_before_the_one_they_are_dropped_on() {
        let moved = |from, target| {
            let mut items = vec!['a', 'b', 'c', 'd'];
            let index = move_item(&mut items, from, target);
            (items.into_iter().collect::<String>(), index)
        };
        assert_eq!(moved(0, 2), ("bacd".into(), 1));
        assert_eq!(moved(3, 0), ("dabc".into(), 0));
        assert_eq!(moved(1, 4), ("acdb".into(), 3));
        assert_eq!(moved(2, 2), ("abcd".into(), 2));
    }

    #[test]
    fn reads_what_the_file_dialog_returns() {
        let parse = |text: &str| parse_selection(&text.encode_utf16().collect::<Vec<_>>());
        assert_eq!(parse("C:\\a\\1.png\0\0"), [PathBuf::from("C:\\a\\1.png")]);
        assert_eq!(parse("C:\\a\x001.png\x002.png\0\0"), [PathBuf::from("C:\\a\\1.png"), PathBuf::from("C:\\a\\2.png")]);
        assert!(parse("\0\0").is_empty());
    }
}
