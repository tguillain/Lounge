//! A log of how steadily each DualSense's reports reach this computer during a
//! game, to tell a Bluetooth stall (the reports stop) from a game that stops
//! reading a controller whose reports keep arriving.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};

const FILE_NAME: &str = "controllers.log";
const KEPT_BYTES: u64 = 2 * 1024 * 1024;
/// A DualSense over Bluetooth sends a report every few milliseconds: a gap this
/// long is felt in a game.
pub const NOTABLE_GAP: Duration = Duration::from_millis(120);
const BUCKETS_MS: [u128; 4] = [50, 120, 500, 2000];

#[derive(Default)]
pub struct PadLog {
    file: Mutex<Option<File>>,
}

pub fn path(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_log_dir().ok()?.join(FILE_NAME))
}

pub fn write(app: &AppHandle, line: &str) {
    let Some(log) = app.try_state::<PadLog>() else {
        return;
    };
    let Ok(mut file) = log.file.lock() else {
        return;
    };
    if file.is_none() {
        *file = open(app);
    }
    if let Some(out) = file.as_mut() {
        let _ = writeln!(out, "{} {line}", timestamp());
    }
}

fn open(app: &AppHandle) -> Option<File> {
    let path = path(app)?;
    fs::create_dir_all(path.parent()?).ok()?;
    if fs::metadata(&path).is_ok_and(|meta| meta.len() > KEPT_BYTES) {
        let _ = fs::rename(&path, path.with_extension("prev.log"));
    }
    OpenOptions::new().create(true).append(true).open(path).ok()
}

/// How one controller's reports arrived over one game.
pub struct GapTracker {
    started: Instant,
    last: Instant,
    reports: u64,
    longest: Duration,
    over: [u64; BUCKETS_MS.len()],
    silent_logged: bool,
}

impl GapTracker {
    pub fn new(now: Instant) -> Self {
        Self { started: now, last: now, reports: 0, longest: Duration::ZERO, over: [0; BUCKETS_MS.len()], silent_logged: false }
    }

    /// A report arrived: the gap since the one before, when it is worth a line.
    pub fn report(&mut self, now: Instant) -> Option<Duration> {
        let gap = now.saturating_duration_since(self.last);
        self.last = now;
        self.silent_logged = false;
        if self.reports == 0 {
            self.reports = 1;
            return None;
        }
        self.reports += 1;
        self.longest = self.longest.max(gap);
        for (count, limit) in self.over.iter_mut().zip(BUCKETS_MS) {
            if gap.as_millis() >= limit {
                *count += 1;
            }
        }
        (gap >= NOTABLE_GAP).then_some(gap)
    }

    /// No report for a second: said once, as the reports may never come back.
    pub fn silent_for(&mut self, now: Instant) -> Option<Duration> {
        let gap = now.saturating_duration_since(self.last);
        if self.silent_logged || gap < Duration::from_secs(1) {
            return None;
        }
        self.silent_logged = true;
        Some(gap)
    }

    pub fn summary(&self, now: Instant) -> String {
        let seconds = now.saturating_duration_since(self.started).as_secs_f64();
        let rate = if seconds > 0.0 { self.reports as f64 / seconds } else { 0.0 };
        let buckets = BUCKETS_MS
            .iter()
            .zip(self.over)
            .map(|(limit, count)| format!("≥{limit} ms: {count}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "{} reports in {:.0} s ({rate:.0} a second), longest gap {} ms; gaps {buckets}",
            self.reports,
            seconds,
            self.longest.as_millis()
        )
    }
}

fn timestamp() -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let millis = now.subsec_millis();
    local_time(now.as_secs() as i64)
        .map(|(date, time)| format!("{date} {time}.{millis:03}"))
        .unwrap_or_else(|| format!("{}.{millis:03}", now.as_secs()))
}

#[cfg(unix)]
fn local_time(seconds: i64) -> Option<(String, String)> {
    let time = seconds as libc::time_t;
    let mut parts: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&time, &mut parts) }.is_null() {
        return None;
    }
    Some((
        format!("{:04}-{:02}-{:02}", parts.tm_year + 1900, parts.tm_mon + 1, parts.tm_mday),
        format!("{:02}:{:02}:{:02}", parts.tm_hour, parts.tm_min, parts.tm_sec),
    ))
}

#[cfg(not(unix))]
fn local_time(_seconds: i64) -> Option<(String, String)> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_only_notable_gaps() {
        let start = Instant::now();
        let mut tracker = GapTracker::new(start);
        assert_eq!(tracker.report(start + Duration::from_millis(500)), None);
        assert_eq!(tracker.report(start + Duration::from_millis(510)), None);
        assert_eq!(tracker.report(start + Duration::from_millis(810)), Some(Duration::from_millis(300)));
        assert_eq!(tracker.longest, Duration::from_millis(300));
        assert_eq!(tracker.over, [1, 1, 0, 0]);
    }

    #[test]
    fn says_a_silence_once() {
        let start = Instant::now();
        let mut tracker = GapTracker::new(start);
        tracker.report(start);
        assert_eq!(tracker.silent_for(start + Duration::from_millis(900)), None);
        assert!(tracker.silent_for(start + Duration::from_millis(1500)).is_some());
        assert_eq!(tracker.silent_for(start + Duration::from_millis(2500)), None);
        tracker.report(start + Duration::from_millis(3000));
        assert!(tracker.silent_for(start + Duration::from_millis(4100)).is_some());
    }
}
