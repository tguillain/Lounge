//! On the Mac, the controllers Apple's GameController lists (Xbox, Switch Pro,
//! 8BitDo…), other than the DualSenses Lounge reads over HID: their Home
//! button opens the Quick Menu, as the PS button does, and they drive it.
//! Lounge is in the background during a game, so it asks GameController for
//! the controllers' input there too.

use tauri::AppHandle;

#[cfg(target_os = "macos")]
pub fn spawn(app: AppHandle) {
    platform::spawn(app);
}

#[cfg(not(target_os = "macos"))]
pub fn spawn(_app: AppHandle) {}

/// Which buttons a reading had pressed, by what they do in Lounge.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Pressed {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub confirm: bool,
    pub back: bool,
    pub options: bool,
    pub home: bool,
}

const STICK_THRESHOLD: f32 = 0.5;

/// The stick counts as the d-pad once pushed past half way.
pub fn with_stick(mut pressed: Pressed, x: f32, y: f32) -> Pressed {
    if x.abs() >= STICK_THRESHOLD || y.abs() >= STICK_THRESHOLD {
        if x.abs() >= y.abs() {
            if x > 0.0 { pressed.right = true } else { pressed.left = true }
        } else if y > 0.0 {
            pressed.up = true
        } else {
            pressed.down = true
        }
    }
    pressed
}

pub fn newly_pressed(previous: Pressed, current: Pressed) -> Vec<crate::pad::PadButton> {
    use crate::pad::PadButton;
    [
        (previous.up, current.up, PadButton::Up),
        (previous.down, current.down, PadButton::Down),
        (previous.left, current.left, PadButton::Left),
        (previous.right, current.right, PadButton::Right),
        (previous.confirm, current.confirm, PadButton::Cross),
        (previous.back, current.back, PadButton::Circle),
        (previous.options, current.options, PadButton::Triangle),
        (previous.home, current.home, PadButton::Ps),
    ]
    .into_iter()
    .filter(|(was, is, _)| !was && *is)
    .map(|(_, _, button)| button)
    .collect()
}

/// A DualSense is Lounge's own over HID: GameController lists it too.
pub fn is_read_over_hid(category: &str) -> bool {
    category.eq_ignore_ascii_case("DualSense") || category.eq_ignore_ascii_case("DualSense Edge")
}

#[cfg(target_os = "macos")]
mod platform {
    use std::collections::HashMap;
    use std::thread;
    use std::time::{Duration, Instant};

    use objc2::rc::Retained;
    use objc2_game_controller::{GCController, GCDevice, GCDeviceBatteryState, GCExtendedGamepad};
    use tauri::AppHandle;

    use super::{Pressed, is_read_over_hid, newly_pressed, with_stick};
    use crate::controllers::{self, Kind};
    use crate::pad::Battery;
    use crate::quick_menu::{self, Family};

    const ID_PREFIX: &str = "gc:";
    const FAST_POLL: Duration = Duration::from_millis(25);
    const IDLE_POLL: Duration = Duration::from_millis(500);
    const RESCAN_EVERY: Duration = Duration::from_secs(1);
    const BATTERY_EVERY: Duration = Duration::from_secs(30);

    struct Pad {
        id: String,
        controller: Retained<GCController>,
        gamepad: Retained<GCExtendedGamepad>,
        previous: Pressed,
        family: Family,
    }

    pub fn spawn(app: AppHandle) {
        unsafe { GCController::setShouldMonitorBackgroundEvents(true) };
        thread::spawn(move || {
            let mut pads: Vec<Pad> = Vec::new();
            let mut last_scan = Instant::now() - RESCAN_EVERY;
            let mut last_battery = Instant::now() - BATTERY_EVERY;
            loop {
                if last_scan.elapsed() >= RESCAN_EVERY {
                    last_scan = Instant::now();
                    pads = rescan(&app, pads);
                }
                if last_battery.elapsed() >= BATTERY_EVERY {
                    last_battery = Instant::now();
                    for pad in &pads {
                        controllers::set_battery(&app, &pad.id, battery_of(&pad.controller));
                    }
                }
                for pad in &mut pads {
                    let current = read(&pad.gamepad);
                    let pressed = newly_pressed(pad.previous, current);
                    if !pressed.is_empty() {
                        controllers::pressed(&app, &pad.id);
                    }
                    for button in pressed {
                        quick_menu::handle_button(&app, button, pad.family);
                    }
                    pad.previous = current;
                }
                thread::sleep(if pads.is_empty() { IDLE_POLL } else { FAST_POLL });
            }
        });
    }

    fn rescan(app: &AppHandle, previous: Vec<Pad>) -> Vec<Pad> {
        let mut kept: HashMap<String, Pad> = previous.into_iter().map(|pad| (pad.id.clone(), pad)).collect();
        let mut pads = Vec::new();
        for controller in unsafe { GCController::controllers() }.iter() {
            let category = unsafe { controller.productCategory() }.to_string();
            if is_read_over_hid(&category) {
                continue;
            }
            let Some(gamepad) = (unsafe { controller.extendedGamepad() }) else {
                continue;
            };
            let id = format!("{ID_PREFIX}{:p}", Retained::as_ptr(&controller));
            if let Some(pad) = kept.remove(&id) {
                pads.push(pad);
                continue;
            }
            let name = unsafe { controller.vendorName() }.map(|name| name.to_string()).unwrap_or_else(|| category.clone());
            let xbox = category.to_lowercase().contains("xbox");
            controllers::connect(app, &id, &name, if xbox { Kind::Xbox } else { Kind::Other }, None);
            controllers::set_battery(app, &id, battery_of(&controller));
            pads.push(Pad { id, controller, gamepad, previous: Pressed::default(), family: if xbox { Family::Xbox } else { Family::PlayStation } });
        }
        let ids: Vec<String> = pads.iter().map(|pad| pad.id.clone()).collect();
        controllers::keep_only(app, ID_PREFIX, &ids);
        pads
    }

    fn read(gamepad: &GCExtendedGamepad) -> Pressed {
        unsafe {
            let dpad = gamepad.dpad();
            let stick = gamepad.leftThumbstick();
            let pressed = Pressed {
                up: dpad.up().isPressed(),
                down: dpad.down().isPressed(),
                left: dpad.left().isPressed(),
                right: dpad.right().isPressed(),
                confirm: gamepad.buttonA().isPressed(),
                back: gamepad.buttonB().isPressed(),
                options: gamepad.buttonY().isPressed(),
                home: gamepad.buttonHome().is_some_and(|home| home.isPressed()),
            };
            with_stick(pressed, stick.xAxis().value(), stick.yAxis().value())
        }
    }

    fn battery_of(controller: &GCController) -> Option<Battery> {
        let battery = unsafe { controller.battery() }?;
        let state = unsafe { battery.batteryState() };
        if state == GCDeviceBatteryState::Unknown {
            return None;
        }
        let percent = (unsafe { battery.batteryLevel() } * 100.0).round().clamp(0.0, 100.0) as u8;
        Some(Battery { percent, charging: state == GCDeviceBatteryState::Charging || state == GCDeviceBatteryState::Full })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pad::PadButton;

    #[test]
    fn leaves_dualsenses_to_lounge_s_own_reader() {
        assert!(is_read_over_hid("DualSense"));
        assert!(!is_read_over_hid("Xbox One"));
        assert!(!is_read_over_hid("Switch Pro Controller"));
    }

    #[test]
    fn reads_the_stick_as_the_d_pad() {
        assert!(with_stick(Pressed::default(), 0.9, 0.1).right);
        assert!(with_stick(Pressed::default(), 0.1, 0.9).up);
        assert_eq!(with_stick(Pressed::default(), 0.2, -0.3), Pressed::default());
    }

    #[test]
    fn reports_a_button_once_when_it_goes_down() {
        let home = Pressed { home: true, ..Pressed::default() };
        assert_eq!(newly_pressed(Pressed::default(), home), [PadButton::Ps]);
        assert!(newly_pressed(home, home).is_empty());
    }
}
