use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use hidapi::{BusType, DeviceInfo, HidApi, HidDevice};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::controllers::{self, Kind};
use crate::dualsense_output::{self, Common, Transport};
use crate::pad_log::{self, GapTracker};
use crate::{quick_menu, session, window};

const SONY_VENDOR_ID: u16 = 0x054C;
const DUALSENSE_PRODUCT_IDS: [u16; 2] = [0x0CE6, 0x0DF2];
const RETRY_DELAY: Duration = Duration::from_secs(3);
const READ_TIMEOUT_MS: i32 = 50;
const STICK_CENTER: i16 = 128;
const STICK_DEADZONE: i16 = 64;
const USB_INPUT_LENGTH: usize = 64;
const PULSE_STRENGTH: u8 = 0xA8;
const PULSE_DURATION: Duration = Duration::from_millis(45);
const USB_STATUS_OFFSET: usize = 53;
const BLUETOOTH_REPORT_ID: u8 = 0x31;
const BLUETOOTH_INPUT_LENGTH: usize = 78;
const BLUETOOTH_STATUS_OFFSET: usize = 54;
const CALIBRATION_FEATURE_REPORT: u8 = 0x05;
const CALIBRATION_REPORT_LENGTH: usize = 41;
const FULL_REPORTS_RETRY: Duration = Duration::from_secs(2);
const BLUETOOTH_HID_SERVICE: &str = "00001124-0000-1000-8000-00805f9b34fb";
pub const HELD_EVENT: &str = "dualsense-held";
pub const CONNECTED_EVENT: &str = "dualsense-connected";
const ID_PREFIX: &str = "dualsense:";

/// What Lounge asks of every DualSense it reads: the light bar's color, and a
/// tick for the one that moved last.
#[derive(Default)]
pub struct PadControl {
    light: Mutex<Option<[u8; 3]>>,
    pulses: AtomicU64,
    last_used: Mutex<Option<String>>,
    reading: Mutex<HashSet<String>>,
}

impl PadControl {
    /// A haptic tick on the DualSense that moved last.
    pub fn pulse(&self) {
        self.pulses.fetch_add(1, Ordering::SeqCst);
    }

    pub fn set_light(&self, color: Option<[u8; 3]>) {
        if let Ok(mut light) = self.light.lock() {
            *light = color;
        }
    }

    fn wanted_light(&self) -> Option<[u8; 3]> {
        self.light.lock().ok().and_then(|light| *light)
    }

    fn is_last_used(&self, id: &str) -> bool {
        self.last_used.lock().ok().is_some_and(|last| last.as_deref() == Some(id))
    }

    fn mark_used(&self, id: &str) {
        if let Ok(mut last) = self.last_used.lock()
            && last.as_deref() != Some(id)
        {
            *last = Some(id.to_string());
        }
    }

    /// Lounge reads the DualSenses itself, so the interface ignores what the
    /// browser reports for them: over Bluetooth, the browser stops seeing one
    /// once it sends full reports.
    pub fn connected(&self) -> bool {
        self.reading.lock().ok().is_some_and(|reading| !reading.is_empty())
    }

    fn start_reading(&self, id: &str) -> bool {
        self.reading.lock().is_ok_and(|mut reading| reading.insert(id.to_string()))
    }

    fn stop_reading(&self, id: &str) {
        if let Ok(mut reading) = self.reading.lock() {
            reading.remove(id);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Battery {
    pub percent: u8,
    pub charging: bool,
}

#[derive(Serialize, Clone)]
struct Held {
    id: String,
    actions: Vec<&'static str>,
}

/// How a report lays out its bytes. Windows pads every Bluetooth report to
/// the longest one, so a short Bluetooth report can be as long as a USB one:
/// only the connection tells them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Usb,
    Bluetooth,
    Short,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Buttons {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    cross: bool,
    circle: bool,
    square: bool,
    triangle: bool,
    l1: bool,
    r1: bool,
    options: bool,
    ps: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadButton {
    Up,
    Down,
    Left,
    Right,
    Cross,
    Circle,
    Triangle,
    Ps,
}

pub fn spawn(app: AppHandle) {
    app.manage(PadControl::default());
    thread::spawn(move || loop {
        if let Ok(mut api) = HidApi::new() {
            loop {
                for info in api.device_list().filter(|info| is_dualsense(info)) {
                    open_and_read(&app, &api, info);
                }
                thread::sleep(RETRY_DELAY);
                let _ = api.refresh_devices();
            }
        }
        thread::sleep(RETRY_DELAY);
    });
}

fn is_dualsense(info: &DeviceInfo) -> bool {
    info.vendor_id() == SONY_VENDOR_ID && DUALSENSE_PRODUCT_IDS.contains(&info.product_id())
}

/// Each DualSense gets a thread of its own, for as long as it stays connected.
fn open_and_read(app: &AppHandle, api: &HidApi, info: &DeviceInfo) {
    let id = format!("{ID_PREFIX}{}", info.path().to_string_lossy());
    let pad = app.state::<PadControl>();
    if !pad.start_reading(&id) {
        return;
    }
    let Ok(device) = info.open_device(api) else {
        pad.stop_reading(&id);
        return;
    };
    let transport = device_transport(info.bus_type(), &info.path().to_string_lossy());
    let wireless = transport.map(|transport| transport == Transport::Bluetooth);
    controllers::connect(app, &id, "DualSense", Kind::DualSense, wireless);
    pad_log::write(app, &format!("{} connected ({transport:?})", label(&id)));
    let _ = app.emit(CONNECTED_EVENT, true);
    let app = app.clone();
    thread::spawn(move || {
        read_until_disconnected(&app, &id, &device, transport);
        pad_log::write(&app, &format!("{} disconnected", label(&id)));
        let pad = app.state::<PadControl>();
        pad.stop_reading(&id);
        controllers::disconnect(&app, &id);
        let _ = app.emit_to(window::MAIN_LABEL, HELD_EVENT, Held { id: id.clone(), actions: Vec::new() });
        if !pad.connected() {
            let _ = app.emit(CONNECTED_EVENT, false);
        }
    });
}

pub fn device_transport(bus: BusType, path: &str) -> Option<Transport> {
    match bus {
        BusType::Usb => Some(Transport::Usb),
        BusType::Bluetooth => Some(Transport::Bluetooth),
        _ if path.to_lowercase().contains(BLUETOOTH_HID_SERVICE) => Some(Transport::Bluetooth),
        _ => None,
    }
}

/// What the lights should show: in a game they go back to the game, which
/// numbers its players itself; in Lounge, the light bar takes the selected
/// game's color and the white lights this controller's player number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lights {
    Released,
    Shown { color: Option<[u8; 3]>, player: u8 },
}

struct Output<'a> {
    device: &'a HidDevice,
    transport: Option<Transport>,
    vibration_v2: bool,
    sequence: u8,
    lit: Option<Lights>,
    startup_glow_stopped: bool,
}

impl Output<'_> {
    fn send(&mut self, common: &Common) -> bool {
        let Some(transport) = self.transport else {
            return false;
        };
        self.sequence = (self.sequence + 1) % 16;
        self.device.write(&dualsense_output::report(transport, self.sequence, common)).is_ok()
    }

    fn show(&mut self, wanted: Lights) {
        if self.transport.is_none() || Some(wanted) == self.lit {
            return;
        }
        let sent = match wanted {
            Lights::Shown { color, player } => {
                if !self.startup_glow_stopped {
                    self.startup_glow_stopped = self.send(&dualsense_output::stop_startup_glow());
                }
                self.send(&dualsense_output::lights(color, player))
            }
            Lights::Released => self.send(&dualsense_output::release_lights()),
        };
        if sent {
            self.lit = Some(wanted);
        }
    }
}

/// The controller as the log names it: its IOKit service id on the Mac, in hex
/// as gamecontrollerd's own log shows it.
fn label(id: &str) -> String {
    let path = id.strip_prefix(ID_PREFIX).unwrap_or(id);
    match path.strip_prefix("DevSrvsID:").and_then(|service| service.parse::<u64>().ok()) {
        Some(service) => format!("DualSense 0x{service:x}"),
        None => format!("DualSense {path}"),
    }
}

/// Follows one controller's reports while a game runs, and logs the gaps.
struct GameWatch {
    label: String,
    tracker: Option<GapTracker>,
}

impl GameWatch {
    fn update(&mut self, app: &AppHandle, in_game: bool, now: Instant) {
        match (&self.tracker, in_game) {
            (None, true) => {
                self.tracker = Some(GapTracker::new(now));
                pad_log::write(app, &format!("{}: game started", self.label));
            }
            (Some(_), false) => self.end(app, "game ended", now),
            _ => {}
        }
    }

    fn report(&mut self, app: &AppHandle, now: Instant) {
        if let Some(gap) = self.tracker.as_mut().and_then(|tracker| tracker.report(now)) {
            pad_log::write(app, &format!("{}: no report for {} ms", self.label, gap.as_millis()));
        }
    }

    fn waiting(&mut self, app: &AppHandle, now: Instant) {
        if let Some(gap) = self.tracker.as_mut().and_then(|tracker| tracker.silent_for(now)) {
            pad_log::write(app, &format!("{}: silent for {} ms so far", self.label, gap.as_millis()));
        }
    }

    fn end(&mut self, app: &AppHandle, why: &str, now: Instant) {
        if let Some(tracker) = self.tracker.take() {
            pad_log::write(app, &format!("{}: {why}; {}", self.label, tracker.summary(now)));
        }
    }
}

fn wanted_lights(app: &AppHandle, id: &str) -> Lights {
    if session::current(app).is_some() {
        return Lights::Released;
    }
    let player = app.state::<controllers::Controllers>().player_of(id).unwrap_or(1);
    Lights::Shown { color: app.state::<PadControl>().wanted_light(), player }
}

fn read_until_disconnected(app: &AppHandle, id: &str, device: &HidDevice, transport: Option<Transport>) {
    let mut buffer = [0u8; 128];
    let mut previous = Buttons::default();
    let mut rumble_ends_at: Option<Instant> = None;
    let mut asked_for_full_reports: Option<Instant> = None;
    let mut output = Output { device, transport, vibration_v2: reads_vibration_v2(device), sequence: 0, lit: None, startup_glow_stopped: false };
    let pad = app.state::<PadControl>();
    let mut pulses_seen = pad.pulses.load(Ordering::SeqCst);
    let mut watch = GameWatch { label: label(id), tracker: None };
    loop {
        watch.update(app, session::current(app).is_some(), Instant::now());
        let pulses = pad.pulses.load(Ordering::SeqCst);
        if pulses != pulses_seen {
            pulses_seen = pulses;
            if pad.is_last_used(id) && output.send(&dualsense_output::rumble(PULSE_STRENGTH, output.vibration_v2)) {
                rumble_ends_at = Some(Instant::now() + PULSE_DURATION);
            }
        }
        if rumble_ends_at.is_some_and(|end| Instant::now() >= end) {
            output.send(&dualsense_output::rumble(0, output.vibration_v2));
            rumble_ends_at = None;
        }
        output.show(wanted_lights(app, id));
        let timeout = rumble_ends_at
            .map(|end| end.saturating_duration_since(Instant::now()).as_millis().clamp(1, READ_TIMEOUT_MS as u128) as i32)
            .unwrap_or(READ_TIMEOUT_MS);
        match device.read_timeout(&mut buffer, timeout) {
            Ok(0) => {
                watch.waiting(app, Instant::now());
                continue;
            }
            Ok(length) => {
                watch.report(app, Instant::now());
                let report = &buffer[..length];
                let Some(layout) = layout_of(report, transport) else {
                    continue;
                };
                if output.transport.is_none() {
                    output.transport = transport_of(layout);
                }
                if layout == Layout::Short && asked_for_full_reports.is_none_or(|asked| asked.elapsed() >= FULL_REPORTS_RETRY) {
                    asked_for_full_reports = Some(Instant::now());
                    ask_for_full_reports(device);
                }
                if let Some(battery) = parse_battery(report, layout) {
                    controllers::set_battery(app, id, Some(battery));
                }
                if let Some(current) = parse_report(report, layout) {
                    let pressed = newly_pressed(previous, current);
                    if !pressed.is_empty() {
                        controllers::pressed(app, id);
                    }
                    for button in pressed {
                        quick_menu::handle_button(app, button, quick_menu::Family::PlayStation);
                    }
                    let held = held_actions(&current);
                    if held != held_actions(&previous) {
                        if !held.is_empty() {
                            pad.mark_used(id);
                        }
                        let _ = app.emit_to(window::MAIN_LABEL, HELD_EVENT, Held { id: id.to_string(), actions: held });
                    }
                    previous = current;
                }
            }
            Err(error) => {
                watch.end(app, &format!("reading failed ({error})"), Instant::now());
                return;
            }
        }
    }
}

fn reads_vibration_v2(device: &HidDevice) -> bool {
    let mut firmware = [0u8; dualsense_output::FIRMWARE_REPORT_LENGTH];
    firmware[0] = dualsense_output::FIRMWARE_FEATURE_REPORT;
    device.get_feature_report(&mut firmware).is_ok_and(|length| dualsense_output::uses_vibration_v2(&firmware[..length]))
}

fn ask_for_full_reports(device: &HidDevice) {
    let mut calibration = [0u8; CALIBRATION_REPORT_LENGTH];
    calibration[0] = CALIBRATION_FEATURE_REPORT;
    let _ = device.get_feature_report(&mut calibration);
}

pub fn layout_of(report: &[u8], transport: Option<Transport>) -> Option<Layout> {
    match (*report.first()?, report.len(), transport) {
        (BLUETOOTH_REPORT_ID, length, _) if length >= BLUETOOTH_INPUT_LENGTH => Some(Layout::Bluetooth),
        (0x01, length, Some(Transport::Bluetooth)) if length >= 10 => Some(Layout::Short),
        (0x01, length, _) if length >= USB_INPUT_LENGTH => Some(Layout::Usb),
        (0x01, length, _) if length >= 10 => Some(Layout::Short),
        _ => None,
    }
}

pub fn parse_battery(report: &[u8], layout: Layout) -> Option<Battery> {
    let status = match layout {
        Layout::Usb => *report.get(USB_STATUS_OFFSET)?,
        Layout::Bluetooth => *report.get(BLUETOOTH_STATUS_OFFSET)?,
        Layout::Short => return None,
    };
    let level = status & 0x0F;
    let percent = (level * 10 + 5).min(100);
    match status >> 4 {
        0x0 => Some(Battery { percent, charging: false }),
        0x1 => Some(Battery { percent, charging: true }),
        0x2 => Some(Battery { percent: 100, charging: true }),
        _ => None,
    }
}

fn transport_of(layout: Layout) -> Option<Transport> {
    match layout {
        Layout::Usb => Some(Transport::Usb),
        Layout::Bluetooth => Some(Transport::Bluetooth),
        Layout::Short => None,
    }
}

pub fn parse_report(report: &[u8], layout: Layout) -> Option<Buttons> {
    let (buttons_offset, stick_y_offset) = match layout {
        Layout::Usb => (8, 2),
        Layout::Bluetooth => (9, 3),
        Layout::Short => (5, 2),
    };
    if report.len() <= buttons_offset + 2 {
        return None;
    }
    let face = report[buttons_offset];
    let shoulders = report[buttons_offset + 1];
    let dpad = face & 0x0F;
    let x = i16::from(report[stick_y_offset - 1]) - STICK_CENTER;
    let y = i16::from(report[stick_y_offset]) - STICK_CENTER;
    let stick = (x.abs() >= STICK_DEADZONE || y.abs() >= STICK_DEADZONE).then(|| {
        if x.abs() >= y.abs() {
            if x > 0 { PadButton::Right } else { PadButton::Left }
        } else if y > 0 {
            PadButton::Down
        } else {
            PadButton::Up
        }
    });
    Some(Buttons {
        up: matches!(dpad, 7 | 0 | 1) || stick == Some(PadButton::Up),
        down: matches!(dpad, 3..=5) || stick == Some(PadButton::Down),
        left: matches!(dpad, 5..=7) || stick == Some(PadButton::Left),
        right: matches!(dpad, 1..=3) || stick == Some(PadButton::Right),
        cross: face & 0x20 != 0,
        circle: face & 0x40 != 0,
        square: face & 0x10 != 0,
        triangle: face & 0x80 != 0,
        l1: shoulders & 0x01 != 0,
        r1: shoulders & 0x02 != 0,
        options: shoulders & 0x20 != 0,
        ps: report[buttons_offset + 2] & 0x01 != 0,
    })
}

/// The interface's actions for the buttons held right now, named as in
/// gamepad-mapping.ts. The PS button stays with the Quick Menu and Control Center.
pub fn held_actions(buttons: &Buttons) -> Vec<&'static str> {
    [
        (buttons.left, "left"),
        (buttons.right, "right"),
        (buttons.up, "up"),
        (buttons.down, "down"),
        (buttons.cross, "confirm"),
        (buttons.circle, "back"),
        (buttons.square, "search"),
        (buttons.triangle, "options"),
        (buttons.l1, "previousTab"),
        (buttons.r1, "nextTab"),
        (buttons.options, "menu"),
    ]
    .into_iter()
    .filter(|(held, _)| *held)
    .map(|(_, action)| action)
    .collect()
}

pub fn newly_pressed(previous: Buttons, current: Buttons) -> Vec<PadButton> {
    [
        (previous.up, current.up, PadButton::Up),
        (previous.down, current.down, PadButton::Down),
        (previous.left, current.left, PadButton::Left),
        (previous.right, current.right, PadButton::Right),
        (previous.cross, current.cross, PadButton::Cross),
        (previous.circle, current.circle, PadButton::Circle),
        (previous.triangle, current.triangle, PadButton::Triangle),
        (previous.ps, current.ps, PadButton::Ps),
    ]
    .into_iter()
    .filter(|(was, is, _)| !was && *is)
    .map(|(_, _, button)| button)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_dualsense(api: &HidApi) -> Option<(HidDevice, Option<Transport>)> {
        let info = api.device_list().find(|info| is_dualsense(info))?;
        let transport = device_transport(info.bus_type(), &info.path().to_string_lossy());
        Some((info.open_device(api).ok()?, transport))
    }

    const DPAD_NONE: u8 = 0x08;
    const STICK_CENTER: u8 = 0x80;

    fn usb_report(face: u8, system: u8) -> Vec<u8> {
        let mut report = vec![0u8; 64];
        report[0] = 0x01;
        report[1..5].fill(STICK_CENTER);
        report[8] = face;
        report[10] = system;
        report
    }

    #[test]
    #[ignore = "reads a real DualSense connected to this PC"]
    fn prints_live_dualsense_reports() {
        let api = HidApi::new().unwrap();
        let Some((device, _)) = open_dualsense(&api) else {
            println!("no DualSense connected");
            return;
        };
        let info = api
            .device_list()
            .find(|info| info.vendor_id() == SONY_VENDOR_ID && DUALSENSE_PRODUCT_IDS.contains(&info.product_id()))
            .unwrap();
        println!("bus: {:?}", info.bus_type());
        let mut buffer = [0u8; 128];
        for round in 0..2 {
            for _ in 0..3 {
                let length = device.read_timeout(&mut buffer, READ_TIMEOUT_MS).unwrap();
                let report = &buffer[..length];
                let tail = report.iter().skip(10).filter(|byte| **byte != 0).count();
                let layout = layout_of(report, device_transport(info.bus_type(), &info.path().to_string_lossy()));
                println!(
                    "report 0x{:02x} ({length} bytes, {tail} non-zero after byte 10) -> {layout:?} {:?} {:?}",
                    buffer[0],
                    layout.and_then(|layout| parse_report(report, layout)),
                    layout.and_then(|layout| parse_battery(report, layout))
                );
            }
            if round == 0 {
                ask_for_full_reports(&device);
                println!("asked for full reports");
                thread::sleep(Duration::from_millis(200));
            }
        }
    }

    fn parse(report: &[u8], transport: Option<Transport>) -> Option<Buttons> {
        parse_report(report, layout_of(report, transport)?)
    }

    fn battery(report: &[u8], transport: Option<Transport>) -> Option<Battery> {
        parse_battery(report, layout_of(report, transport)?)
    }

    fn short_report_padded_by_windows() -> Vec<u8> {
        let mut report = vec![0u8; 78];
        report[..10].copy_from_slice(&[0x01, 0x80, 0x80, 0x80, 0x80, DPAD_NONE | 0x20, 0x00, 0x01, 0, 0]);
        report
    }

    #[test]
    #[ignore = "makes a real DualSense connected to this PC vibrate"]
    fn pulses_a_live_dualsense() {
        let api = HidApi::new().unwrap();
        let Some((device, transport)) = open_dualsense(&api) else {
            println!("no DualSense connected");
            return;
        };
        let transport = transport.unwrap_or(Transport::Usb);
        println!("transport: {transport:?}");
        let vibration_v2 = reads_vibration_v2(&device);
        println!("newer rumble mode: {vibration_v2}");
        if transport == Transport::Bluetooth {
            ask_for_full_reports(&device);
            thread::sleep(Duration::from_millis(200));
        }
        let mut output = Output { device: &device, transport: Some(transport), vibration_v2, sequence: 0, lit: None, startup_glow_stopped: false };
        let mut buffer = [0u8; 128];
        let mut reads = 0;
        let listening = Instant::now();
        while listening.elapsed() < Duration::from_millis(500) {
            if device.read_timeout(&mut buffer, READ_TIMEOUT_MS).unwrap_or(0) > 0 {
                reads += 1;
            }
        }
        println!("input reports in 500 ms: {reads}");
        for _ in 0..5 {
            let started = Instant::now();
            let sent = output.send(&dualsense_output::rumble(0xC0, vibration_v2));
            let on = started.elapsed();
            thread::sleep(Duration::from_millis(60));
            let started = Instant::now();
            output.send(&dualsense_output::rumble(0, vibration_v2));
            println!("rumble sent: {sent}, write on took {on:?}, write off took {:?}", started.elapsed());
            thread::sleep(Duration::from_millis(300));
        }
    }

    #[test]
    #[ignore = "reads a real DualSense connected to this computer for ten seconds"]
    fn measures_live_report_gaps() {
        let api = HidApi::new().unwrap();
        let Some((device, transport)) = open_dualsense(&api) else {
            println!("no DualSense connected");
            return;
        };
        ask_for_full_reports(&device);
        let mut buffer = [0u8; 128];
        let start = Instant::now();
        let mut tracker = GapTracker::new(start);
        while start.elapsed() < Duration::from_secs(10) {
            if device.read_timeout(&mut buffer, READ_TIMEOUT_MS).unwrap_or(0) > 0
                && let Some(gap) = tracker.report(Instant::now())
            {
                println!("gap {} ms", gap.as_millis());
            }
        }
        println!("{transport:?}: {}", tracker.summary(Instant::now()));
    }

    #[test]
    fn reads_the_ps_button_over_usb() {
        let buttons = parse(&usb_report(DPAD_NONE, 0x01), Some(Transport::Usb)).unwrap();
        assert!(buttons.ps);
        assert!(!buttons.cross && !buttons.up);
    }

    #[test]
    fn reads_cross_and_dpad_down_over_usb() {
        let buttons = parse(&usb_report(0x20 | 0x04, 0), Some(Transport::Usb)).unwrap();
        assert!(buttons.cross && buttons.down);
        assert!(!buttons.up && !buttons.ps);
    }

    #[test]
    fn reads_the_ps_button_over_bluetooth() {
        let mut report = vec![0u8; 78];
        report[0] = 0x31;
        report[2..6].fill(STICK_CENTER);
        report[9] = DPAD_NONE | 0x40;
        report[11] = 0x01;
        let buttons = parse(&report, Some(Transport::Bluetooth)).unwrap();
        assert!(buttons.ps && buttons.circle);
    }

    #[test]
    fn treats_the_left_stick_as_up_and_down() {
        let mut report = usb_report(DPAD_NONE, 0);
        report[2] = 10;
        assert!(parse(&report, Some(Transport::Usb)).unwrap().up);
    }

    #[test]
    fn ignores_unknown_reports() {
        assert!(parse(&[0x05, 1, 2], None).is_none());
        assert!(parse(&[], None).is_none());
    }

    #[test]
    fn reads_a_short_bluetooth_report_even_when_windows_pads_it() {
        let report = short_report_padded_by_windows();
        assert_eq!(layout_of(&report, Some(Transport::Bluetooth)), Some(Layout::Short));
        let buttons = parse(&report, Some(Transport::Bluetooth)).unwrap();
        assert!(buttons.cross && buttons.ps);
        assert_eq!(battery(&report, Some(Transport::Bluetooth)), None);
    }

    #[test]
    fn guesses_the_layout_from_the_length_when_the_connection_is_unknown() {
        assert_eq!(layout_of(&usb_report(DPAD_NONE, 0), None), Some(Layout::Usb));
        assert_eq!(layout_of(&[0x31; 78], None), Some(Layout::Bluetooth));
        assert_eq!(layout_of(&[0x01, 0x80, 0x80, 0x80, 0x80, 0x08, 0, 0, 0, 0], None), Some(Layout::Short));
        assert_eq!(transport_of(Layout::Short), None);
    }

    #[test]
    fn reads_the_connection_from_the_device() {
        assert_eq!(device_transport(BusType::Usb, ""), Some(Transport::Usb));
        assert_eq!(device_transport(BusType::Bluetooth, ""), Some(Transport::Bluetooth));
        let path = r"\\?\HID#{00001124-0000-1000-8000-00805F9B34FB}_VID&0002054C_PID&0CE6#9&1f2c&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}";
        assert_eq!(device_transport(BusType::Unknown, path), Some(Transport::Bluetooth));
        assert_eq!(device_transport(BusType::Unknown, r"\\?\HID#VID_054C&PID_0CE6&MI_03#8&2d1"), None);
    }

    #[test]
    fn reads_the_battery_over_usb_while_charging() {
        let mut report = usb_report(DPAD_NONE, 0);
        report[53] = 0x16;
        assert_eq!(battery(&report, Some(Transport::Usb)), Some(Battery { percent: 65, charging: true }));
    }

    #[test]
    fn reads_the_battery_over_bluetooth() {
        let mut report = vec![0u8; 78];
        report[0] = 0x31;
        report[54] = 0x02;
        assert_eq!(battery(&report, Some(Transport::Bluetooth)), Some(Battery { percent: 25, charging: false }));
    }

    #[test]
    fn caps_the_battery_at_full() {
        let mut report = usb_report(DPAD_NONE, 0);
        report[53] = 0x0A;
        assert_eq!(battery(&report, Some(Transport::Usb)).map(|battery| battery.percent), Some(100));
        report[53] = 0x2A;
        assert_eq!(battery(&report, Some(Transport::Usb)), Some(Battery { percent: 100, charging: true }));
    }

    #[test]
    fn has_no_battery_level_in_short_reports_or_on_errors() {
        assert_eq!(battery(&[0x01, 0x80, 0x80, 0x80, 0x80, 0x08, 0, 0, 0, 0], None), None);
        let mut report = usb_report(DPAD_NONE, 0);
        report[53] = 0xA5;
        assert_eq!(battery(&report, Some(Transport::Usb)), None);
    }

    #[test]
    fn maps_every_button_to_an_interface_action() {
        let mut report = usb_report(0x10 | 0x80 | 0x02, 0);
        report[9] = 0x01 | 0x02 | 0x20;
        let buttons = parse(&report, Some(Transport::Usb)).unwrap();
        assert_eq!(held_actions(&buttons), ["right", "search", "options", "previousTab", "nextTab", "menu"]);
    }

    #[test]
    fn reads_the_stick_sideways_over_bluetooth() {
        let mut report = vec![0u8; 78];
        report[0] = 0x31;
        report[2..6].fill(STICK_CENTER);
        report[9] = DPAD_NONE;
        report[2] = 230;
        let buttons = parse(&report, Some(Transport::Bluetooth)).unwrap();
        assert_eq!(held_actions(&buttons), ["right"]);
        report[2] = 150;
        assert!(held_actions(&parse(&report, Some(Transport::Bluetooth)).unwrap()).is_empty());
    }

    #[test]
    fn reports_only_new_presses() {
        let held = Buttons { ps: true, cross: true, ..Buttons::default() };
        let next = Buttons { ps: true, cross: false, circle: true, ..Buttons::default() };
        assert_eq!(newly_pressed(held, next), vec![PadButton::Circle]);
    }
}
