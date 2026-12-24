//! The compact stats panel, shown alone when hovering and at the top of the menu.

use crate::gfx::{Align, Canvas, Color, Font, colorref, rect, scale};
use crate::metrics::{HighLoadDetector, Stats};
use crate::settings::{TemperatureUnit, uses_light_theme};
use crate::strings as text;
use windows::Win32::Foundation::RECT;
use windows::Win32::Globalization::{GetLocaleInfoEx, LOCALE_IMEASURE};
use windows::Win32::Graphics::Gdi::{COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_MENU, COLOR_MENUTEXT, GetSysColor, SYS_COLOR_INDEX};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{SPI_GETHIGHCONTRAST, SystemParametersInfoW};
use windows::core::{PCWSTR, w};

pub const WIDTH: i32 = 216;
pub const PADDING: i32 = 12;
pub const FONT_POINTS: f32 = 8.25;
const NUMBER_POINTS: f32 = 14.85;
const VERTICAL_PADDING: i32 = 8;
const HEADER_HEIGHT: i32 = 44;
const ROW_HEIGHT: i32 = 18;
const SECTION_GAP: i32 = 6;
const COLUMN_GAP: i32 = 8;
const BAR_HEIGHT: i32 = 3;

#[derive(Clone, Copy)]
pub struct Palette {
    pub background: Color,
    pub hover: Color,
    pub line: Color,
    pub text: Color,
    pub muted: Color,
    pub warning: Color,
}

pub const DARK: Palette =
    Palette { background: 0x202020, hover: 0x343434, line: 0x3E3E3E, text: 0xF3F3F3, muted: 0xA8A8A8, warning: 0xFF9150 };
const LIGHT: Palette =
    Palette { background: 0xFAFAFA, hover: 0xEAEAEA, line: 0xDADADA, text: 0x1B1B1B, muted: 0x606060, warning: 0xC44800 };

impl Palette {
    pub fn current() -> Self {
        if is_high_contrast() {
            let system = |index: SYS_COLOR_INDEX| colorref(unsafe { GetSysColor(index) }).0;
            let text = system(COLOR_MENUTEXT);
            let (background, hover, line) = (system(COLOR_MENU), system(COLOR_HIGHLIGHT), system(COLOR_GRAYTEXT));
            Self { background, hover, line, text, muted: text, warning: text }
        } else if is_dark() {
            DARK
        } else {
            LIGHT
        }
    }
}

pub fn is_dark() -> bool {
    !uses_light_theme(w!("AppsUseLightTheme"))
}

pub fn is_high_contrast() -> bool {
    let mut contrast = HIGHCONTRASTW { cbSize: size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
    let _ = unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, contrast.cbSize, Some((&raw mut contrast).cast()), Default::default()) };
    contrast.dwFlags.contains(HCF_HIGHCONTRASTON)
}

struct Row {
    label: String,
    value: String,
    load: Option<f32>,
}

pub struct Panel {
    cpu: f32,
    top_process: Option<String>,
    rows: Vec<Row>,
}

impl Panel {
    pub fn new(stats: &Stats, unit: TemperatureUnit) -> Self {
        let bar = |label: &str, load: f32| Row { label: label.to_string(), value: format!("{load:.0}%"), load: Some(load) };
        let line = |label: &str, value: String| Row { label: label.to_string(), value, load: None };
        let mut rows = Vec::new();
        rows.extend(stats.gpu.map(|load| bar(text::STAT_GPU.get(), load)));
        rows.push(bar(text::STAT_MEMORY.get(), stats.memory));
        rows.extend(stats.drives.iter().map(|(letter, load)| bar(&text::STAT_DRIVE.with(&letter.to_string()), *load)));
        rows.extend(stats.network.map(|network| {
            line(text::STAT_NETWORK.get(), format!("↓ {}  ↑ {}", speed(network.received), speed(network.sent)))
        }));
        rows.extend(stats.celsius.map(|celsius| line(text::STAT_TEMPERATURE.get(), temperature(celsius, unit))));
        let fan = |name: &str, speed: Option<u32>| speed.map(|speed| format!("{name} {speed}"));
        let fans = [fan(text::STAT_CPU.get(), stats.fans.cpu), fan(text::STAT_GPU.get(), stats.fans.gpu)];
        let fans: Vec<String> = fans.into_iter().flatten().collect();
        if !fans.is_empty() {
            rows.push(line(text::STAT_FANS.get(), format!("{} RPM", fans.join("  "))));
        }
        Self { cpu: stats.cpu, top_process: stats.top_process.as_ref().map(|(name, load)| format!("{name} {load:.1}%")), rows }
    }

    pub fn height(&self, dpi: u32) -> i32 {
        let has_both_sections = self.rows.iter().any(|row| row.load.is_some()) && self.rows.iter().any(|row| row.load.is_none());
        let rows = self.rows.len() as i32 * ROW_HEIGHT + if has_both_sections { SECTION_GAP } else { 0 };
        scale(2 * VERTICAL_PADDING + HEADER_HEIGHT + rows, dpi)
    }

    /// The same content in words, for screen readers.
    pub fn summary(&self) -> String {
        let first = format!("{} {:.0}%", text::STAT_CPU.get(), self.cpu);
        let rows = self.rows.iter().map(|row| format!("{} {}", row.label, row.value));
        std::iter::once(first).chain(rows).collect::<Vec<_>>().join("\n")
    }

    pub fn draw(&self, canvas: &Canvas, width: i32, dpi: u32, palette: &Palette) {
        let font = Font::menu(FONT_POINTS, dpi);
        let (left, right) = (scale(PADDING, dpi), width - scale(PADDING, dpi));
        let mut top = scale(VERTICAL_PADDING, dpi);
        self.draw_header(canvas, left, right, top, dpi, &font, palette);
        top += scale(HEADER_HEIGHT, dpi);

        let gap = scale(COLUMN_GAP, dpi);
        let row_height = scale(ROW_HEIGHT, dpi);
        let label_width = self.rows.iter().filter(|row| row.load.is_some()).map(|row| canvas.measure(&row.label, &font)).max().unwrap_or(0);
        let mut is_bar_section = true;
        for row in &self.rows {
            if is_bar_section && row.load.is_none() {
                is_bar_section = false;
                top += scale(SECTION_GAP, dpi);
            }
            let area = RECT { left, top, right, bottom: top + row_height };
            canvas.text(&row.label, &font, area, palette.muted, Align::Left);
            if let Some(load) = row.load {
                canvas.text(&row.value, &font, area, palette.text, Align::Right);
                let bar_left = left + label_width + gap;
                let bar_right = right - canvas.measure("100%", &font) - gap;
                draw_bar(canvas, load, bar_left, bar_right, top + row_height / 2, dpi, palette);
            } else {
                let value_left = left + canvas.measure(&row.label, &font) + gap;
                canvas.text(&row.value, &font, RECT { left: value_left, ..area }, palette.text, Align::Right);
            }
            top += row_height;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_header(&self, canvas: &Canvas, left: i32, right: i32, top: i32, dpi: u32, font: &Font, palette: &Palette) {
        let number_font = Font::menu(NUMBER_POINTS, dpi);
        let number = format!("{:.0}", self.cpu);
        let number_top = top + font.height;
        let baseline_top = number_top + number_font.ascent - font.ascent;
        let number_right = left + canvas.measure(&number, &number_font);
        let label_area = rect(left, top, right - left, font.height);
        let color = if self.cpu < HighLoadDetector::HIGH { palette.text } else { palette.warning };
        canvas.text(text::STAT_CPU.get(), font, label_area, palette.muted, Align::Left);
        canvas.text(&number, &number_font, rect(left, number_top, right - left, number_font.height), color, Align::Left);
        let unit_left = number_right + scale(2, dpi);
        canvas.text("%", font, rect(unit_left, baseline_top, right - unit_left, font.height), palette.muted, Align::Left);
        if let Some(top_process) = &self.top_process {
            let name_left = unit_left + canvas.measure("%", font) + scale(COLUMN_GAP, dpi);
            canvas.text(text::STAT_TOP_PROCESS.get(), font, label_area, palette.muted, Align::Right);
            canvas.text(top_process, font, rect(name_left, baseline_top, right - name_left, font.height), palette.text, Align::Right);
        }
    }
}

fn draw_bar(canvas: &Canvas, load: f32, left: i32, right: i32, center: i32, dpi: u32, palette: &Palette) {
    let height = scale(BAR_HEIGHT, dpi);
    let track = rect(left, center - height / 2, right - left, height);
    let filled = ((right - left) as f32 * load.clamp(0.0, 100.0) / 100.0) as i32;
    canvas.rounded(track, height / 2, palette.line);
    let color = if load < HighLoadDetector::HIGH { palette.text } else { palette.warning };
    canvas.rounded(RECT { right: left + filled.max(height), ..track }, height / 2, color);
}

fn speed(bytes_per_second: f64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes_per_second;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let number = format!("{value:.1}");
    format!("{} {}/s", number.strip_suffix(".0").unwrap_or(&number), UNITS[unit])
}

fn temperature(celsius: f32, unit: TemperatureUnit) -> String {
    let is_fahrenheit = match unit {
        TemperatureUnit::System => !uses_metric_system(),
        unit => unit == TemperatureUnit::Fahrenheit,
    };
    if is_fahrenheit { format!("{:.1}°F", celsius * 1.8 + 32.0) } else { format!("{celsius:.1}°C") }
}

fn uses_metric_system() -> bool {
    let mut value = [0u16; 2];
    unsafe { GetLocaleInfoEx(PCWSTR::null(), LOCALE_IMEASURE, Some(&mut value)) };
    value[0] != '1' as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::{Fans, Network};

    fn stats() -> Stats {
        Stats {
            cpu: 42.4,
            gpu: Some(3.0),
            memory: 94.0,
            drives: vec![('C', 87.0), ('D', 15.0), ('E', 18.0)],
            network: Some(Network { received: 4_000_000.0, sent: 365.0 }),
            top_process: Some(("qemu-system-x86_64-headless-with-a-long-name".into(), 71.3)),
            celsius: Some(66.94),
            fans: Fans { cpu: Some(4300), gpu: Some(3200) },
        }
    }

    #[test]
    fn formats_values() {
        assert_eq!([speed(365.0), speed(1024.0), speed(5735.0), speed(4e6)], ["365 B/s", "1 KB/s", "5.6 KB/s", "3.8 MB/s"]);
        assert_eq!(temperature(100.0, TemperatureUnit::Fahrenheit), "212.0°F");
        assert_eq!(temperature(66.94, TemperatureUnit::Celsius), "66.9°C");
    }

    #[test]
    fn summary_has_every_row() {
        let panel = Panel::new(&stats(), TemperatureUnit::Celsius);
        assert_eq!(panel.summary().lines().count(), 9);
        let bare = Panel::new(&Stats::default(), TemperatureUnit::Celsius);
        assert_eq!(bare.rows.len(), 1, "readings this PC doesn't have are left out");
    }

    /// Draws the pictures in the README, from made-up numbers: `cargo test pictures -- --ignored`.
    #[test]
    #[ignore]
    fn pictures() {
        crate::gfx::start();
        let stats = Stats {
            cpu: 42.0,
            gpu: Some(8.0),
            memory: 64.0,
            drives: vec![('C', 71.0), ('D', 35.0), ('E', 92.0)],
            top_process: Some(("chrome".into(), 12.4)),
            ..stats()
        };
        let panel = Panel::new(&stats, TemperatureUnit::Celsius);
        for (name, palette) in [("dark", DARK), ("light", LIGHT)] {
            let (width, height) = (scale(WIDTH, 192), panel.height(192));
            let canvas = Canvas::new(width, height);
            canvas.fill(rect(0, 0, width, height), palette.background);
            panel.draw(&canvas, width, 192, &palette);
            canvas.save(&format!("docs/images/panel_{name}.png"));
        }
    }
}
