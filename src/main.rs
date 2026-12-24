//! RunCat: a cat in the taskbar that runs faster as the PC gets busier.
#![windows_subsystem = "windows"]

mod game;
mod gfx;
mod hover;
mod menu;
mod metrics;
mod panel;
mod runner_window;
mod runners;
mod settings;
mod strings;
mod tray;
mod window;

use gfx::Image;
use menu::{Entry, Item};
use metrics::HighLoadDetector;
use panel::Panel;
use runners::{built_in_frames, with_library};
use settings::*;
use std::cell::RefCell;
use std::sync::OnceLock;
use std::time::Instant;
use strings as text;
use tray::Tray;
use windows::Win32::Foundation::*;
use windows::Win32::System::RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Shell::{NIN_POPUPOPEN, NINF_KEY};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Owned, PCWSTR, w};

const PROJECT_PAGE: &str = "https://github.com/AyushAgarwal526/runcat";
const CLASS: PCWSTR = w!("RunCat365");
const WM_TRAY: u32 = WM_APP + 1;
const WM_STATS: u32 = WM_APP + 2;
const ANIMATION_TIMER: usize = 1;
const FIRST_FRAME_INTERVAL: f64 = 200.0;

const RUNNER: u32 = 100;
const CUSTOM_RUNNER: u32 = 1000;
const THEME: u32 = 200;
const SPEED_SOURCE: u32 = 300;
const FPS_LIMIT: u32 = 400;
const TEMPERATURE_UNIT: u32 = 500;
const START_WITH_WINDOWS: u32 = 600;
const EDIT_RUNNERS: u32 = 601;
const OPEN_PROJECT: u32 = 602;
const PLAY_GAME: u32 = 603;
const EXIT: u32 = 604;
const VERSION: u32 = 605;

struct App {
    window: HWND,
    tray: Tray,
    settings: Settings,
    detector: HighLoadDetector,
    clock: Instant,
    frame_interval: f64,
    next_frame: f64,
    is_taskbar_dark: bool,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Borrows the app for a moment. Nothing inside may wait for the user, because Windows would call back in.
fn app<R>(action: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|app| app.try_borrow_mut().ok()?.as_mut().map(action))
}

fn main() {
    // One cat is enough. The .NET version uses the same name, so the two never run together.
    let mutex = unsafe { CreateMutexW(None, true, w!("_RUNCAT_MUTEX")) };
    let is_running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    let Ok(_mutex) = mutex.map(|mutex| unsafe { Owned::new(mutex) }) else { return };
    if is_running {
        return;
    }
    gfx::start();
    menu::follow_dark_mode();
    window::register(CLASS, Some(procedure), Default::default());
    let window = unsafe {
        CreateWindowExW(WS_EX_TOOLWINDOW, CLASS, w!("RunCat 365"), WS_POPUP, 0, 0, 0, 0, None, None, Some(window::instance()), None)
    };
    let Ok(window) = window else { return };
    hover::create();
    let settings = Settings::load();
    metrics::watch_gpu(settings.speed_source == SpeedSource::GPU);
    let mut app = App {
        window,
        tray: Tray::new(window, WM_TRAY),
        settings,
        detector: HighLoadDetector::default(),
        clock: Instant::now(),
        frame_interval: FIRST_FRAME_INTERVAL,
        next_frame: 0.0,
        is_taskbar_dark: is_taskbar_dark(),
    };
    app.apply_runner();
    app.tray.add();
    app.welcome();
    app.settings.save();
    APP.set(Some(app));
    unsafe {
        let _ = WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);
        SetTimer(Some(window), ANIMATION_TIMER, FIRST_FRAME_INTERVAL as u32, None);
    }
    metrics::start(window, WM_STATS);

    let mut message = MSG::default();
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        unsafe {
            if runner_window::handle().is_none_or(|dialog| !IsDialogMessageW(dialog, &message).as_bool()) {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
    APP.set(None);
}

fn is_taskbar_dark() -> bool {
    !uses_light_theme(w!("SystemUsesLightTheme"))
}

fn taskbar_created() -> u32 {
    static MESSAGE: OnceLock<u32> = OnceLock::new();
    *MESSAGE.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

impl App {
    fn apply_runner(&mut self) {
        let custom = with_library(|library| library.frames(&self.settings.custom_runner));
        let frames = if custom.is_empty() { built_in_frames(self.settings.runner) } else { custom };
        let is_dark = match self.settings.theme {
            Theme::System => self.is_taskbar_dark,
            theme => theme == Theme::Dark,
        };
        let icons = frames.iter().filter_map(|frame| if is_dark { frame.recolor(0xFFFFFF).to_icon() } else { frame.to_icon() });
        self.tray.set_icons(icons.collect());
    }

    fn welcome(&mut self) {
        if !metrics::is_cpu_available() {
            self.tray.notify(text::MESSAGE_WARNING.get(), text::MESSAGE_CPU_UNAVAILABLE.get(), true);
        } else if self.settings.is_first_launch {
            self.tray.notify("RunCat 365", text::MESSAGE_APP_LAUNCHED.get(), false);
            self.settings.is_first_launch = false;
        }
    }

    /// Aims at exact times, so the speed is right even though Windows' timer is coarse.
    fn advance(&mut self) {
        self.tray.advance();
        let now = self.clock.elapsed().as_secs_f64() * 1000.0;
        self.next_frame = (self.next_frame + self.frame_interval).max(now);
        let wait = ((self.next_frame - now) as u32).max(USER_TIMER_MINIMUM);
        unsafe { SetTimer(Some(self.window), ANIMATION_TIMER, wait, None) };
    }

    fn update(&mut self) {
        let Some(stats) = metrics::latest() else { return };
        let load = match self.settings.speed_source {
            SpeedSource::CPU => stats.cpu,
            SpeedSource::GPU => stats.gpu.unwrap_or(0.0),
            SpeedSource::Memory => stats.memory,
        };
        self.frame_interval = self.settings.fps_limit.frame_interval(load);
        self.tray.set_tip(Panel::new(&stats, self.settings.temperature_unit).summary());
        if self.detector.update(stats.cpu) {
            let top = stats.top_process.map(|(name, load)| format!("\n{}: {name} {load:.1}%", text::STAT_TOP_PROCESS.get()));
            let message = format!("{}: {:.1}%{}", text::STAT_CPU.get(), stats.cpu, top.unwrap_or_default());
            self.tray.notify(text::MESSAGE_HIGH_CPU.get(), &message, true);
        }
    }

    fn pick(&mut self, id: u32) {
        let settings = &mut self.settings;
        let choice = |first: u32| (id - first) as usize;
        match id {
            RUNNER..THEME => {
                settings.runner = Runner::ALL[choice(RUNNER)];
                settings.custom_runner.clear();
            }
            THEME..SPEED_SOURCE => settings.theme = Theme::ALL[choice(THEME)],
            SPEED_SOURCE..FPS_LIMIT => settings.speed_source = SpeedSource::ALL[choice(SPEED_SOURCE)],
            FPS_LIMIT..TEMPERATURE_UNIT => settings.fps_limit = FpsLimit::ALL[choice(FPS_LIMIT)],
            TEMPERATURE_UNIT..START_WITH_WINDOWS => settings.temperature_unit = TemperatureUnit::ALL[choice(TEMPERATURE_UNIT)],
            CUSTOM_RUNNER.. => settings.custom_runner = with_library(|library| library.names()).get(choice(CUSTOM_RUNNER)).cloned().unwrap_or_default(),
            _ => return,
        }
        settings.save();
        metrics::watch_gpu(settings.speed_source == SpeedSource::GPU);
        self.apply_runner();
        self.update();
    }
}

fn entries(settings: &Settings) -> Vec<Entry> {
    let is_dark = panel::is_dark();
    let picture = |frame: Image| Some(if is_dark { frame.recolor(0xFFFFFF) } else { frame });
    let runner = |id: u32, name: String, is_checked: bool, mut frames: Vec<Image>| {
        let picture = if frames.is_empty() { None } else { picture(frames.swap_remove(0)) };
        Entry::Item(Item { id, text: name, is_checked, is_enabled: true, picture })
    };
    let (names, custom_frames): (Vec<String>, Vec<Vec<Image>>) =
        with_library(|library| library.names().into_iter().map(|name| (name.clone(), library.frames(&name))).unzip());
    let is_custom = names.contains(&settings.custom_runner);
    let built_in = [text::RUNNER_CAT, text::RUNNER_PARROT, text::RUNNER_HORSE];
    let mut animals: Vec<Entry> = (RUNNER..).zip(Runner::ALL.iter().zip(built_in)).map(|(id, (choice, name))| {
        runner(id, name.get().to_string(), !is_custom && settings.runner == *choice, built_in_frames(*choice))
    }).collect();
    animals.push(Entry::Separator);
    animals.push(Entry::item(EDIT_RUNNERS, text::MENU_CUSTOM_RUNNERS.get()));
    animals.extend((CUSTOM_RUNNER..).zip(names.into_iter().zip(custom_frames)).map(|(id, (name, frames))| {
        let is_checked = is_custom && name == settings.custom_runner;
        runner(id, name, is_checked, frames)
    }));

    fn choices<T: PartialEq>(first: u32, all: &[T], names: Vec<String>, current: T) -> Vec<Entry> {
        (first..).zip(all.iter().zip(names)).map(|(id, (choice, name))| Entry::choice(id, name, *choice == current)).collect()
    }
    let words = |texts: &[text::Text]| texts.iter().map(|text| text.get().to_string()).collect();
    let themes = words(&[text::THEME_SYSTEM, text::THEME_LIGHT, text::THEME_DARK]);
    let mut sources = choices(SPEED_SOURCE, SpeedSource::ALL, words(&[text::STAT_CPU, text::STAT_GPU, text::STAT_MEMORY]), settings.speed_source);
    if metrics::latest().is_some_and(|stats| stats.gpu.is_none()) {
        sources.remove(1);
    }
    let limits = FpsLimit::ALL.iter().map(|limit| format!("{}fps", limit.frames())).collect();
    let units = vec![
        text::TEMPERATURE_UNIT_SYSTEM.get().to_string(),
        format!("{} (°C)", text::TEMPERATURE_UNIT_CELSIUS.get()),
        format!("{} (°F)", text::TEMPERATURE_UNIT_FAHRENHEIT.get()),
    ];
    let version = concat!("RunCat 365 v", env!("CARGO_PKG_VERSION"));
    vec![
        Entry::Panel,
        Entry::Separator,
        Entry::Submenu(text::MENU_RUNNER.get(), animals),
        Entry::Submenu(text::MENU_SETTINGS.get(), vec![
            Entry::Submenu(text::MENU_THEME.get(), choices(THEME, Theme::ALL, themes, settings.theme)),
            Entry::Submenu(text::MENU_SPEED_SOURCE.get(), sources),
            Entry::Submenu(text::MENU_FPS_LIMIT.get(), choices(FPS_LIMIT, FpsLimit::ALL, limits, settings.fps_limit)),
            Entry::Submenu(text::MENU_TEMPERATURE_UNIT.get(), choices(TEMPERATURE_UNIT, TemperatureUnit::ALL, units, settings.temperature_unit)),
            Entry::choice(START_WITH_WINDOWS, text::MENU_LAUNCH_AT_STARTUP.get(), starts_with_windows()),
            Entry::Separator,
            Entry::item(OPEN_PROJECT, text::MENU_OPEN_PROJECT_PAGE.get()),
            Entry::Item(Item { id: VERSION, text: version.to_string(), is_checked: false, is_enabled: false, picture: None }),
        ]),
        Entry::item(PLAY_GAME, text::MENU_ENDLESS_GAME.get()),
        Entry::item(EXIT, text::MENU_EXIT.get()),
    ]
}

fn icon_area_and_unit() -> Option<(RECT, TemperatureUnit)> {
    app(|app| Some((app.tray.area()?, app.settings.temperature_unit)))?
}

fn show_menu(window: HWND, at: POINT) {
    hover::hide();
    let Some(settings) = app(|app| app.settings.clone()) else { return };
    match menu::show(window, at, settings.temperature_unit, || entries(&settings)) {
        Some(START_WITH_WINDOWS) => set_starts_with_windows(!starts_with_windows()),
        Some(EDIT_RUNNERS) => runner_window::open(),
        Some(OPEN_PROJECT) => window::open(PROJECT_PAGE),
        Some(PLAY_GAME) => game::open(settings.high_score),
        Some(EXIT) => unsafe { PostQuitMessage(0) },
        Some(id) => {
            app(|app| app.pick(id));
        }
        None => {}
    }
}

fn open_task_manager() {
    let mut buffer = [0; 260];
    let length = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    window::open(&format!("{}\\taskmgr.exe", String::from_utf16_lossy(&buffer[..length])));
}

fn save_high_score(score: u32) {
    app(|app| {
        app.settings.high_score = score;
        app.settings.save();
    });
}

/// A runner of the user's was saved or deleted. If it is the one that is running, show that.
fn runner_changed(name: &str) {
    app(|app| {
        if app.settings.custom_runner == name {
            if !with_library(|library| library.contains(name)) {
                app.settings.custom_runner.clear();
                app.settings.save();
            }
            app.apply_runner();
        }
    });
}

extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_TRAY => match l.0 as u32 & 0xFFFF {
            WM_CONTEXTMENU | NIN_KEYSELECT => show_menu(window, window::point(LPARAM(w.0 as isize))),
            WM_LBUTTONDBLCLK => open_task_manager(),
            WM_MOUSEMOVE | NIN_POPUPOPEN => hover::start(),
            _ => {}
        },
        WM_TIMER => {
            app(|app| app.advance());
        }
        WM_STATS => {
            app(|app| app.update());
            hover::refresh();
            menu::refresh();
        }
        WM_MEASUREITEM => menu::measure(l),
        WM_DRAWITEM => menu::draw(l),
        WM_ENTERIDLE if w.0 as u32 == MSGF_MENU => menu::remember_window(HWND(l.0 as _)),
        WM_SETTINGCHANGE => {
            app(|app| {
                if app.is_taskbar_dark != is_taskbar_dark() {
                    app.is_taskbar_dark = !app.is_taskbar_dark;
                    app.apply_runner();
                }
            });
        }
        WM_WTSSESSION_CHANGE => match w.0 as u32 {
            WTS_SESSION_LOCK => drop(unsafe { KillTimer(Some(window), ANIMATION_TIMER) }),
            WTS_SESSION_UNLOCK => {
                app(|app| app.advance());
            }
            _ => {}
        },
        WM_ENDSESSION | WM_CLOSE => unsafe { PostQuitMessage(0) },
        _ if message == taskbar_created() => {
            app(|app| app.tray.add());
        }
        _ => return unsafe { DefWindowProcW(window, message, w, l) },
    }
    LRESULT(0)
}

const NIN_KEYSELECT: u32 = WM_USER | NINF_KEY;
