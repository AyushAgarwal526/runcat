//! What the user chose, kept in a small text file, and whether the app starts with Windows.

use std::path::{Path, PathBuf};
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::{FOLDERID_LocalAppData, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
use windows::core::{HSTRING, PCWSTR, w};

const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const RUN_VALUE: PCWSTR = w!("RunCat 365");

/// A choice from a fixed list, with the name it is saved under.
macro_rules! choice {
    ($name:ident { $($variant:ident),+ }) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
        #[allow(clippy::upper_case_acronyms)]
        pub enum $name { #[default] $($variant),+ }

        impl $name {
            pub const ALL: &[Self] = &[$(Self::$variant),+];

            fn name(self) -> &'static str {
                match self { $(Self::$variant => stringify!($variant)),+ }
            }

            fn parse(text: &str) -> Self {
                Self::ALL.iter().copied().find(|choice| choice.name() == text).unwrap_or_default()
            }
        }
    };
}

choice!(Runner { Cat, Parrot, Horse });
choice!(Theme { System, Light, Dark });
choice!(SpeedSource { CPU, GPU, Memory });
choice!(FpsLimit { FPS40, FPS30, FPS20, FPS10 });
choice!(TemperatureUnit { System, Celsius, Fahrenheit });

impl FpsLimit {
    pub fn frames(self) -> f32 {
        match self {
            Self::FPS40 => 40.0,
            Self::FPS30 => 30.0,
            Self::FPS20 => 20.0,
            Self::FPS10 => 10.0,
        }
    }

    /// Milliseconds per frame, from 2 frames a second when idle to the limit at full load.
    pub fn frame_interval(self, load: f32) -> f64 {
        const IDLE_FRAMES: f64 = 2.0;
        1000.0 / (IDLE_FRAMES + load.clamp(0.0, 100.0) as f64 / 100.0 * (self.frames() as f64 - IDLE_FRAMES))
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub runner: Runner,
    pub custom_runner: String,
    pub theme: Theme,
    pub speed_source: SpeedSource,
    pub fps_limit: FpsLimit,
    pub temperature_unit: TemperatureUnit,
    pub is_first_launch: bool,
    pub high_score: u32,
}

impl Settings {
    pub fn load() -> Self {
        let text = std::fs::read(settings_path()).ok().map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
        match text {
            Some(text) => Self::parse(|name| text.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix('=')).map(str::to_string)),
            None => Self::from_previous_version().unwrap_or_else(|| Self::parse(|_| None)),
        }
    }

    pub fn save(&self) {
        let text = format!(
            "Runner={}\nCustomRunnerName={}\nTheme={}\nSpeedSource={}\nFPSMaxLimit={}\nTemperatureUnit={}\nFirstLaunch={}\nHighScore={}\n",
            self.runner.name(),
            self.custom_runner,
            self.theme.name(),
            self.speed_source.name(),
            self.fps_limit.name(),
            self.temperature_unit.name(),
            if self.is_first_launch { "True" } else { "False" },
            self.high_score,
        );
        let _ = write_atomically(&settings_path(), text.as_bytes());
    }

    fn parse(find: impl Fn(&str) -> Option<String>) -> Self {
        let find = |name: &str| find(name).unwrap_or_default();
        Self {
            runner: Runner::parse(&find("Runner")),
            custom_runner: find("CustomRunnerName"),
            theme: Theme::parse(&find("Theme")),
            speed_source: SpeedSource::parse(&find("SpeedSource")),
            fps_limit: FpsLimit::parse(&find("FPSMaxLimit")),
            temperature_unit: TemperatureUnit::parse(&find("TemperatureUnit")),
            is_first_launch: find("FirstLaunch") != "False",
            high_score: find("HighScore").parse().unwrap_or(0),
        }
    }

    /// The .NET version kept its settings in an XML file, in a folder named after where the app was.
    fn from_previous_version() -> Option<Self> {
        let folders = std::fs::read_dir(local_app_data().join("Studio_Kyome")).ok()?.flatten();
        let versions = folders.filter_map(|folder| std::fs::read_dir(folder.path()).ok()).flat_map(|versions| versions.flatten());
        let newest = versions
            .map(|version| version.path().join("user.config"))
            .filter_map(|path| Some((std::fs::metadata(&path).ok()?.modified().ok()?, path)))
            .max()?;
        let xml = std::fs::read_to_string(newest.1).ok()?;
        Some(Self::parse(|name| xml_setting(&xml, name)))
    }
}

fn xml_setting(xml: &str, name: &str) -> Option<String> {
    let setting = &xml[xml.find(&format!("<setting name=\"{name}\""))?..];
    let setting = &setting[..setting.find("</setting>")?];
    let value = setting.split_once("<value>")?.1.split_once("</value>")?.0;
    Some(value.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&amp;", "&"))
}

pub fn data_folder() -> PathBuf {
    local_app_data().join("RunCat365")
}

fn settings_path() -> PathBuf {
    data_folder().join("settings.ini")
}

fn local_app_data() -> PathBuf {
    unsafe {
        let Ok(path) = SHGetKnownFolderPath(&FOLDERID_LocalAppData, KF_FLAG_DEFAULT, None) else {
            return std::env::temp_dir();
        };
        let folder = path.to_string().map_or_else(|_| std::env::temp_dir(), PathBuf::from);
        windows::Win32::System::Com::CoTaskMemFree(Some(path.0.cast()));
        folder
    }
}

/// Never leaves a half-written file behind, even if the PC loses power.
pub fn write_atomically(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let temporary = path.with_extension("tmp");
    let mut file = std::fs::File::create(&temporary)?;
    std::io::Write::write_all(&mut file, bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&temporary, path)
}

pub fn starts_with_windows() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE, RRF_RT_REG_SZ, None, None, None) }.is_ok()
}

pub fn set_starts_with_windows(is_enabled: bool) {
    unsafe {
        if !is_enabled {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE);
        } else if let Ok(path) = std::env::current_exe() {
            let command = HSTRING::from(format!("\"{}\"", path.display()));
            let size = 2 * (command.len() as u32 + 1);
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE, REG_SZ.0, Some(command.as_ptr().cast()), size);
        }
    }
}

/// One of the two Windows colour settings: `SystemUsesLightTheme` for the taskbar, `AppsUseLightTheme` for windows.
pub fn uses_light_theme(name: PCWSTR) -> bool {
    let (mut value, mut size) = (1u32, 4u32);
    let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let _ = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_REG_DWORD, None, Some((&raw mut value).cast()), Some(&mut size)) };
    value != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_speed_up_with_every_percent() {
        for limit in FpsLimit::ALL {
            let intervals: Vec<f64> = (0..=100).map(|load| limit.frame_interval(load as f32)).collect();
            assert!(intervals.windows(2).all(|pair| pair[1] < pair[0]));
            assert_eq!(intervals[0], 500.0);
            assert!((1000.0 / intervals[100] - limit.frames() as f64).abs() < 0.01);
        }
    }

    #[test]
    fn imports_the_previous_settings() {
        let xml = r#"<setting name="FPSMaxLimit" serializeAs="String"><value>FPS20</value></setting>
            <setting name="Theme" serializeAs="String"><value /></setting>
            <setting name="CustomRunnerName" serializeAs="String"><value>Tom &amp; Jerry</value></setting>
            <setting name="FirstLaunch" serializeAs="String"><value>False</value></setting>"#;
        let settings = Settings::parse(|name| xml_setting(xml, name));
        assert_eq!(settings.fps_limit, FpsLimit::FPS20);
        assert_eq!(settings.theme, Theme::System);
        assert_eq!(settings.custom_runner, "Tom & Jerry");
        assert!(!settings.is_first_launch);
    }

    #[test]
    fn damaged_settings_become_defaults() {
        let settings = Settings::parse(|_| Some("\0\0garbage".to_string()));
        assert_eq!((settings.runner, settings.fps_limit, settings.high_score), (Runner::Cat, FpsLimit::FPS40, 0));
    }
}
