mod achievements;
mod audio;
mod autostart;
mod controllers;
mod convert;
mod details;
mod dualsense_output;
mod epic;
mod folder;
mod focus;
mod friends;
mod game;
mod game_controllers;
mod history;
mod lightbar;
mod phone_pads;
mod nx_settings;
mod logo;
mod owned;
mod pad;
mod pad_log;
mod playtime;
mod power;
mod process;
mod psn;
mod quick_menu;
mod session;
mod settings;
mod shortcut;
mod steam;
mod steam_install;
mod switch;
mod update;
mod vdf;
mod watcher;
mod window;
mod xbox;

use std::path::PathBuf;

use serde::Serialize;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, RunEvent};
use tauri_plugin_opener::OpenerExt;

use game::Game;
use session::SessionState;
use window::WindowState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionInfo {
    game_id: String,
    started_at: u64,
    game: Option<Game>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Preferences {
    start_with_windows: bool,
    start_with_windows_available: bool,
    start_fullscreen: bool,
    vibration: bool,
    show_friends: bool,
    sounds: bool,
    lightbar: bool,
    quick_menu_shortcut: Option<String>,
    pinned_friends: Vec<String>,
    version: String,
    can_update: bool,
}

const ALLOWED_LAUNCH_PREFIXES: [&str; 4] =
    ["steam://rungameid/", "steam://install/", "steam://joinlobby/", "com.epicgames.launcher://apps/"];
const STEAM_API_KEY_PAGE: &str = "https://steamcommunity.com/dev/apikey";
const RELEASES_PAGE: &str = "https://github.com/tguillain/lounge/releases";
const GAME_BAR_SETTINGS: &str = "ms-settings:gaming-gamebar";
const ONE_INSTANCE_ONLY: bool = !cfg!(debug_assertions);

#[tauri::command]
async fn get_friends() -> Result<friends::FriendsResult, String> {
    tauri::async_runtime::spawn_blocking(friends::load).await.map_err(|error| error.to_string())
}

#[tauri::command]
async fn get_psn_friends() -> Result<friends::FriendsResult, String> {
    tauri::async_runtime::spawn_blocking(psn::load).await.map_err(|error| error.to_string())
}

#[tauri::command]
async fn connect_psn(token: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || psn::connect(&token))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
fn disconnect_psn() -> Result<(), String> {
    psn::disconnect()
}

#[tauri::command]
fn open_psn_page(app: tauri::AppHandle, page: String) -> Result<(), String> {
    let url = match page.as_str() {
        "sign-in" => psn::SIGN_IN_PAGE,
        "token" => psn::TOKEN_PAGE,
        _ => return Err(format!("Unknown page: {page}")),
    };
    app.opener().open_url(url, None::<&str>).map_err(|error| error.to_string())
}

#[tauri::command]
fn set_friend_pinned(app: tauri::AppHandle, friend_id: String, pinned: bool) -> Result<(), String> {
    settings::set_friend_pinned(&settings::path(&app)?, &friend_id, pinned)
}

#[tauri::command]
async fn get_owned_games(app: tauri::AppHandle) -> Result<owned::OwnedResult, String> {
    let hidden = settings::load(&settings::path(&app)?).hidden_games;
    tauri::async_runtime::spawn_blocking(move || owned::load(&hidden)).await.map_err(|error| error.to_string())
}

#[tauri::command]
async fn get_steam_libraries() -> Result<Vec<steam_install::Library>, String> {
    tauri::async_runtime::spawn_blocking(steam_install::libraries).await.map_err(|error| error.to_string())
}

#[tauri::command]
fn install_steam_game(app: tauri::AppHandle, app_id: u32, name: String) -> Result<(), String> {
    steam_install::start(&app, app_id, name)
}

#[tauri::command]
fn bring_lounge_back(app: tauri::AppHandle) {
    steam_install::bring_lounge_back(&app);
}

#[tauri::command]
async fn get_play_history(app: tauri::AppHandle) -> Vec<history::PlaySession> {
    let mut sessions = history::path(&app).map(|path| history::load(&path)).unwrap_or_default();
    if let Some(current) = session::current(&app) {
        sessions.push(history::PlaySession {
            game_id: current.game_id,
            start: current.started_at_ms / 1000,
            end: session::now_ms() / 1000,
        });
    }
    sessions
}

#[tauri::command]
async fn get_achievements(app_id: u32) -> Result<achievements::AchievementsResult, String> {
    tauri::async_runtime::spawn_blocking(move || achievements::load(app_id))
        .await
        .map_err(|error| error.to_string())
}

fn play_log(app: &tauri::AppHandle) -> playtime::PlayLog {
    playtime::path(app).map(|path| playtime::load(&path)).unwrap_or_default()
}

fn find_game(game_id: &str, logo_cache: Option<&std::path::Path>, play_log: &playtime::PlayLog) -> Option<Game> {
    match session::steam_app_id(game_id) {
        Some(app_id) => steam::find_game(app_id, logo_cache),
        None if game_id.starts_with(switch::GAME_PREFIX) => {
            let art_cache = logo_cache.and_then(|dir| dir.parent()).map(switch_art_dir);
            switch::find_game(game_id, play_log, art_cache.as_deref())
        }
        None => epic::find_game(game_id, play_log),
    }
}

fn switch_art_dir(cache_dir: &std::path::Path) -> PathBuf {
    let dir = cache_dir.join("switch");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn switch_art_cache(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path().app_cache_dir().ok().map(|dir| switch_art_dir(&dir))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SwitchSetup {
    available: bool,
    #[serde(flatten)]
    config: Option<switch::Config>,
    engine_found: bool,
    keys_found: bool,
    converting: Option<convert::Progress>,
}

#[tauri::command]
fn get_switch_setup() -> SwitchSetup {
    let config = switch::config();
    SwitchSetup {
        available: cfg!(target_os = "macos"),
        engine_found: config
            .as_ref()
            .and_then(|config| config.engine_dir.as_ref())
            .is_some_and(|dir| dir.join(switch::BUILD_SCRIPT).is_file()),
        keys_found: config.as_ref().is_some_and(|config| config.keys_file.is_file()),
        config,
        converting: convert::current(),
    }
}

#[tauri::command]
fn set_switch_path(app: tauri::AppHandle, which: settings::SwitchPath, value: Option<String>) -> Result<SwitchSetup, String> {
    let path = settings::path(&app)?;
    settings::set_switch_path(&path, which, value)?;
    switch::configure(&settings::load(&path));
    Ok(get_switch_setup())
}

#[tauri::command]
fn open_switch_folder(which: settings::SwitchPath) -> Result<(), String> {
    let config = switch::config().ok_or("Switch games aren't set up yet.")?;
    let folder = match which {
        settings::SwitchPath::GamesDir => config.games_dir,
        settings::SwitchPath::DumpsDir => {
            let _ = std::fs::create_dir_all(&config.dumps_dir);
            config.dumps_dir
        }
        settings::SwitchPath::KeysFile => config.keys_file.parent().map(PathBuf::from).unwrap_or_default(),
        settings::SwitchPath::EngineDir => config.engine_dir.ok_or("Lounge hasn't found nxnative yet.")?,
    };
    folder::open(&folder)
}

#[tauri::command]
fn convert_switch_game(app: tauri::AppHandle, dump_id: String) -> Result<(), String> {
    convert::start(&app, &dump_id)
}

#[tauri::command]
fn cancel_switch_conversion() -> Result<(), String> {
    convert::cancel()
}

fn switch_app(game_id: &str) -> Result<switch::App, String> {
    switch::app(game_id).ok_or_else(|| "Lounge couldn't find this game's app any more.".to_string())
}

#[tauri::command]
async fn get_switch_game_settings(game_id: String) -> Result<Vec<nx_settings::Setting>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let app = switch_app(&game_id)?;
        Ok(nx_settings::load(&app.path, &app.bundle_id))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn set_switch_game_setting(game_id: String, env: String, value: String) -> Result<Vec<nx_settings::Setting>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let app = switch_app(&game_id)?;
        nx_settings::choose(&app.path, &app.bundle_id, &env, &value)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn reset_switch_game_settings(game_id: String) -> Result<Vec<nx_settings::Setting>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let app = switch_app(&game_id)?;
        Ok(nx_settings::reset(&app.path, &app.bundle_id))
    })
    .await
    .map_err(|error| error.to_string())?
}

fn store_cache_dir(app: &tauri::AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_cache_dir().ok()?.join("store");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

#[tauri::command]
async fn get_game_details(app: tauri::AppHandle, game_id: String) -> Result<details::GameDetails, String> {
    let Some(app_id) = session::steam_app_id(&game_id) else {
        let install_dir = tauri::async_runtime::spawn_blocking(move || session::install_dir(&game_id))
            .await
            .map_err(|error| error.to_string())?;
        return Ok(details::GameDetails {
            install_dir: install_dir.map(|dir| dir.to_string_lossy().into_owned()),
            ..details::GameDetails::default()
        });
    };
    let cache = store_cache_dir(&app);
    let found = tauri::async_runtime::spawn_blocking(move || details::load(app_id, cache.as_deref()))
        .await
        .map_err(|error| error.to_string())?;
    if !found.screenshots.is_empty()
        && let Some(dir) = details::screenshots_dir(app_id)
    {
        let _ = app.asset_protocol_scope().allow_directory(dir, true);
    }
    Ok(found)
}

#[tauri::command]
fn open_game_folder(game_id: String) -> Result<(), String> {
    let folder = session::install_dir(&game_id).ok_or("Lounge couldn't find where this game is installed.")?;
    folder::open(&folder)
}

#[tauri::command]
async fn save_steam_api_key(key: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || friends::save_key(&key))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
fn forget_steam_api_key() -> Result<(), String> {
    friends::forget_key()
}

#[tauri::command]
fn open_steam_api_key_page(app: tauri::AppHandle) -> Result<(), String> {
    app.opener().open_url(STEAM_API_KEY_PAGE, None::<&str>).map_err(|error| error.to_string())
}

#[tauri::command]
fn open_game_bar_settings(app: tauri::AppHandle) -> Result<(), String> {
    app.opener().open_url(GAME_BAR_SETTINGS, None::<&str>).map_err(|error| error.to_string())
}

#[tauri::command]
fn open_releases_page(app: tauri::AppHandle) -> Result<(), String> {
    app.opener().open_url(RELEASES_PAGE, None::<&str>).map_err(|error| error.to_string())
}

#[tauri::command]
async fn check_for_update(app: tauri::AppHandle) -> Result<Option<update::AvailableUpdate>, String> {
    update::check(&app).await
}

#[tauri::command]
async fn install_update(app: tauri::AppHandle) -> Result<(), String> {
    update::install(&app).await
}

#[tauri::command]
fn get_controller_family() -> quick_menu::Family {
    quick_menu::last_family()
}

#[tauri::command]
fn get_controller_battery(controllers: tauri::State<'_, controllers::Controllers>) -> Option<pad::Battery> {
    controllers.shown_battery()
}

#[tauri::command]
async fn switch_game_takes_phones(game_id: String) -> bool {
    tauri::async_runtime::spawn_blocking(move || switch::app(&game_id).is_some_and(|app| switch::takes_remote_pads(&app.path)))
        .await
        .unwrap_or(false)
}

#[tauri::command]
fn get_playstation_layout(app: tauri::AppHandle) -> Result<Vec<u8>, String> {
    Ok(settings::load(&settings::path(&app)?).playstation_layout.into_iter().collect())
}

#[tauri::command]
fn set_playstation_layout(app: tauri::AppHandle, player: u8, playstation: bool) -> Result<Vec<u8>, String> {
    let path = settings::path(&app)?;
    settings::set_playstation_layout(&path, player, playstation)?;
    phone_pads::send_layout(&app, player, playstation);
    Ok(settings::load(&path).playstation_layout.into_iter().collect())
}

#[tauri::command]
async fn start_phone_pads(app: tauri::AppHandle) -> Result<phone_pads::PhoneLink, String> {
    tauri::async_runtime::spawn_blocking(move || phone_pads::start(&app)).await.map_err(|error| error.to_string())?
}

#[tauri::command]
fn get_controllers(controllers: tauri::State<'_, controllers::Controllers>) -> Vec<controllers::Controller> {
    controllers.list()
}

/// The color of a game's artwork: what the DualSense light bar shows and what
/// the focused button casts on screen.
async fn color_of_art(app: &tauri::AppHandle, image: Option<String>, fallback_hue: f32) -> Result<[u8; 3], String> {
    let colors_app = app.clone();
    let color = tauri::async_runtime::spawn_blocking(move || {
        image
            .filter(|path| !path.starts_with("http"))
            .and_then(|path| colors_app.state::<lightbar::ColorCache>().color_of(&path))
    })
    .await
    .map_err(|error| error.to_string())?;
    Ok(color.unwrap_or_else(|| lightbar::hue_color(fallback_hue)))
}

#[tauri::command]
async fn set_lightbar(app: tauri::AppHandle, image: Option<String>, fallback_hue: f32) -> Result<(), String> {
    let color = color_of_art(&app, image, fallback_hue).await?;
    app.state::<pad::PadControl>().set_light(Some(color));
    Ok(())
}

#[tauri::command]
async fn get_art_color(app: tauri::AppHandle, image: Option<String>, fallback_hue: f32) -> Result<[u8; 3], String> {
    color_of_art(&app, image, fallback_hue).await
}

/// Which stores are on this computer, for the screen shown without any game.
#[derive(serde::Serialize)]
struct Stores {
    steam: bool,
    epic: bool,
}

#[tauri::command]
fn get_stores() -> Stores {
    Stores { steam: steam::steam_root().is_some(), epic: epic::is_present() }
}

#[tauri::command]
fn release_lightbar(pad: tauri::State<'_, pad::PadControl>) {
    pad.set_light(None);
}

#[tauri::command]
async fn get_audio_outputs() -> Result<Vec<audio::AudioOutput>, String> {
    tauri::async_runtime::spawn_blocking(audio::list).await.map_err(|error| error.to_string())?
}

#[tauri::command]
async fn set_audio_output(id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || audio::set_current(&id))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn get_volume() -> Result<audio::Volume, String> {
    tauri::async_runtime::spawn_blocking(audio::volume).await.map_err(|error| error.to_string())?
}

#[tauri::command]
async fn set_volume(level: u8) -> Result<audio::Volume, String> {
    tauri::async_runtime::spawn_blocking(move || audio::set_level(level))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn set_muted(muted: bool) -> Result<audio::Volume, String> {
    tauri::async_runtime::spawn_blocking(move || audio::set_muted(muted))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn power(action: power::PowerAction) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || power::run(action))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
fn quit_lounge(app: tauri::AppHandle) {
    app.exit(0);
}

#[tauri::command]
fn pulse_controller(pad: tauri::State<'_, pad::PadControl>) {
    pad.pulse();
}

#[tauri::command]
fn is_dualsense_read_by_lounge(pad: tauri::State<'_, pad::PadControl>) -> bool {
    pad.connected()
}

fn logo_cache_dir(app: &tauri::AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_cache_dir().ok()?.join("logos");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

#[tauri::command]
fn get_preferences(app: tauri::AppHandle) -> Result<Preferences, String> {
    let saved = settings::load(&settings::path(&app)?);
    Ok(Preferences {
        start_with_windows: autostart::is_enabled(),
        start_with_windows_available: autostart::AVAILABLE,
        start_fullscreen: saved.start_fullscreen,
        vibration: saved.vibration,
        show_friends: saved.show_friends,
        sounds: saved.sounds,
        lightbar: saved.lightbar,
        quick_menu_shortcut: saved.quick_menu_shortcut,
        pinned_friends: saved.pinned_friends.into_iter().collect(),
        version: app.package_info().version.to_string(),
        can_update: update::AVAILABLE,
    })
}

#[tauri::command]
fn set_start_with_windows(enabled: bool) -> Result<(), String> {
    autostart::set_enabled(enabled)
}

#[tauri::command]
fn set_toggle(app: tauri::AppHandle, toggle: settings::Toggle, enabled: bool) -> Result<(), String> {
    settings::set_toggle(&settings::path(&app)?, toggle, enabled)
}

#[tauri::command]
async fn set_quick_menu_shortcut(app: tauri::AppHandle, shortcut: Option<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || shortcut::change(&app, shortcut.as_deref()))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn get_library(app: tauri::AppHandle) -> Result<Vec<Game>, String> {
    let logo_cache = logo_cache_dir(&app);
    let hidden = settings::load(&settings::path(&app)?).hidden_games;
    let log = play_log(&app);
    let art_cache = switch_art_cache(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let converting = convert::current();
        let mut games: Vec<Game> = steam::scan(logo_cache.as_deref())
            .into_iter()
            .chain(epic::scan(&log))
            .chain(switch::scan(&log, art_cache.as_deref(), converting.as_ref()))
            .collect();
        for game in &mut games {
            game.hidden = hidden.contains(&game.id);
        }
        games.sort_by(|a, b| b.last_played.cmp(&a.last_played).then_with(|| a.name.cmp(&b.name)));
        games
    })
    .await
    .map_err(|error| error.to_string())
}

#[tauri::command]
fn set_game_hidden(app: tauri::AppHandle, game_id: String, hidden: bool) -> Result<(), String> {
    settings::set_hidden(&settings::path(&app)?, &game_id, hidden)
}

#[tauri::command]
async fn get_session(app: tauri::AppHandle) -> Result<Option<SessionInfo>, String> {
    let Some(current) = session::current(&app) else {
        return Ok(None);
    };
    let logo_cache = logo_cache_dir(&app);
    let log = play_log(&app);
    let game_id = current.game_id.clone();
    let game = tauri::async_runtime::spawn_blocking(move || find_game(&game_id, logo_cache.as_deref(), &log))
        .await
        .map_err(|error| error.to_string())?;
    Ok(Some(SessionInfo { game_id: current.game_id, started_at: current.started_at_ms, game }))
}

async fn focus_running_game(app: &tauri::AppHandle) {
    if let Some(current) = session::current(app) {
        let _ = tauri::async_runtime::spawn_blocking(move || session::focus_game(&current.game_id)).await;
    }
}

#[tauri::command]
async fn quick_menu_resume(app: tauri::AppHandle) {
    if cfg!(target_os = "macos") {
        quick_menu::close(&app);
        quick_menu::give_back_to_game(&app);
        return;
    }
    focus_running_game(&app).await;
    quick_menu::close(&app);
}

#[tauri::command]
async fn back_to_game(app: tauri::AppHandle) -> Result<(), String> {
    if session::current(&app).is_none() {
        return Err("No game is running".into());
    }
    focus_running_game(&app).await;
    window::close_for_game(&app);
    Ok(())
}

#[tauri::command]
async fn quick_menu_open_lounge(app: tauri::AppHandle) {
    quick_menu::close(&app);
    window::open_main(&app);
}

#[tauri::command]
async fn quick_menu_open_settings(app: tauri::AppHandle) {
    app.state::<quick_menu::SettingsRequest>().ask();
    quick_menu::close(&app);
    window::open_main(&app);
    let _ = app.emit_to(window::MAIN_LABEL, quick_menu::OPEN_SETTINGS_EVENT, ());
}

#[tauri::command]
fn take_settings_request(request: tauri::State<'_, quick_menu::SettingsRequest>) -> bool {
    request.take()
}

#[tauri::command]
async fn quick_menu_quit_game(app: tauri::AppHandle) -> Result<(), String> {
    let current = session::current(&app).ok_or("No game is running")?;
    tauri::async_runtime::spawn_blocking(move || session::kill_game(&current.game_id))
        .await
        .map_err(|error| error.to_string())??;
    quick_menu::close(&app);
    Ok(())
}

#[tauri::command]
fn launch_game(app: tauri::AppHandle, uri: String) -> Result<(), String> {
    if let Some(game_id) = uri.strip_prefix(switch::LAUNCH_PREFIX) {
        let layout: Vec<u8> = settings::path(&app).map(|path| settings::load(&path).playstation_layout.into_iter().collect()).unwrap_or_default();
        return switch::launch(game_id, phone_pads::game_socket(&app).as_deref(), &layout);
    }
    if !ALLOWED_LAUNCH_PREFIXES.iter().any(|prefix| uri.starts_with(prefix)) {
        return Err(format!("Refused launch link: {uri}"));
    }
    app.opener().open_url(uri, None::<&str>).map_err(|error| error.to_string())
}

fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open Lounge", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("Lounge")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => window::open_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                window::open_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();
    if ONE_INSTANCE_ONLY {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| window::open_main(app)));
    }
    let app = builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(shortcut::plugin())
        .manage(update::UpdateState::default())
        .manage(lightbar::ColorCache::default())
        .manage(controllers::Controllers::default())
        .manage(WindowState::default())
        .manage(SessionState::default())
        .manage(quick_menu::SettingsRequest::default())
        .setup(|app| {
            let scope = app.asset_protocol_scope();
            if let Some(root) = steam::steam_root() {
                let _ = scope.allow_directory(steam::image_cache_dir(&root), true);
            }
            if let Some(logos) = logo_cache_dir(app.handle()) {
                let _ = scope.allow_directory(logos, false);
            }
            if cfg!(target_os = "macos") {
                if let Ok(path) = settings::path(app.handle()) {
                    switch::configure(&settings::load(&path));
                }
                convert::init(app.handle());
                if let Some(art) = switch_art_cache(app.handle()) {
                    let _ = scope.allow_directory(art, false);
                }
            }
            window::build_main(app.handle())?;
            build_tray(app)?;
            watcher::spawn(app.handle().clone());
            app.manage(pad_log::PadLog::default());
            pad::spawn(app.handle().clone());
            xbox::spawn(app.handle().clone());
            game_controllers::spawn(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_library,
            set_game_hidden,
            get_preferences,
            set_start_with_windows,
            set_toggle,
            set_quick_menu_shortcut,
            open_releases_page,
            check_for_update,
            install_update,
            pulse_controller,
            power,
            quit_lounge,
            get_audio_outputs,
            set_audio_output,
            get_volume,
            set_volume,
            set_muted,
            quick_menu_open_settings,
            take_settings_request,
            get_controller_battery,
            get_controllers,
            start_phone_pads,
            get_playstation_layout,
            set_playstation_layout,
            switch_game_takes_phones,
            get_controller_family,
            open_game_bar_settings,
            is_dualsense_read_by_lounge,
            set_lightbar,
            release_lightbar,
            get_art_color,
            get_stores,
            launch_game,
            get_session,
            get_friends,
            get_psn_friends,
            connect_psn,
            disconnect_psn,
            open_psn_page,
            set_friend_pinned,
            get_achievements,
            get_play_history,
            get_owned_games,
            get_steam_libraries,
            install_steam_game,
            bring_lounge_back,
            get_game_details,
            open_game_folder,
            save_steam_api_key,
            forget_steam_api_key,
            open_steam_api_key_page,
            back_to_game,
            quick_menu_resume,
            quick_menu_open_lounge,
            quick_menu_quit_game,
            get_switch_setup,
            set_switch_path,
            open_switch_folder,
            convert_switch_game,
            cancel_switch_conversion,
            get_switch_game_settings,
            set_switch_game_setting,
            reset_switch_game_settings
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app, event| {
        if let RunEvent::ExitRequested { code: None, api, .. } = event {
            if app.state::<WindowState>().closed_for_game() {
                api.prevent_exit();
            }
        }
    });
}
