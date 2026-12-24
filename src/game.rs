//! Endless Game: jump over the sprouts.

use crate::gfx::{Align, Canvas, Font, Image, rect, scale};
use crate::panel::is_dark;
use crate::strings as text;
use crate::window;
use std::cell::RefCell;
use std::time::{SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::InvalidateRect;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_SPACE;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

const CLASS: PCWSTR = w!("RunCatGame");
const WIDTH: i32 = 600;
const HEIGHT: i32 = 250;
const TICK_MILLISECONDS: u32 = 100;
const VISIBLE_ROADS: usize = 20;
const FIRST_COUNTER: u32 = 17;
const MAX_SCORE: u32 = 999;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Road {
    Flat,
    Hill,
    Crater,
    Sprout,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Status {
    New,
    Playing,
    Over,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Cat {
    Running(usize),
    Jumping(usize),
}

impl Cat {
    /// The places on the road where a sprout would touch the cat.
    fn touched(self) -> &'static [usize] {
        const RUNNING: [&[usize]; 5] = [&[5, 6, 7], &[5, 6], &[5, 6], &[5], &[5, 7]];
        const JUMPING: [&[usize]; 10] = [&[5, 6, 7], &[5, 6], &[5, 6], &[5, 6], &[5, 6], &[5], &[], &[], &[], &[7]];
        match self {
            Self::Running(frame) => RUNNING[frame],
            Self::Jumping(frame) => JUMPING[frame],
        }
    }

    fn next(self, is_jump_requested: &mut bool) -> Self {
        match self {
            Self::Running(4) if std::mem::take(is_jump_requested) => Self::Jumping(0),
            Self::Running(frame) => Self::Running((frame + 1) % 5),
            Self::Jumping(9) if std::mem::take(is_jump_requested) => Self::Jumping(0),
            Self::Jumping(9) => Self::Running(0),
            Self::Jumping(frame) => Self::Jumping(frame + 1),
        }
    }
}

struct Game {
    status: Status,
    cat: Cat,
    roads: Vec<Road>,
    counter: u32,
    limit: u32,
    score: u32,
    high_score: u32,
    is_new_record: bool,
    is_jump_requested: bool,
    random: u64,
}

impl Game {
    fn new(high_score: u32, seed: u64) -> Self {
        let mut game = Self {
            status: Status::New,
            cat: Cat::Running(0),
            roads: Vec::new(),
            counter: FIRST_COUNTER,
            limit: 5,
            score: 0,
            high_score,
            is_new_record: false,
            is_jump_requested: false,
            random: seed | 1,
        };
        game.reset();
        game
    }

    fn reset(&mut self) {
        self.counter = FIRST_COUNTER;
        self.is_jump_requested = false;
        self.score = 0;
        self.cat = Cat::Running(0);
        self.roads.retain(|road| *road != Road::Sprout);
        while self.roads.len() < VISIBLE_ROADS {
            self.add_ground();
        }
    }

    fn random(&mut self, limit: u64) -> u64 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        self.random % limit
    }

    fn add_ground(&mut self) {
        let road = [Road::Flat, Road::Hill, Road::Crater][self.random(3) as usize];
        self.roads.push(road);
    }

    fn press_space(&mut self) {
        if self.status == Status::Playing {
            self.is_jump_requested = true;
        } else {
            self.reset();
            self.status = Status::Playing;
        }
    }

    /// Moves everything one step. Returns a new record to save, if this step ended the game with one.
    fn tick(&mut self) -> Option<u32> {
        if self.status != Status::Playing {
            return None;
        }
        if self.cat.touched().iter().any(|place| self.roads[*place] == Road::Sprout) {
            self.status = Status::Over;
            self.is_new_record = self.score > self.high_score;
            self.high_score = self.high_score.max(self.score);
            return self.is_new_record.then_some(self.score);
        }
        if self.roads.remove(0) == Road::Sprout {
            self.score = (self.score + 1).min(MAX_SCORE);
        }
        self.counter = if self.counter > 0 { self.counter - 1 } else { self.limit - 1 };
        if self.counter == 0 {
            let value = self.random(27);
            let sprouts = [3, 9, 27].iter().filter(|step| value.is_multiple_of(**step)).count();
            self.roads.extend(std::iter::repeat_n(Road::Sprout, sprouts));
            self.limit = if sprouts == 0 { 5 } else { 10 };
        }
        if self.roads.len() < VISIBLE_ROADS {
            self.add_ground();
        }
        self.cat = self.cat.next(&mut self.is_jump_requested);
        None
    }
}

macro_rules! pictures {
    ($($name:literal)+) => { [$(include_bytes!(concat!("../assets/game/", $name, ".png")) as &[u8]),+] };
}

struct View {
    window: HWND,
    game: Game,
    is_dark: bool,
    running: Vec<Image>,
    jumping: Vec<Image>,
    roads: Vec<Image>,
}

thread_local! {
    static VIEW: RefCell<Option<View>> = const { RefCell::new(None) };
}

pub fn open(high_score: u32) {
    if let Some(window) = VIEW.with_borrow(|view| view.as_ref().map(|view| view.window)) {
        let _ = unsafe { SetForegroundWindow(window) };
        return;
    }
    window::register(CLASS, Some(procedure), CS_HREDRAW | CS_VREDRAW);
    let is_dark = is_dark();
    let load = |pictures: &[&[u8]]| -> Vec<Image> {
        let pictures = pictures.iter().filter_map(|bytes| Image::from_png(bytes));
        pictures.map(|image| if is_dark { image.recolor(0xFFFFFF) } else { image }).collect()
    };
    let running = load(&pictures!("cat_running_0" "cat_running_1" "cat_running_2" "cat_running_3" "cat_running_4"));
    let jumping = load(&pictures!("cat_jumping_0" "cat_jumping_1" "cat_jumping_2" "cat_jumping_3" "cat_jumping_4" "cat_jumping_5" "cat_jumping_6" "cat_jumping_7" "cat_jumping_8" "cat_jumping_9"));
    let roads = load(&pictures!("road_flat" "road_hill" "road_crater" "road_sprout"));
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |time| time.as_nanos() as u64);
    let game = Game::new(high_score, seed);
    if let Some(window) = window::open_dialog(CLASS, text::WINDOW_ENDLESS_GAME.get(), WIDTH, HEIGHT, is_dark) {
        VIEW.set(Some(View { window, game, is_dark, running, jumping, roads }));
        unsafe { SetTimer(Some(window), 1, TICK_MILLISECONDS, None) };
    }
}

extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_TIMER => {
            let record = VIEW.with_borrow_mut(|view| view.as_mut()?.game.tick());
            if let Some(record) = record {
                crate::save_high_score(record);
            }
            let _ = unsafe { InvalidateRect(Some(window), None, false) };
        }
        WM_KEYDOWN if w.0 == VK_SPACE.0 as usize => VIEW.with_borrow_mut(|view| {
            if let Some(view) = view {
                view.game.press_space();
            }
        }),
        WM_PAINT => VIEW.with_borrow(|view| {
            Canvas::paint(window, |canvas| {
                if let Some(view) = view {
                    view.draw(canvas, unsafe { GetDpiForWindow(window) });
                }
            })
        }),
        WM_ERASEBKGND => return LRESULT(1),
        WM_DESTROY => VIEW.set(None),
        _ => return unsafe { DefWindowProcW(window, message, w, l) },
    }
    LRESULT(0)
}

impl View {
    fn draw(&self, canvas: &Canvas, dpi: u32) {
        let area = |left, top, width, height| rect(scale(left, dpi), scale(top, dpi), scale(width, dpi), scale(height, dpi));
        let (background, color) = if self.is_dark { (0x5A5A5A, 0xFFFFFF) } else { (0xDCDCDC, 0x000000) };
        let game = &self.game;
        canvas.fill(area(0, 0, WIDTH, HEIGHT), background);
        let score = if game.status == Status::Over { format!("HI {:03}  {:03}", game.high_score, game.score) } else { format!("{:03}", game.score) };
        canvas.text(&score, &Font::menu(15.0, dpi), area(20, 0, 560, 50), color, Align::Right);
        for (index, road) in game.roads.iter().take(VISIBLE_ROADS).enumerate() {
            if let Some(image) = self.roads.get(*road as usize) {
                canvas.image(image, area(index as i32 * 30, 200, 30, 50));
            }
        }
        let cat = match game.cat {
            Cat::Running(frame) => self.running.get(frame),
            Cat::Jumping(frame) => self.jumping.get(frame),
        };
        if let Some(cat) = cat {
            canvas.image(cat, area(120, 130, 120, 100));
        }
        if game.status != Status::Playing {
            canvas.fill_with_alpha(area(0, 0, WIDTH, HEIGHT), 0, 77);
            let mut message = text::GAME_PRESS_SPACE_TO_PLAY.get().to_string();
            if game.status == Status::Over {
                let result = if game.is_new_record { format!("{}!!", text::GAME_NEW_RECORD.get()) } else { text::GAME_GAME_OVER.get().to_string() };
                message = format!("{result}\n{message}");
            }
            canvas.lines(&message, &Font::menu(16.0, dpi), area(0, 95, WIDTH, 100), 0xFFFFFF);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_perfect_player_scores_and_a_lazy_one_loses() {
        let play = |is_jumping: bool| {
            let mut game = Game::new(3, 42);
            game.press_space();
            let mut record = None;
            for _ in 0..5000 {
                // A sprout this far ahead reaches the cat when it is highest.
                game.is_jump_requested |= is_jumping && game.roads[8..16].contains(&Road::Sprout);
                record = record.or(game.tick());
            }
            (game.status, game.score, record)
        };
        let (status, score, record) = play(false);
        assert_eq!((status, score, record), (Status::Over, 0, None));
        assert!(play(true).1 > 0);
    }

    #[test]
    fn a_record_is_reported_once() {
        let mut game = Game::new(3, 7);
        game.press_space();
        game.score = 7;
        game.roads[5] = Road::Sprout;
        assert_eq!((game.tick(), game.tick()), (Some(7), None));
        assert!(game.is_new_record);
        game.press_space();
        assert!(game.status == Status::Playing && game.score == 0 && !game.roads.contains(&Road::Sprout));
    }
}
