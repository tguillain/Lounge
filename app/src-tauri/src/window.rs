use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder};

use crate::settings;

pub const MAIN_LABEL: &str = "main";
pub const BROWSER_ARGS: &str =
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required";

#[derive(Default)]
pub struct WindowState {
    closed_for_game: AtomicBool,
}

impl WindowState {
    pub fn closed_for_game(&self) -> bool {
        self.closed_for_game.load(Ordering::SeqCst)
    }
}

pub fn build_main(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == MAIN_LABEL)
        .cloned()
        .ok_or(tauri::Error::WindowNotFound)?;
    let fullscreen = settings::path(app).map(|path| settings::load(&path).start_fullscreen).unwrap_or(false);
    let window = WebviewWindowBuilder::from_config(app, &config)?
        .fullscreen(fullscreen)
        .additional_browser_args(BROWSER_ARGS)
        .build()?;
    if let Some(icon) = app.default_window_icon() {
        window.set_icon(icon.clone())?;
    }
    Ok(window)
}

pub fn close_for_game(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN_LABEL) else {
        return;
    };
    app.state::<WindowState>().closed_for_game.store(true, Ordering::SeqCst);
    let _ = window.destroy();
}

/// macOS shows a window over another app's full-screen game only when its app
/// has no Dock icon. Lounge's own window is closed during a game, so it takes
/// that role for the Quick Menu and comes back to the Dock with its window.
#[cfg(target_os = "macos")]
pub fn become_overlay(app: &AppHandle) {
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
}

#[cfg(not(target_os = "macos"))]
pub fn become_overlay(_app: &AppHandle) {}

#[cfg(target_os = "macos")]
fn become_app(app: &AppHandle) {
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
}

#[cfg(not(target_os = "macos"))]
fn become_app(_app: &AppHandle) {}

pub fn open_main(app: &AppHandle) {
    become_app(app);
    if let Some(window) = app.get_webview_window(MAIN_LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        if let Ok(window) = build_main(&app) {
            let _ = window.set_focus();
        }
        app.state::<WindowState>().closed_for_game.store(false, Ordering::SeqCst);
    });
}
