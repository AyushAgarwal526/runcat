//! The animals that run: three built in, and any the user made from their own pictures.

use crate::gfx::Image;
use crate::settings::{Runner, data_folder, write_atomically};
use std::cell::RefCell;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use windows::Data::Json::{IJsonValue, JsonArray, JsonObject, JsonValue};
use windows::core::{HSTRING, Interface};

pub const MIN_FRAMES: usize = 2;
pub const MAX_FRAMES: usize = 30;
const MAX_FRAME_HEIGHT: i32 = 32;
const FRAME_WIDTHS: std::ops::RangeInclusive<i32> = 10..=32;

macro_rules! frames {
    ($name:literal: $($index:literal)+) => {
        &[$(include_bytes!(concat!("../assets/runners/", $name, "/", $name, "_", $index, ".png"))),+]
    };
}

pub fn built_in_frames(runner: Runner) -> Vec<Image> {
    let frames: &[&[u8]] = match runner {
        Runner::Cat => frames!("cat": 0 1 2 3 4),
        Runner::Parrot => frames!("parrot": 0 1 2 3 4 5 6 7 8 9),
        Runner::Horse => frames!("horse": 0 1 2 3 4),
    };
    frames.iter().filter_map(|bytes| Image::from_png(bytes)).collect()
}

#[derive(Clone, PartialEq, Debug)]
struct Profile {
    name: String,
    files: Vec<String>,
}

thread_local! {
    static LIBRARY: RefCell<Option<Library>> = const { RefCell::new(None) };
}

pub fn with_library<R>(action: impl FnOnce(&mut Library) -> R) -> R {
    LIBRARY.with_borrow_mut(|library| action(library.get_or_insert_with(Library::open)))
}

/// The user's own runners, in the same files the .NET version used.
pub struct Library {
    folder: PathBuf,
    profiles: Vec<Profile>,
}

impl Library {
    fn open() -> Self {
        Self::open_in(data_folder().join("CustomRunners"))
    }

    fn open_in(folder: PathBuf) -> Self {
        let json = std::fs::read_to_string(folder.join("profiles.json")).unwrap_or_default();
        Self { folder, profiles: parse_profiles(&json) }
    }

    pub fn names(&self) -> Vec<String> {
        self.profiles.iter().map(|profile| profile.name.clone()).collect()
    }

    pub fn contains(&self, name: &str) -> bool {
        self.find(name).is_some()
    }

    pub fn frames(&self, name: &str) -> Vec<Image> {
        let files = self.find(name).map(|profile| profile.files.as_slice()).unwrap_or_default();
        let folder = self.folder.join(folder_name(name));
        files.iter().filter_map(|file| Image::from_png(&std::fs::read(folder.join(file)).ok()?)).collect()
    }

    /// Writes the new frames first and removes the old ones last, so a failure never loses a runner.
    pub fn save(&mut self, name: &str, frames: &[Image]) -> bool {
        if name.trim().is_empty() || !(MIN_FRAMES..=MAX_FRAMES).contains(&frames.len()) {
            return false;
        }
        let folder = self.folder.join(folder_name(name));
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_nanos());
        let profile = Profile { name: name.to_string(), files: (0..frames.len()).map(|index| format!("frame_{stamp}_{index}.png")).collect() };
        let previous = self.find(name).cloned();
        let mut profiles: Vec<Profile> = self.profiles.iter().filter(|other| Some(*other) != previous.as_ref()).cloned().collect();
        profiles.push(profile.clone());
        let is_saved = std::fs::create_dir_all(&folder).is_ok()
            && frames.iter().zip(&profile.files).all(|(frame, file)| {
                fitted(frame).to_png().is_some_and(|bytes| std::fs::write(folder.join(file), bytes).is_ok())
            })
            && self.write(&profiles);
        if is_saved {
            self.profiles = profiles;
        }
        if let Some(unused) = if is_saved { previous } else { Some(profile) } {
            unused.files.iter().for_each(|file| drop(std::fs::remove_file(folder.join(file))));
        }
        is_saved
    }

    pub fn delete(&mut self, name: &str) {
        if self.contains(name) {
            let folder = folder_name(name);
            self.profiles.retain(|profile| folder_name(&profile.name) != folder);
            self.write(&self.profiles);
            let _ = std::fs::remove_dir_all(self.folder.join(folder));
        }
    }

    fn find(&self, name: &str) -> Option<&Profile> {
        let folder = folder_name(name);
        self.profiles.iter().find(|profile| folder_name(&profile.name) == folder)
    }

    fn write(&self, profiles: &[Profile]) -> bool {
        to_json(profiles).is_ok_and(|json| write_atomically(&self.folder.join("profiles.json"), json.as_bytes()).is_ok())
    }
}

fn fitted(frame: &Image) -> Image {
    if frame.height() <= MAX_FRAME_HEIGHT && FRAME_WIDTHS.contains(&frame.width()) {
        return frame.resized(frame.width(), frame.height());
    }
    let width = frame.width() * MAX_FRAME_HEIGHT / frame.height();
    frame.resized(width.clamp(*FRAME_WIDTHS.start(), *FRAME_WIDTHS.end()), MAX_FRAME_HEIGHT)
}

/// A name that is always one folder directly inside the library, never a path that leads out of it.
fn folder_name(name: &str) -> String {
    let is_forbidden = |c: char| c < ' ' || "\"<>|:*?\\/".contains(c);
    let mut folder: String = name.chars().map(|c| if is_forbidden(c) { '_' } else { c }).collect();
    if folder.is_empty() || folder.ends_with(['.', ' ']) {
        folder.push('_');
    }
    folder.to_lowercase()
}

/// Entries that are broken, or whose files point somewhere else, are skipped.
fn parse_profiles(json: &str) -> Vec<Profile> {
    let Ok(entries) = JsonArray::Parse(&HSTRING::from(json)) else { return Vec::new() };
    let profile = |entry: IJsonValue| {
        let entry = entry.GetObject().ok()?;
        let name = entry.GetNamedString(&HSTRING::from("name")).ok()?.to_string_lossy();
        let files = entry.GetNamedArray(&HSTRING::from("frameFileNames")).ok()?;
        let files: Option<Vec<String>> = (0..files.Size().ok()?).map(|index| Some(files.GetStringAt(index).ok()?.to_string_lossy())).collect();
        let files = files?;
        let is_plain = |file: &String| !file.is_empty() && file != "." && file != ".." && !file.contains(['/', '\\', ':']);
        (!name.trim().is_empty() && files.iter().all(is_plain)).then_some(Profile { name, files })
    };
    (0..entries.Size().unwrap_or(0)).filter_map(|index| profile(entries.GetAt(index).ok()?)).collect()
}

fn to_json(profiles: &[Profile]) -> windows::core::Result<String> {
    let entries = JsonArray::new()?;
    for profile in profiles {
        let files = JsonArray::new()?;
        for file in &profile.files {
            files.Append(&JsonValue::CreateStringValue(&HSTRING::from(file))?.cast::<IJsonValue>()?)?;
        }
        let entry = JsonObject::new()?;
        entry.SetNamedValue(&HSTRING::from("name"), &JsonValue::CreateStringValue(&HSTRING::from(&profile.name))?)?;
        entry.SetNamedValue(&HSTRING::from("frameFileNames"), &files)?;
        entries.Append(&entry.cast::<IJsonValue>()?)?;
    }
    Ok(entries.Stringify()?.to_string_lossy())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;

    fn library(test: &str) -> (PathBuf, Library) {
        crate::gfx::start();
        let root = std::env::temp_dir().join(format!("runcat_{test}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("app/runners")).unwrap();
        (root.clone(), Library::open_in(root.join("app/runners")))
    }

    fn frames() -> Vec<Image> {
        built_in_frames(Runner::Cat)
    }

    #[test]
    fn every_runner_stays_in_its_own_folder() {
        let (root, mut library) = library("names");
        for name in ["..", ".", "...", "a/../../b", "c:\\x", "  "] {
            library.save(name, &frames());
            library.delete(name);
            assert!(root.join("app/runners").exists(), "{name}");
        }
        assert!(library.save("a?b", &frames()) && library.contains("a*b"), "names that share a folder are the same runner");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_failed_save_keeps_the_old_runner() {
        let (root, mut library) = library("failure");
        assert!(library.save("Tom", &frames()));
        let lock = std::fs::OpenOptions::new().read(true).share_mode(0).open(root.join("app/runners/profiles.json")).unwrap();
        assert!(!library.save("tom", &frames()[..2]));
        drop(lock);
        assert_eq!(Library::open_in(root.join("app/runners")).frames("TOM").len(), 5);
        assert!(library.save("tom", &library.frames("Tom")), "a runner can be saved again from its own frames");
        assert_eq!(std::fs::read_dir(root.join("app/runners/tom")).unwrap().count(), 5, "old frames are removed");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn skips_broken_and_hostile_profiles() {
        let json = r#"[null, 5, {"name": null}, {"name": "x", "frameFileNames": null}, {"name": "evil", "frameFileNames": ["C:\\a.txt"]},
            {"name": "evil", "frameFileNames": ["..\\a.txt"]}, {"name": "good", "frameFileNames": ["frame_0.png"]}]"#;
        let good = Profile { name: "good".into(), files: vec!["frame_0.png".into()] };
        assert_eq!(parse_profiles(json), std::slice::from_ref(&good));
        assert_eq!(parse_profiles(&to_json(std::slice::from_ref(&good)).unwrap()), [good]);
        assert!(parse_profiles("not json").is_empty());
    }

    #[test]
    fn frames_are_made_to_fit() {
        crate::gfx::start();
        let size = |width, height| { let image = fitted(&frames()[0].resized(width, height)); (image.width(), image.height()) };
        assert_eq!([size(32, 32), size(64, 64), size(400, 100), size(4, 200)], [(32, 32), (32, 32), (32, 32), (10, 32)]);
    }
}
