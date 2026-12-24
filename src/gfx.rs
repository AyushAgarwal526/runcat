//! Pictures, text and shapes, drawn with GDI+ and GDI into an off-screen canvas.

use std::ptr::null_mut;
use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::GdiPlus::*;
use windows::Win32::System::Com::{IStream, STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET};
use windows::Win32::UI::HiDpi::SystemParametersInfoForDpi;
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::Win32::UI::WindowsAndMessaging::{HICON, NONCLIENTMETRICSW, SPI_GETNONCLIENTMETRICS};
use windows::core::{GUID, Owned};

const ARGB: i32 = 2498570;
const OPAQUE: u32 = 0xFF00_0000;
const PNG_ENCODER: GUID = GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e);

/// A colour as 0xRRGGBB.
pub type Color = u32;

pub fn start() {
    let input = GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() };
    unsafe { GdiplusStartup(&mut 0, &input, null_mut()) };
}

pub fn colorref(color: Color) -> COLORREF {
    COLORREF((color & 0xFF) << 16 | color & 0xFF00 | color >> 16 & 0xFF)
}

pub fn scale(value: i32, dpi: u32) -> i32 {
    (value * dpi as i32 + 48) / 96
}

pub fn rect(left: i32, top: i32, width: i32, height: i32) -> RECT {
    RECT { left, top, right: left + width, bottom: top + height }
}

pub fn contains(r: &RECT, x: i32, y: i32) -> bool {
    r.left <= x && x < r.right && r.top <= y && y < r.bottom
}

pub struct Image(*mut GpBitmap);

impl Image {
    pub fn from_png(bytes: &[u8]) -> Option<Self> {
        let mut bitmap = null_mut();
        let stream = unsafe { SHCreateMemStream(Some(bytes)) }?;
        let status = unsafe { GdipCreateBitmapFromStream(&stream, &mut bitmap) };
        (status == Ok && !bitmap.is_null()).then_some(Self(bitmap)).filter(|image| image.width() > 0 && image.height() > 0)
    }

    fn blank(width: i32, height: i32) -> Self {
        let mut bitmap = null_mut();
        unsafe { GdipCreateBitmapFromScan0(width, height, 0, ARGB, None, &mut bitmap) };
        Self(bitmap)
    }

    pub fn width(&self) -> i32 {
        let mut width = 0;
        unsafe { GdipGetImageWidth(self.0.cast(), &mut width) };
        width as i32
    }

    pub fn height(&self) -> i32 {
        let mut height = 0;
        unsafe { GdipGetImageHeight(self.0.cast(), &mut height) };
        height as i32
    }

    /// The same shape in one colour, which is how a picture follows the theme.
    pub fn recolor(&self, color: Color) -> Self {
        let (width, height) = (self.width(), self.height());
        let result = Self::blank(width, height);
        let area = Rect { X: 0, Y: 0, Width: width, Height: height };
        let (mut from, mut to) = (BitmapData::default(), BitmapData::default());
        unsafe {
            if GdipBitmapLockBits(self.0, &area, ImageLockModeRead.0 as u32, ARGB, &mut from) == Ok {
                if GdipBitmapLockBits(result.0, &area, ImageLockModeWrite.0 as u32, ARGB, &mut to) == Ok {
                    for y in 0..height as isize {
                        let source = from.Scan0.cast::<u8>().offset(y * from.Stride as isize).cast::<u32>();
                        let target = to.Scan0.cast::<u8>().offset(y * to.Stride as isize).cast::<u32>();
                        for x in 0..width as usize {
                            *target.add(x) = *source.add(x) & OPAQUE | color;
                        }
                    }
                    GdipBitmapUnlockBits(result.0, &mut to);
                }
                GdipBitmapUnlockBits(self.0, &mut from);
            }
        }
        result
    }

    pub fn resized(&self, width: i32, height: i32) -> Self {
        let result = Self::blank(width, height);
        let mut graphics = null_mut();
        unsafe {
            if GdipGetImageGraphicsContext(result.0.cast(), &mut graphics) == Ok {
                GdipSetInterpolationMode(graphics, InterpolationModeHighQualityBicubic);
                GdipSetPixelOffsetMode(graphics, PixelOffsetModeHalf);
                GdipDrawImageRectI(graphics, self.0.cast(), 0, 0, width, height);
                GdipDeleteGraphics(graphics);
            }
        }
        result
    }

    pub fn to_icon(&self) -> Option<Owned<HICON>> {
        let mut icon = HICON::default();
        let status = unsafe { GdipCreateHICONFromBitmap(self.0, &mut icon) };
        (status == Ok && !icon.is_invalid()).then(|| unsafe { Owned::new(icon) })
    }

    pub fn to_png(&self) -> Option<Vec<u8>> {
        unsafe {
            let stream: IStream = SHCreateMemStream(None)?;
            if GdipSaveImageToStream(self.0.cast(), &stream, &PNG_ENCODER, std::ptr::null()) != Ok {
                return None;
            }
            let mut stat = STATSTG::default();
            stream.Stat(&mut stat, STATFLAG_NONAME).ok()?;
            stream.Seek(0, STREAM_SEEK_SET, None).ok()?;
            let mut bytes = vec![0; stat.cbSize as usize];
            let mut read = 0;
            stream.Read(bytes.as_mut_ptr().cast(), bytes.len() as u32, Some(&mut read)).ok().ok()?;
            (read as usize == bytes.len()).then_some(bytes)
        }
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        unsafe { GdipDisposeImage(self.0.cast()) };
    }
}

pub struct Font {
    handle: Owned<HFONT>,
    pub height: i32,
    pub ascent: i32,
}

impl Font {
    /// The font Windows uses for menus, in another size.
    pub fn menu(points: f32, dpi: u32) -> Self {
        let mut metrics = NONCLIENTMETRICSW { cbSize: size_of::<NONCLIENTMETRICSW>() as u32, ..Default::default() };
        let mut text = TEXTMETRICW::default();
        unsafe {
            let _ = SystemParametersInfoForDpi(
                SPI_GETNONCLIENTMETRICS.0,
                metrics.cbSize,
                Some((&raw mut metrics).cast()),
                0,
                dpi,
            );
            metrics.lfMenuFont.lfHeight = -(points * dpi as f32 / 72.0).round() as i32;
            let handle = Owned::new(CreateFontIndirectW(&metrics.lfMenuFont));
            let dc = GetDC(None);
            let old = SelectObject(dc, (*handle).into());
            let _ = GetTextMetricsW(dc, &mut text);
            SelectObject(dc, old);
            ReleaseDC(None, dc);
            Self { handle, height: text.tmHeight, ascent: text.tmAscent }
        }
    }

    pub fn handle(&self) -> HFONT {
        *self.handle
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

pub struct Canvas {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    width: i32,
    height: i32,
}

impl Canvas {
    pub fn new(width: i32, height: i32) -> Self {
        let mut info = BITMAPINFO::default();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width.max(1);
        info.bmiHeader.biHeight = -height.max(1);
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        unsafe {
            let dc = CreateCompatibleDC(None);
            let bitmap = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut null_mut(), None, 0).unwrap_or_default();
            let old = SelectObject(dc, bitmap.into());
            SetBkMode(dc, TRANSPARENT);
            Self { dc, bitmap, old, width, height }
        }
    }

    /// Draws a window's whole content in one go, so that it never flickers.
    pub fn paint(window: HWND, draw: impl FnOnce(&Canvas)) {
        let (mut client, mut paint) = (RECT::default(), PAINTSTRUCT::default());
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(window, &mut client);
            let target = BeginPaint(window, &mut paint);
            let canvas = Canvas::new(client.right, client.bottom);
            draw(&canvas);
            canvas.present(target, 0, 0);
            let _ = EndPaint(window, &paint);
        }
    }

    pub fn present(&self, target: HDC, x: i32, y: i32) {
        unsafe {
            let _ = BitBlt(target, x, y, self.width, self.height, Some(self.dc), 0, 0, SRCCOPY);
        }
    }

    fn graphics(&self, draw: impl FnOnce(*mut GpGraphics)) {
        let mut graphics = null_mut();
        unsafe {
            if GdipCreateFromHDC(self.dc, &mut graphics) == Ok {
                draw(graphics);
                GdipDeleteGraphics(graphics);
            }
        }
    }

    pub fn fill(&self, area: RECT, color: Color) {
        self.fill_with_alpha(area, color, 255);
    }

    pub fn fill_with_alpha(&self, area: RECT, color: Color, alpha: u8) {
        self.graphics(|graphics| unsafe {
            let mut brush = null_mut();
            GdipCreateSolidFill((alpha as u32) << 24 | color, &mut brush);
            GdipFillRectangleI(graphics, brush.cast(), area.left, area.top, area.right - area.left, area.bottom - area.top);
            GdipDeleteBrush(brush.cast());
        });
    }

    pub fn rounded(&self, area: RECT, radius: i32, color: Color) {
        let (width, height) = (area.right - area.left, area.bottom - area.top);
        let size = (2 * radius).min(width).min(height).max(1);
        self.graphics(|graphics| unsafe {
            let (mut brush, mut path) = (null_mut(), null_mut());
            GdipSetSmoothingMode(graphics, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(graphics, PixelOffsetModeHalf);
            GdipCreateSolidFill(OPAQUE | color, &mut brush);
            GdipCreatePath(FillModeAlternate, &mut path);
            GdipAddPathArcI(path, area.left, area.top, size, size, 180.0, 90.0);
            GdipAddPathArcI(path, area.right - size, area.top, size, size, 270.0, 90.0);
            GdipAddPathArcI(path, area.right - size, area.bottom - size, size, size, 0.0, 90.0);
            GdipAddPathArcI(path, area.left, area.bottom - size, size, size, 90.0, 90.0);
            GdipClosePathFigure(path);
            GdipFillPath(graphics, brush.cast(), path);
            GdipDeletePath(path);
            GdipDeleteBrush(brush.cast());
        });
    }

    pub fn image(&self, image: &Image, area: RECT) {
        self.graphics(|graphics| unsafe {
            let is_enlarged = area.right - area.left > image.width();
            GdipSetInterpolationMode(
                graphics,
                if is_enlarged { InterpolationModeNearestNeighbor } else { InterpolationModeHighQualityBicubic },
            );
            GdipSetPixelOffsetMode(graphics, PixelOffsetModeHalf);
            GdipDrawImageRectI(graphics, image.0.cast(), area.left, area.top, area.right - area.left, area.bottom - area.top);
        });
    }

    /// Draws one line, centred vertically and shortened with dots if it doesn't fit.
    pub fn text(&self, text: &str, font: &Font, mut area: RECT, color: Color, align: Align) {
        let align = match align {
            Align::Left => DT_LEFT,
            Align::Center => DT_CENTER,
            Align::Right => DT_RIGHT,
        };
        self.draw_text(text, font, &mut area, color, align | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
    }

    pub fn lines(&self, text: &str, font: &Font, mut area: RECT, color: Color) {
        self.draw_text(text, font, &mut area, color, DT_CENTER);
    }

    pub fn measure(&self, text: &str, font: &Font) -> i32 {
        let mut area = RECT::default();
        self.draw_text(text, font, &mut area, 0, DT_SINGLELINE | DT_CALCRECT);
        area.right
    }

    fn draw_text(&self, text: &str, font: &Font, area: &mut RECT, color: Color, format: DRAW_TEXT_FORMAT) {
        let mut text: Vec<u16> = text.encode_utf16().collect();
        if text.is_empty() {
            return;
        }
        unsafe {
            let old = SelectObject(self.dc, font.handle().into());
            SetTextColor(self.dc, colorref(color));
            DrawTextW(self.dc, &mut text, area, format | DT_NOPREFIX);
            SelectObject(self.dc, old);
        }
    }

    #[cfg(test)]
    pub fn save(&self, path: &str) {
        let mut bitmap = null_mut();
        unsafe {
            let _ = GdiFlush();
            GdipCreateBitmapFromHBITMAP(self.bitmap, HPALETTE::default(), &mut bitmap);
        }
        std::fs::write(path, Image(bitmap).to_png().unwrap()).unwrap();
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}
