use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use serde::Serialize;

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::pad::PadButton;
use crate::session;

pub const LABEL: &str = "quickmenu";
pub const OPEN_SETTINGS_EVENT: &str = "open-settings";
pub const FAMILY_EVENT: &str = "controller-family";

/// Which controller drove the Quick Menu last, so it shows the right buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Family {
    PlayStation,
    Xbox,
    Keyboard,
}

static LAST_FAMILY: AtomicU8 = AtomicU8::new(0);

impl Family {
    fn code(self) -> u8 {
        match self {
            Family::PlayStation => 0,
            Family::Xbox => 1,
            Family::Keyboard => 2,
        }
    }

    fn from_code(code: u8) -> Self {
        match code {
            1 => Family::Xbox,
            2 => Family::Keyboard,
            _ => Family::PlayStation,
        }
    }
}

pub fn last_family() -> Family {
    Family::from_code(LAST_FAMILY.load(Ordering::SeqCst))
}

fn remember_family(app: &AppHandle, family: Family) {
    if LAST_FAMILY.swap(family.code(), Ordering::SeqCst) != family.code() {
        let _ = app.emit_to(LABEL, FAMILY_EVENT, family);
    }
}
/// In pixels of a 1920×1080 design: the window holds the 440-pixel panel, 24
/// pixels from the right edge, and the whole width of the shading that keeps it
/// readable over a bright game.
const WINDOW_WIDTH: f64 = 1080.0;

#[derive(Default)]
pub struct SettingsRequest(AtomicBool);

impl SettingsRequest {
    pub fn ask(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn take(&self) -> bool {
        self.0.swap(false, Ordering::SeqCst)
    }
}

#[derive(Debug, PartialEq)]
struct Placement {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// The panel keeps the proportions of the design on any screen: `screen` is
/// the whole monitor in logical pixels.
fn placement(area_x: f64, area_y: f64, area_width: f64, area_height: f64, screen: (f64, f64)) -> Placement {
    // A screen standing upright is measured by its width, or the text would be
    // little more than half its size.
    let design_width = if screen.1 > screen.0 { WINDOW_WIDTH } else { 1920.0 };
    let unit = (screen.0 / design_width).min(screen.1 / 1080.0);
    let width = (WINDOW_WIDTH * unit).round().min(area_width);
    Placement { x: area_x + area_width - width, y: area_y, width, height: area_height }
}

pub fn handle_button(app: &AppHandle, button: PadButton, family: Family) {
    if button == PadButton::Ps {
        if session::current(app).is_some() {
            remember_family(app, family);
            toggle(app);
        } else if let Some(main) = app.get_webview_window(crate::window::MAIN_LABEL)
            && main.is_focused().unwrap_or(false)
        {
            let _ = app.emit_to(crate::window::MAIN_LABEL, "power-button", family);
        }
        return;
    }
    if app.get_webview_window(LABEL).is_some() {
        remember_family(app, family);
        let _ = app.emit_to(LABEL, "pad-action", action_name(button));
    }
}

pub fn toggle_from_keyboard(app: &AppHandle) {
    if session::current(app).is_some() {
        remember_family(app, Family::Keyboard);
        toggle(app);
    }
}

pub fn close(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.destroy();
    }
}

fn toggle(app: &AppHandle) {
    if app.get_webview_window(LABEL).is_some() {
        close(app);
        give_back_to_game(app);
    } else {
        open(app);
    }
}

/// Windows hands the focus back to the game when the panel goes. On macOS the
/// panel made Lounge the active app, and it stays so with no window left: the
/// game would wait for a click before it takes the controller again. So Lounge
/// activates the game itself, which an active app may do, and hides.
#[cfg(target_os = "macos")]
pub fn give_back_to_game(app: &AppHandle) {
    let Some(current) = session::current(app) else {
        return;
    };
    // nxnative's launcher starts the game's host as a second process: the one
    // started last is the game, so it is activated last and keeps the focus.
    let mut process_ids = session::process_ids(&current.game_id);
    process_ids.sort_unstable();
    let _ = app.run_on_main_thread(move || {
        use objc2::MainThreadMarker;
        use objc2_app_kit::{NSApplication, NSApplicationActivationOptions, NSRunningApplication};

        for id in process_ids {
            if let Some(game) = NSRunningApplication::runningApplicationWithProcessIdentifier(id as libc::pid_t) {
                game.activateWithOptions(NSApplicationActivationOptions::empty());
            }
        }
        if let Some(main_thread) = MainThreadMarker::new() {
            NSApplication::sharedApplication(main_thread).hide(None);
        }
    });
}

#[cfg(not(target_os = "macos"))]
pub fn give_back_to_game(_app: &AppHandle) {}

fn open(app: &AppHandle) {
    let monitor = app.primary_monitor().ok().flatten();
    let spot = monitor.map_or_else(
        || placement(0.0, 0.0, 1600.0, 900.0, (1600.0, 900.0)),
        |monitor| {
            let scale = monitor.scale_factor();
            let area = monitor.work_area();
            let size = area.size.to_logical::<f64>(scale);
            let position = area.position.to_logical::<f64>(scale);
            let screen = monitor.size().to_logical::<f64>(scale);
            placement(position.x, position.y, size.width, size.height, (screen.width, screen.height))
        },
    );
    crate::window::become_overlay(app);
    let built = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("quick-menu".into()))
        .title("Lounge")
        .additional_browser_args(crate::window::BROWSER_ARGS)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .inner_size(spot.width, spot.height)
        .position(spot.x, spot.y)
        .focused(true)
        .build();
    if let Ok(window) = built {
        float_over_full_screen(&window);
        let _ = window.set_focus();
    }
}

/// A game in full screen has a Space of its own, where a window of another
/// app never shows, and macOS no longer lets an app in the background come to
/// the front. So the panel joins every Space, full-screen ones included, sits
/// above the game and shows without Lounge becoming the active app (which
/// also takes Lounge being an overlay app then: see window::become_overlay).
#[cfg(target_os = "macos")]
fn float_over_full_screen(window: &tauri::WebviewWindow) {
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};

    const STATUS_WINDOW_LEVEL: isize = 25;
    let panel = window.clone();
    let _ = window.run_on_main_thread(move || {
        let Ok(pointer) = panel.ns_window() else {
            return;
        };
        let ns_window = unsafe { &*(pointer as *const NSWindow) };
        ns_window.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        ns_window.setLevel(STATUS_WINDOW_LEVEL);
        ns_window.orderFrontRegardless();
    });
}

#[cfg(not(target_os = "macos"))]
fn float_over_full_screen(_window: &tauri::WebviewWindow) {}

fn action_name(button: PadButton) -> &'static str {
    match button {
        PadButton::Up => "up",
        PadButton::Down => "down",
        PadButton::Left => "left",
        PadButton::Right => "right",
        PadButton::Cross => "confirm",
        PadButton::Circle => "back",
        PadButton::Triangle => "options",
        PadButton::Ps => "menu",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sits_against_the_right_of_the_usable_area_with_room_for_the_margins() {
        let spot = placement(0.0, 0.0, 1920.0, 1032.0, (1920.0, 1080.0));
        assert_eq!(spot, Placement { x: 840.0, y: 0.0, width: 1080.0, height: 1032.0 });
    }

    #[test]
    fn follows_a_screen_placed_left_of_the_main_one() {
        assert_eq!(placement(-2560.0, 40.0, 2560.0, 1400.0, (2560.0, 1440.0)).x, -1440.0);
    }

    #[test]
    fn shrinks_with_a_smaller_screen() {
        assert_eq!(placement(0.0, 0.0, 1280.0, 672.0, (1280.0, 720.0)).width, 720.0);
    }

    #[test]
    fn keeps_its_size_on_an_upright_screen() {
        assert_eq!(placement(0.0, 0.0, 1080.0, 1872.0, (1080.0, 1920.0)).width, 1080.0);
    }

    #[test]
    fn hands_a_settings_request_over_once() {
        let request = SettingsRequest::default();
        assert!(!request.take());
        request.ask();
        assert!(request.take());
        assert!(!request.take());
    }
}
