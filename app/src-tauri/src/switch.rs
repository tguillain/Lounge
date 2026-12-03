//! Switch games turned into Mac apps by nxnative (or its NX2Apple fork).
//!
//! Lounge lists two things: the converted apps in the games folder, which play
//! like any other game, and the dumps in the dumps folder that have no app yet,
//! which show as not installed with a Convert button (see `convert`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock, RwLock};

use serde::Serialize;

use crate::game::{Game, GameImages, Store};
use crate::playtime::PlayLog;
use crate::settings::Settings;

pub const GAME_PREFIX: &str = "switch:";
pub const DUMP_PREFIX: &str = "switch-dump:";
pub const LAUNCH_PREFIX: &str = "lounge-switch:";
const DUMP_EXTENSIONS: [&str; 5] = ["nsp", "xci", "nsz", "xcz", "nup"];
const KEYLESS_EXTENSIONS: [&str; 1] = ["nup"];
const NXNATIVE_BUNDLE_PREFIX: &str = "org.nxnative.";
pub const BUILD_SCRIPT: &str = "scripts/build_ipa_from_nsp.py";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub games_dir: PathBuf,
    pub dumps_dir: PathBuf,
    pub keys_file: PathBuf,
    pub engine_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct App {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub icon: Option<PathBuf>,
    pub bundle_id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dump {
    pub id: String,
    pub name: String,
    pub source: PathBuf,
    pub needs_keys: bool,
}

static CONFIG: OnceLock<RwLock<Option<Config>>> = OnceLock::new();

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

pub fn config_from(settings: &Settings) -> Config {
    let home = home();
    let chosen = |value: &Option<String>| value.as_deref().map(PathBuf::from);
    let games_dir = chosen(&settings.switch_games_dir).unwrap_or_else(|| home.join("Games/Switch"));
    let dumps_dir = chosen(&settings.switch_dumps_dir).unwrap_or_else(|| games_dir.join("Dumps"));
    let keys_file = chosen(&settings.switch_keys_file).unwrap_or_else(|| home.join(".switch/prod.keys"));
    let engine_dir = chosen(&settings.switch_engine_dir).or_else(|| find_engine(&home));
    Config { games_dir, dumps_dir, keys_file, engine_dir }
}

/// nxnative's own checkout, or the engine NX2Apple's launcher keeps in ~/NX2Apple.
fn find_engine(home: &Path) -> Option<PathBuf> {
    [home.join("nxnative"), home.join("NX2Apple/engine"), home.join("NX2Apple")]
        .into_iter()
        .find(|dir| dir.join(BUILD_SCRIPT).is_file())
}

pub fn configure(settings: &Settings) {
    let config = config_from(settings);
    let _ = fs::create_dir_all(&config.games_dir);
    *CONFIG.get_or_init(|| RwLock::new(None)).write().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(config);
}

pub fn config() -> Option<Config> {
    CONFIG.get()?.read().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
}

pub fn scan(play_log: &PlayLog, art_cache: Option<&Path>, converting: Option<&crate::convert::Progress>) -> Vec<Game> {
    let Some(config) = config() else {
        return Vec::new();
    };
    let apps = apps(&config.games_dir);
    let converted = crate::convert::converted_sources();
    let app_ids: Vec<&str> = apps.iter().map(|app| app.id.as_str()).collect();
    let pending = dumps(&config.dumps_dir)
        .into_iter()
        .filter(|dump| converted.get(&dump.source).is_none_or(|id| !app_ids.contains(&id.as_str())));
    let mut games: Vec<Game> = apps.iter().map(|app| app_game(app, play_log, art_cache)).collect();
    games.extend(pending.map(|dump| dump_game(&dump, converting)));
    games
}

pub fn find_game(game_id: &str, play_log: &PlayLog, art_cache: Option<&Path>) -> Option<Game> {
    let config = config()?;
    apps(&config.games_dir).iter().find(|app| app.id == game_id).map(|app| app_game(app, play_log, art_cache))
}

pub fn app_path(game_id: &str) -> Option<PathBuf> {
    let config = config()?;
    apps(&config.games_dir).into_iter().find(|app| app.id == game_id).map(|app| app.path)
}

pub fn dump(dump_id: &str) -> Option<Dump> {
    let config = config()?;
    dumps(&config.dumps_dir).into_iter().find(|dump| dump.id == dump_id)
}

/// Lounge shows the game's settings itself, so the game starts straight away
/// without nxnative's settings window (DM_LAUNCHER=0); the choices saved in
/// Lounge apply all the same.
///
/// With `remote_pads`, the game also listens there for remote controllers
/// (DM_REMOTE_PADS): the phones Lounge relays. A game made with an nxnative
/// that predates it ignores the variable.
///
/// The players in `playstation_layout` get A and B, X and Y swapped
/// (DM_PAD_SWAP_ABXY), whatever controller they hold.
pub fn launch(game_id: &str, remote_pads: Option<&Path>, playstation_layout: &[u8]) -> Result<(), String> {
    let path = app_path(game_id).ok_or("Lounge couldn't find this game's app any more.")?;
    let mut command = Command::new("/usr/bin/open");
    command.args(["--env", "DM_LAUNCHER=0"]);
    if let Some(socket) = remote_pads {
        command.arg("--env").arg(format!("DM_REMOTE_PADS={}", socket.display()));
    }
    if let Some(players) = swap_players(playstation_layout) {
        command.arg("--env").arg(format!("DM_PAD_SWAP_ABXY={players}"));
    }
    let status = command
        .arg(&path)
        .status()
        .map_err(|error| error.to_string())?;
    if status.success() { Ok(()) } else { Err(format!("macOS couldn't open {}", path.display())) }
}

/// Whether the game's engine takes remote controllers (nxnative's
/// DM_REMOTE_PADS), which phones need: an engine built without it never names
/// the variable. Read once per build of the app.
pub fn takes_remote_pads(app: &Path) -> bool {
    static SEEN: Mutex<Vec<(PathBuf, std::time::SystemTime, bool)>> = Mutex::new(Vec::new());
    let engine = app.join(ENGINE);
    let Ok(modified) = fs::metadata(&engine).and_then(|meta| meta.modified()) else {
        return false;
    };
    let mut seen = SEEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((_, _, takes)) = seen.iter().find(|(path, when, _)| *path == engine && *when == modified) {
        return *takes;
    }
    let takes = fs::read(&engine).is_ok_and(|bytes| names(&bytes, REMOTE_PADS_VARIABLE));
    seen.retain(|(path, _, _)| *path != engine);
    seen.push((engine, modified, takes));
    takes
}

const ENGINE: &str = "Contents/MacOS/dmhost";
const REMOTE_PADS_VARIABLE: &[u8] = b"DM_REMOTE_PADS";

pub fn names(bytes: &[u8], word: &[u8]) -> bool {
    !word.is_empty() && bytes.windows(word.len()).any(|window| window == word)
}

/// "2,3" for players 2 and 3, as DM_PAD_SWAP_ABXY takes them; None for nobody.
pub fn swap_players(players: &[u8]) -> Option<String> {
    let listed: Vec<String> = players.iter().filter(|player| (1..=8).contains(*player)).map(u8::to_string).collect();
    (!listed.is_empty()).then(|| listed.join(","))
}

pub fn app(game_id: &str) -> Option<App> {
    let config = config()?;
    apps(&config.games_dir).into_iter().find(|app| app.id == game_id)
}

/// Opening an app that already runs brings it to the front, which is how the
/// Quick Menu's Resume and Back to game reach a Switch game.
pub fn open_app(path: &Path) -> Result<(), String> {
    let status = Command::new("/usr/bin/open").arg(path).status().map_err(|error| error.to_string())?;
    if status.success() { Ok(()) } else { Err(format!("macOS couldn't open {}", path.display())) }
}

/// The converted game whose app holds one of these executables.
pub fn running_game(executables: &[PathBuf]) -> Option<String> {
    let config = config()?;
    let apps = apps(&config.games_dir);
    executables
        .iter()
        .find_map(|exe| apps.iter().find(|app| crate::session::is_inside(exe, &app.path)))
        .map(|app| app.id.clone())
}

pub fn apps(games_dir: &Path) -> Vec<App> {
    let Ok(entries) = fs::read_dir(games_dir) else {
        return Vec::new();
    };
    let mut apps: Vec<App> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "app") && path.is_dir())
        .filter_map(|path| read_app(&path))
        .collect();
    apps.sort_by(|a, b| a.name.cmp(&b.name));
    apps
}

fn read_app(path: &Path) -> Option<App> {
    let info: plist::Dictionary = plist::from_file(path.join("Contents/Info.plist")).ok()?;
    let text = |key: &str| info.get(key).and_then(|value| value.as_string()).map(str::to_string);
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    let bundle_id = text("CFBundleIdentifier").unwrap_or_else(|| stem.clone());
    let name = text("CFBundleDisplayName").or_else(|| text("CFBundleName")).unwrap_or(stem);
    let icon = text("CFBundleIconFile").map(|file| {
        let file = if Path::new(&file).extension().is_some() { file } else { format!("{file}.icns") };
        path.join("Contents/Resources").join(file)
    });
    Some(App { id: game_id_of(&bundle_id), name, path: path.to_path_buf(), icon: icon.filter(|icon| icon.is_file()), bundle_id })
}

/// org.nxnative.0100abc… becomes switch:0100ABC…, the title ID the saves use.
pub fn game_id_of(bundle_id: &str) -> String {
    match bundle_id.strip_prefix(NXNATIVE_BUNDLE_PREFIX) {
        Some(title) if title.len() == 16 && title.chars().all(|c| c.is_ascii_hexdigit()) => {
            format!("{GAME_PREFIX}{}", title.to_ascii_uppercase())
        }
        _ => format!("{GAME_PREFIX}{bundle_id}"),
    }
}

/// One game per folder (its NSP / XCI / NSZ / XCZ files, or a Switch 2 dump
/// with base/), or a NUP file on its own.
pub fn dumps(dumps_dir: &Path) -> Vec<Dump> {
    let Ok(entries) = fs::read_dir(dumps_dir) else {
        return Vec::new();
    };
    let mut dumps: Vec<Dump> = entries.flatten().map(|entry| entry.path()).filter_map(|path| read_dump(&path)).collect();
    dumps.sort_by(|a, b| a.name.cmp(&b.name));
    dumps
}

fn read_dump(path: &Path) -> Option<Dump> {
    let file_name = path.file_name()?.to_string_lossy().into_owned();
    if file_name.starts_with('.') || file_name.ends_with("_build") {
        return None;
    }
    let needs_keys = if path.is_dir() {
        if path.join("base").is_dir() {
            false
        } else {
            let extensions = dump_extensions(path);
            if extensions.is_empty() {
                return None;
            }
            !extensions.iter().all(|extension| KEYLESS_EXTENSIONS.contains(&extension.as_str()))
        }
    } else if extension_of(path).is_some_and(|extension| KEYLESS_EXTENSIONS.contains(&extension.as_str())) {
        false
    } else {
        return None;
    };
    let stem = if path.is_dir() { file_name.clone() } else { path.file_stem()?.to_string_lossy().into_owned() };
    Some(Dump { id: format!("{DUMP_PREFIX}{file_name}"), name: clean_name(&stem), source: path.to_path_buf(), needs_keys })
}

fn extension_of(path: &Path) -> Option<String> {
    path.extension().map(|extension| extension.to_string_lossy().to_lowercase())
}

fn dump_extensions(folder: &Path) -> Vec<String> {
    fs::read_dir(folder)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| extension_of(&entry.path()))
                .filter(|extension| DUMP_EXTENSIONS.contains(&extension.as_str()))
                .collect()
        })
        .unwrap_or_default()
}

/// "Super Mario Odyssey [0100000000010000][v0]" reads as "Super Mario Odyssey".
pub fn clean_name(raw: &str) -> String {
    let mut name = String::new();
    let mut depth = 0usize;
    for c in raw.chars() {
        match c {
            '[' | '(' => depth += 1,
            ']' | ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => name.push(if c == '_' { ' ' } else { c }),
            _ => {}
        }
    }
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() { raw.trim().to_string() } else { name }
}

fn app_game(app: &App, play_log: &PlayLog, art_cache: Option<&Path>) -> Game {
    let played = play_log.get(&app.id).copied().unwrap_or_default();
    let art = art_cache.zip(app.icon.as_deref()).and_then(|(cache, icon)| icon_png(icon, &app.id, cache));
    let art = art.map(|path| path.to_string_lossy().into_owned());
    Game {
        id: app.id.clone(),
        store: Store::Switch,
        name: app.name.clone(),
        last_played: played.last_played,
        size_on_disk: folder_size(&app.path),
        play_time: Some(played.minutes),
        recent_play_time: None,
        launch_uri: format!("{LAUNCH_PREFIX}{}", app.id),
        images: GameImages { cover: art.clone(), header: art, ..GameImages::default() },
        installed: true,
        hidden: false,
        download: None,
    }
}

fn dump_game(dump: &Dump, converting: Option<&crate::convert::Progress>) -> Game {
    Game {
        id: dump.id.clone(),
        store: Store::Switch,
        name: dump.name.clone(),
        last_played: 0,
        size_on_disk: folder_size(&dump.source),
        play_time: None,
        recent_play_time: None,
        launch_uri: String::new(),
        images: GameImages::default(),
        installed: false,
        hidden: false,
        download: converting.filter(|progress| progress.dump_id == dump.id).map(crate::convert::Progress::as_download),
    }
}

/// The app's .icns as a PNG the interface can show, made once with sips.
fn icon_png(icon: &Path, game_id: &str, cache: &Path) -> Option<PathBuf> {
    let file: String = game_id.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    let png = cache.join(format!("{file}.png"));
    let fresh = |png: &Path| {
        let modified = |path: &Path| fs::metadata(path).and_then(|meta| meta.modified()).ok();
        matches!((modified(png), modified(icon)), (Some(made), Some(source)) if made >= source)
    };
    if fresh(&png) {
        return Some(png);
    }
    let status = Command::new("/usr/bin/sips")
        .args(["-s", "format", "png", "-Z", "512"])
        .arg(icon)
        .arg("--out")
        .arg(&png)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .ok()?;
    (status.success() && png.is_file()).then_some(png)
}

pub fn folder_size(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if !meta.is_dir() {
        return meta.len();
    }
    fs::read_dir(path)
        .map(|entries| entries.flatten().map(|entry| folder_size(&entry.path())).sum())
        .unwrap_or(0)
}

/// A file name for the app made from a dump: what the dump folder is called,
/// without the characters Finder refuses.
pub fn app_file_name(name: &str) -> String {
    let safe: String = name.chars().map(|c| if matches!(c, '/' | ':' | '\\') { '-' } else { c }).collect();
    format!("{}.app", safe.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("lounge-switch-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn reads_the_title_id_from_nxnative_bundle_ids() {
        assert_eq!(game_id_of("org.nxnative.0100000000010000"), "switch:0100000000010000");
        assert_eq!(game_id_of("org.nxnative.01006a800016e000"), "switch:01006A800016E000");
        assert_eq!(game_id_of("com.example.mygame"), "switch:com.example.mygame");
    }

    #[test]
    fn cleans_dump_names() {
        assert_eq!(clean_name("Super Mario Odyssey [0100000000010000][v0]"), "Super Mario Odyssey");
        assert_eq!(clean_name("Hades_II (US)"), "Hades II");
        assert_eq!(clean_name("[0100000000010000]"), "[0100000000010000]");
    }

    #[test]
    fn finds_dumps_and_whether_they_need_keys() {
        let dir = temp_dir("dumps");
        fs::create_dir_all(dir.join("Mario Wonder")).unwrap();
        fs::write(dir.join("Mario Wonder/game.nsp"), b"").unwrap();
        fs::create_dir_all(dir.join("Bananza/base")).unwrap();
        fs::write(dir.join("Kart World.nup"), b"").unwrap();
        fs::write(dir.join("notes.txt"), b"").unwrap();
        fs::create_dir_all(dir.join("Empty")).unwrap();
        fs::create_dir_all(dir.join("0100000000010000_build")).unwrap();
        let found: Vec<(String, bool)> = dumps(&dir).into_iter().map(|dump| (dump.name, dump.needs_keys)).collect();
        assert_eq!(
            found,
            [("Bananza".to_string(), false), ("Kart World".to_string(), false), ("Mario Wonder".to_string(), true)]
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn reads_a_converted_app() {
        let dir = temp_dir("apps");
        let contents = dir.join("Mario.app/Contents");
        fs::create_dir_all(&contents).unwrap();
        let mut info = plist::Dictionary::new();
        info.insert("CFBundleIdentifier".into(), "org.nxnative.0100000000010000".into());
        info.insert("CFBundleName".into(), "Super Mario Odyssey".into());
        plist::to_file_xml(contents.join("Info.plist"), &info).unwrap();
        fs::create_dir_all(dir.join("Broken.app")).unwrap();
        let found = apps(&dir);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "switch:0100000000010000");
        assert_eq!(found[0].name, "Super Mario Odyssey");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn tells_an_engine_that_takes_phones() {
        let dir = temp_dir("engine");
        let app = dir.join("Game.app");
        fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        assert!(!takes_remote_pads(&app), "no engine");
        fs::write(app.join(ENGINE), b"\0\0DM_PAD_MERGE\0DM_LAUNCHER\0").unwrap();
        assert!(!takes_remote_pads(&app));
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(app.join(ENGINE), b"\0DM_PAD_MERGE\0DM_REMOTE_PADS\0").unwrap();
        assert!(takes_remote_pads(&app), "read again once the engine changed");
        assert!(!names(b"DM_REMOTE_PAD", b"DM_REMOTE_PADS"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn lists_the_players_in_the_playstation_layout() {
        assert_eq!(swap_players(&[2, 3]).as_deref(), Some("2,3"));
        assert_eq!(swap_players(&[]), None);
        assert_eq!(swap_players(&[0, 9]), None);
    }

    #[test]
    fn names_the_app_file_safely() {
        assert_eq!(app_file_name("Zelda: Tears/Kingdom "), "Zelda- Tears-Kingdom.app");
    }
}
