//! Reads how busy the PC is, once a second on its own thread.

use std::collections::{HashMap, VecDeque};
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation};
use windows::Win32::Foundation::{FILETIME, GENERIC_READ, HANDLE, HWND, LPARAM, STATUS_INFO_LENGTH_MISMATCH, WPARAM};
use windows::Win32::NetworkManagement::IpHelper::{GetBestInterface, GetIfEntry2, MIB_IF_ROW2};
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Performance::*;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{HSTRING, Owned, PCWSTR, w};

/// Memory, drives, network, processes, temperature and fans are read on every fifth sample.
const SLOW_SAMPLE_INTERVAL: u32 = 5;
const AVERAGED_SAMPLES: usize = 5;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Stats {
    pub cpu: f32,
    pub gpu: Option<f32>,
    pub memory: f32,
    pub drives: Vec<(char, f32)>,
    pub network: Option<Network>,
    pub top_process: Option<(String, f32)>,
    pub celsius: Option<f32>,
    pub fans: Fans,
}

/// Bytes per second.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Network {
    pub received: f64,
    pub sent: f64,
}

/// Revolutions per minute.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Fans {
    pub cpu: Option<u32>,
    pub gpu: Option<u32>,
}

static STATS: Mutex<Option<Stats>> = Mutex::new(None);
static IS_GPU_WATCHED: AtomicBool = AtomicBool::new(false);

pub fn latest() -> Option<Stats> {
    STATS.lock().ok()?.clone()
}

/// The GPU costs the most to read, so it is read every second only while it drives the cat.
pub fn watch_gpu(is_watched: bool) {
    IS_GPU_WATCHED.store(is_watched, Ordering::Relaxed);
}

pub fn start(window: HWND, message: u32) {
    let window = window.0 as isize;
    std::thread::spawn(move || {
        let mut monitor = Monitor::new();
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let stats = monitor.sample();
            if let Ok(mut latest) = STATS.lock() {
                *latest = Some(stats);
            }
            let _ = unsafe { PostMessageW(Some(HWND(window as *mut c_void)), message, WPARAM(0), LPARAM(0)) };
        }
    });
}

struct Monitor {
    count: u32,
    stats: Stats,
    cpu: Cpu,
    gpu: Counter,
    gpu_samples: VecDeque<f32>,
    temperature: Counter,
    network: NetworkMeter,
    processes: Processes,
    fans: Option<Owned<HANDLE>>,
}

impl Monitor {
    fn new() -> Self {
        Self {
            count: 0,
            stats: Stats::default(),
            cpu: Cpu::new(),
            gpu: Counter::new(w!(r"\GPU Engine(*engtype_3D)\Utilization Percentage")),
            gpu_samples: VecDeque::new(),
            temperature: Counter::new(w!(r"\Thermal Zone Information(*)\Temperature")),
            network: NetworkMeter::default(),
            processes: Processes::default(),
            fans: open_fan_driver(),
        }
    }

    fn sample(&mut self) -> Stats {
        let is_slow = self.count.is_multiple_of(SLOW_SAMPLE_INTERVAL);
        let is_gpu_watched = IS_GPU_WATCHED.load(Ordering::Relaxed);
        self.count = self.count.wrapping_add(1);
        self.stats.cpu = self.cpu.read();
        if is_slow || is_gpu_watched {
            if let Some(load) = self.gpu.read().into_iter().reduce(f32::max) {
                self.gpu_samples.push_back(load.clamp(0.0, 100.0));
            }
            while self.gpu_samples.len() > if is_gpu_watched { AVERAGED_SAMPLES } else { 1 } {
                self.gpu_samples.pop_front();
            }
            self.stats.gpu = self.gpu_samples.iter().copied().reduce(f32::max);
        }
        if is_slow {
            self.stats.memory = memory_load();
            self.stats.drives = drives();
            self.stats.network = self.network.read();
            self.stats.top_process = self.processes.busiest();
            self.stats.celsius = hottest(&self.temperature.read());
            self.stats.fans = self.fans.as_ref().map(|driver| read_fans(**driver)).unwrap_or_default();
        }
        self.stats.clone()
    }
}

struct Cpu {
    last: (u64, u64),
    samples: VecDeque<f32>,
}

impl Cpu {
    fn new() -> Self {
        Self { last: cpu_times().unwrap_or_default(), samples: VecDeque::new() }
    }

    fn read(&mut self) -> f32 {
        if let Some((idle, total)) = cpu_times() {
            let elapsed = total.saturating_sub(self.last.1);
            if elapsed > 0 {
                let idle_share = idle.saturating_sub(self.last.0) as f32 / elapsed as f32;
                self.samples.push_back((100.0 * (1.0 - idle_share)).clamp(0.0, 100.0));
                self.last = (idle, total);
            }
        }
        if self.samples.len() > AVERAGED_SAMPLES {
            self.samples.pop_front();
        }
        self.samples.iter().sum::<f32>() / self.samples.len().max(1) as f32
    }
}

pub fn is_cpu_available() -> bool {
    cpu_times().is_some()
}

/// Idle and total time of all processors. Windows counts idle time as kernel time.
fn cpu_times() -> Option<(u64, u64)> {
    let (mut idle, mut kernel, mut user) = <(FILETIME, FILETIME, FILETIME)>::default();
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.ok()?;
    let ticks = |time: FILETIME| (time.dwHighDateTime as u64) << 32 | time.dwLowDateTime as u64;
    Some((ticks(idle), ticks(kernel) + ticks(user)))
}

/// One performance counter, read for every instance that matches its path.
struct Counter {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
}

impl Counter {
    fn new(path: PCWSTR) -> Self {
        let mut result = Self { query: PDH_HQUERY::default(), counter: PDH_HCOUNTER::default() };
        unsafe {
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut result.query) == 0 {
                PdhAddEnglishCounterW(result.query, path, 0, &mut result.counter);
                PdhCollectQueryData(result.query);
            }
        }
        result
    }

    fn read(&mut self) -> Vec<f32> {
        let (mut size, mut count) = (0, 0);
        unsafe {
            if PdhCollectQueryData(self.query) != 0
                || PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_DOUBLE, &mut size, &mut count, None) != PDH_MORE_DATA
            {
                return Vec::new();
            }
            let mut items = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); size as usize / size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>() + 1];
            if PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_DOUBLE, &mut size, &mut count, Some(items.as_mut_ptr())) != 0 {
                return Vec::new();
            }
            let is_valid = |item: &&PDH_FMT_COUNTERVALUE_ITEM_W| item.FmtValue.CStatus <= PDH_CSTATUS_NEW_DATA;
            items[..count as usize].iter().filter(is_valid).map(|item| item.FmtValue.Anonymous.doubleValue as f32).collect()
        }
    }
}

fn hottest(kelvins: &[f32]) -> Option<f32> {
    kelvins.iter().map(|kelvin| kelvin - 273.15).filter(|celsius| (-50.0..=150.0).contains(celsius)).reduce(f32::max)
}

fn memory_load() -> f32 {
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let _ = unsafe { GlobalMemoryStatusEx(&mut status) };
    status.dwMemoryLoad as f32
}

/// Internal and plugged-in drives. A network drive that is gone would block for seconds, so those are left out.
fn drives() -> Vec<(char, f32)> {
    let mask = unsafe { GetLogicalDrives() };
    ('A'..='Z').enumerate().filter(|(index, _)| mask >> index & 1 == 1).filter_map(|(_, letter)| Some((letter, drive_load(letter)?))).collect()
}

fn drive_load(letter: char) -> Option<f32> {
    const REMOVABLE: u32 = 2;
    const FIXED: u32 = 3;
    let root = HSTRING::from(format!("{letter}:\\"));
    let (mut free, mut total) = (0, 0);
    unsafe {
        if !matches!(GetDriveTypeW(&root), REMOVABLE | FIXED) {
            return None;
        }
        GetDiskFreeSpaceExW(&root, Some(&mut free), Some(&mut total), None).ok()?;
    }
    (total > 0).then(|| 100.0 * total.saturating_sub(free) as f32 / total as f32)
}

#[derive(Default)]
struct NetworkMeter {
    last: Option<(u32, u64, u64, Instant)>,
}

impl NetworkMeter {
    /// The speed of whichever adapter leads to the internet, so it follows a switch from cable to Wi-Fi.
    fn read(&mut self) -> Option<Network> {
        const PUBLIC_ADDRESS: u32 = u32::from_ne_bytes([1, 1, 1, 1]);
        let mut row = MIB_IF_ROW2::default();
        let is_read = unsafe {
            GetBestInterface(PUBLIC_ADDRESS, &mut row.InterfaceIndex) == 0 && GetIfEntry2(&mut row).is_ok()
        };
        let now = is_read.then(|| (row.InterfaceIndex, row.InOctets, row.OutOctets, Instant::now()));
        let last = std::mem::replace(&mut self.last, now);
        let ((index, received, sent, at), (last_index, last_received, last_sent, last_at)) = (now?, last?);
        let seconds = at.duration_since(last_at).as_secs_f64();
        (index == last_index && seconds > 0.0).then(|| Network {
            received: received.saturating_sub(last_received) as f64 / seconds,
            sent: sent.saturating_sub(last_sent) as f64 / seconds,
        })
    }
}

/// How Windows describes one process, up to the last field needed here.
#[repr(C)]
struct ProcessEntry {
    next_offset: u32,
    thread_count: u32,
    private_working_set: i64,
    hard_faults: u32,
    peak_threads: u32,
    cycles: u64,
    created: i64,
    user_time: i64,
    kernel_time: i64,
    name_length: u16,
    name_capacity: u16,
    name: *const u16,
    priority: i32,
    id: usize,
}

#[derive(Default)]
struct Processes {
    buffer: Vec<u64>,
    last: HashMap<(usize, i64), i64>,
    last_at: Option<Instant>,
}

impl Processes {
    /// The app that used the most CPU since the last call, with all its processes counted together.
    fn busiest(&mut self) -> Option<(String, f32)> {
        let processes = self.read()?;
        let now = Instant::now();
        let elapsed = self.last_at.replace(now).map(|last| now.duration_since(last));
        let mut times: HashMap<&str, i64> = HashMap::new();
        for (key, name, time) in &processes {
            *times.entry(name).or_default() += time - self.last.get(key).copied().unwrap_or(0);
        }
        let busiest = times.into_iter().max_by_key(|(_, time)| *time).map(|(name, time)| (name.to_string(), time));
        self.last = processes.into_iter().map(|(key, _, time)| (key, time)).collect();
        let processors = std::thread::available_parallelism().map_or(1, |count| count.get()) as f64;
        let ticks = elapsed?.as_nanos() as f64 / 100.0 * processors;
        busiest.map(|(name, time)| (name, (100.0 * time as f64 / ticks) as f32))
    }

    #[allow(clippy::type_complexity)]
    fn read(&mut self) -> Option<Vec<((usize, i64), String, i64)>> {
        loop {
            let mut needed = 0;
            let size = size_of_val(self.buffer.as_slice()) as u32;
            let status = unsafe { NtQuerySystemInformation(SystemProcessInformation, self.buffer.as_mut_ptr().cast(), size, &mut needed) };
            if status == STATUS_INFO_LENGTH_MISMATCH {
                self.buffer.resize(needed as usize / 8 + 8192, 0);
            } else if status.is_ok() {
                break;
            } else {
                return None;
            }
        }
        let mut processes = Vec::new();
        let mut entry = self.buffer.as_ptr().cast::<ProcessEntry>();
        loop {
            // Windows filled the buffer with entries that each lead to the next.
            let process = unsafe { &*entry };
            if process.id != 0 {
                let name = if process.name.is_null() {
                    String::new()
                } else {
                    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(process.name, process.name_length as usize / 2) })
                };
                let name = name.strip_suffix(".exe").map(str::to_string).unwrap_or(name);
                processes.push(((process.id, process.created), name, process.user_time + process.kernel_time));
            }
            if process.next_offset == 0 {
                return Some(processes);
            }
            entry = unsafe { entry.byte_add(process.next_offset as usize) };
        }
    }
}

/// ASUS laptops report their fans through this driver, without administrator rights. Others don't have it.
fn open_fan_driver() -> Option<Owned<HANDLE>> {
    let access = FILE_SHARE_READ | FILE_SHARE_WRITE;
    let driver = unsafe { CreateFileW(w!(r"\\.\ATKACPI"), GENERIC_READ.0, access, None, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, None) };
    driver.ok().map(|driver| unsafe { Owned::new(driver) })
}

fn read_fans(driver: HANDLE) -> Fans {
    Fans { cpu: read_fan(driver, 0x0011_0013), gpu: read_fan(driver, 0x0011_0014) }
}

fn read_fan(driver: HANDLE, device: u32) -> Option<u32> {
    const CONTROL_CODE: u32 = 0x0022_240C;
    const READ_STATUS: u32 = 0x5354_5344;
    let input = [READ_STATUS, 8, device, 0];
    let mut output = [0u32; 4];
    unsafe { DeviceIoControl(driver, CONTROL_CODE, Some(input.as_ptr().cast()), 16, Some(output.as_mut_ptr().cast()), 16, Some(&mut 0), None) }.ok()?;
    (output[0] >> 16 == 1).then_some((output[0] & 0xFFFF) * 100)
}

/// Decides when a high load is worth an alert: once per episode, after it has lasted.
#[derive(Default)]
pub struct HighLoadDetector {
    count: u32,
    has_alerted: bool,
}

impl HighLoadDetector {
    pub const HIGH: f32 = 90.0;
    const RECOVERED: f32 = 70.0;
    const REQUIRED_SAMPLES: u32 = 30;

    pub fn update(&mut self, load: f32) -> bool {
        self.has_alerted &= load >= Self::RECOVERED;
        self.count = if load < Self::HIGH { 0 } else { self.count + 1 };
        let is_alert = !self.has_alerted && self.count >= Self::REQUIRED_SAMPLES;
        self.has_alerted |= is_alert;
        is_alert
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alerts_once_per_episode() {
        let mut detector = HighLoadDetector::default();
        let mut alerts = |load, samples| (0..samples).filter(|_| detector.update(load)).count();
        assert_eq!(alerts(95.0, 29), 0);
        assert_eq!(alerts(95.0, 60), 1);
        assert_eq!(alerts(80.0, 5) + alerts(95.0, 60), 0, "a small dip");
        assert_eq!(alerts(60.0, 5) + alerts(95.0, 60), 1, "after recovering");
    }

    #[test]
    fn reads_this_pc() {
        let mut monitor = Monitor::new();
        assert_eq!(monitor.sample().top_process, None, "needs two samples");
        let until = Instant::now() + Duration::from_millis(1500);
        let threads = std::thread::available_parallelism().unwrap().get() / 2;
        std::thread::scope(|scope| (0..threads).for_each(|_| drop(scope.spawn(|| while Instant::now() < until {}))));
        monitor.count = 0;
        let stats = monitor.sample();
        println!("{stats:#?}");
        assert!(stats.cpu > 25.0 && stats.cpu <= 100.0);
        assert!(stats.memory > 0.0 && stats.memory <= 100.0);
        assert!(stats.drives.iter().any(|(letter, load)| *letter == 'C' && (0.0..=100.0).contains(load)));
        assert!(stats.top_process.is_some_and(|(name, load)| !name.is_empty() && load > 30.0));
    }

    #[test]
    fn ignores_impossible_temperatures() {
        assert_eq!(hottest(&[0.0, 9000.0]), None);
        assert_eq!(hottest(&[300.15, 340.15, 0.0]).map(f32::round), Some(67.0));
    }
}
