use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default)]
    pub hidden_games: BTreeSet<String>,
    #[serde(default)]
    pub start_fullscreen: bool,
    #[serde(default = "enabled")]
    pub vibration: bool,
    #[serde(default = "enabled")]
    pub show_friends: bool,
    #[serde(default = "enabled")]
    pub sounds: bool,
    #[serde(default = "enabled")]
    pub lightbar: bool,
    #[serde(default)]
    pub quick_menu_shortcut: Option<String>,
    #[serde(default)]
    pub pinned_friends: BTreeSet<String>,
    #[serde(default)]
    pub switch_games_dir: Option<String>,
    #[serde(default)]
    pub switch_dumps_dir: Option<String>,
    #[serde(default)]
    pub switch_keys_file: Option<String>,
    #[serde(default)]
    pub switch_engine_dir: Option<String>,
    /// The players (from 1) who play Switch games in the PlayStation layout:
    /// A and B, X and Y swapped, so ✕ is A.
    #[serde(default)]
    pub playstation_layout: BTreeSet<u8>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hidden_games: BTreeSet::new(),
            start_fullscreen: false,
            vibration: true,
            show_friends: true,
            sounds: true,
            lightbar: true,
            quick_menu_shortcut: None,
            pinned_friends: BTreeSet::new(),
            switch_games_dir: None,
            switch_dumps_dir: None,
            switch_keys_file: None,
            switch_engine_dir: None,
            playstation_layout: BTreeSet::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Toggle {
    StartFullscreen,
    Vibration,
    ShowFriends,
    Sounds,
    Lightbar,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SwitchPath {
    GamesDir,
    DumpsDir,
    KeysFile,
    EngineDir,
}

fn enabled() -> bool {
    true
}

pub fn path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|dir| dir.join("settings.json"))
        .map_err(|error| error.to_string())
}

pub fn load(path: &Path) -> Settings {
    fs::read_to_string(path)
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or_default()
}

pub fn save(path: &Path, settings: &Settings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let content = serde_json::to_string_pretty(settings).map_err(|error| error.to_string())?;
    fs::write(path, content).map_err(|error| error.to_string())
}

pub fn set_hidden(path: &Path, game_id: &str, hidden: bool) -> Result<(), String> {
    let mut settings = load(path);
    if hidden {
        settings.hidden_games.insert(game_id.to_string());
    } else {
        settings.hidden_games.remove(game_id);
    }
    save(path, &settings)
}

pub fn set_toggle(path: &Path, toggle: Toggle, enabled: bool) -> Result<(), String> {
    let mut settings = load(path);
    let field = match toggle {
        Toggle::StartFullscreen => &mut settings.start_fullscreen,
        Toggle::Vibration => &mut settings.vibration,
        Toggle::ShowFriends => &mut settings.show_friends,
        Toggle::Sounds => &mut settings.sounds,
        Toggle::Lightbar => &mut settings.lightbar,
    };
    *field = enabled;
    save(path, &settings)
}

pub fn set_friend_pinned(path: &Path, friend_id: &str, pinned: bool) -> Result<(), String> {
    let mut settings = load(path);
    if pinned {
        settings.pinned_friends.insert(friend_id.to_string());
    } else {
        settings.pinned_friends.remove(friend_id);
    }
    save(path, &settings)
}

pub fn set_quick_menu_shortcut(path: &Path, shortcut: Option<String>) -> Result<(), String> {
    let mut settings = load(path);
    settings.quick_menu_shortcut = shortcut;
    save(path, &settings)
}

pub fn set_switch_path(path: &Path, which: SwitchPath, value: Option<String>) -> Result<(), String> {
    let mut settings = load(path);
    let field = match which {
        SwitchPath::GamesDir => &mut settings.switch_games_dir,
        SwitchPath::DumpsDir => &mut settings.switch_dumps_dir,
        SwitchPath::KeysFile => &mut settings.switch_keys_file,
        SwitchPath::EngineDir => &mut settings.switch_engine_dir,
    };
    *field = value.filter(|value| !value.trim().is_empty());
    save(path, &settings)
}

pub fn set_playstation_layout(path: &Path, player: u8, on: bool) -> Result<(), String> {
    if !(1..=8).contains(&player) {
        return Err(format!("There's no player {player}."));
    }
    let mut settings = load(path);
    if on {
        settings.playstation_layout.insert(player);
    } else {
        settings.playstation_layout.remove(&player);
    }
    save(path, &settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_settings_path(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("lounge-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("settings.json")
    }

    #[test]
    fn starts_empty_when_no_file_exists() {
        assert_eq!(load(&temp_settings_path("missing")), Settings::default());
    }

    #[test]
    fn remembers_and_forgets_a_hidden_game() {
        let path = temp_settings_path("hide");
        set_hidden(&path, "steam:920490", true).unwrap();
        assert!(load(&path).hidden_games.contains("steam:920490"));
        set_hidden(&path, "steam:920490", false).unwrap();
        assert!(load(&path).hidden_games.is_empty());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn tolerates_a_file_from_an_older_version() {
        let settings: Settings = serde_json::from_str(r#"{ "hiddenGames": ["steam:730"] }"#).unwrap();
        assert!(settings.hidden_games.contains("steam:730"));
        assert!(!settings.start_fullscreen);
        assert!(settings.vibration && settings.show_friends && settings.sounds);
    }

    #[test]
    fn changes_one_toggle_and_keeps_everything_else() {
        let path = temp_settings_path("toggles");
        set_hidden(&path, "steam:730", true).unwrap();
        set_toggle(&path, Toggle::StartFullscreen, true).unwrap();
        set_toggle(&path, Toggle::Vibration, false).unwrap();
        let settings = load(&path);
        assert!(settings.start_fullscreen);
        assert!(!settings.vibration);
        assert!(settings.show_friends);
        assert!(settings.hidden_games.contains("steam:730"));
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn pins_and_unpins_a_friend() {
        let path = temp_settings_path("pins");
        set_friend_pinned(&path, "psn:123", true).unwrap();
        set_friend_pinned(&path, "steam:7656", true).unwrap();
        set_friend_pinned(&path, "psn:123", false).unwrap();
        assert_eq!(load(&path).pinned_friends.into_iter().collect::<Vec<_>>(), ["steam:7656"]);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn remembers_and_resets_a_switch_folder() {
        let path = temp_settings_path("switch");
        set_switch_path(&path, SwitchPath::GamesDir, Some("/Users/me/Games/Switch".into())).unwrap();
        assert_eq!(load(&path).switch_games_dir.as_deref(), Some("/Users/me/Games/Switch"));
        set_switch_path(&path, SwitchPath::GamesDir, Some("  ".into())).unwrap();
        assert_eq!(load(&path).switch_games_dir, None);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn remembers_each_player_s_button_layout() {
        let path = temp_settings_path("layout");
        set_playstation_layout(&path, 2, true).unwrap();
        set_playstation_layout(&path, 3, true).unwrap();
        set_playstation_layout(&path, 2, false).unwrap();
        assert_eq!(load(&path).playstation_layout.into_iter().collect::<Vec<_>>(), [3]);
        assert!(set_playstation_layout(&path, 9, true).is_err());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn remembers_and_clears_the_quick_menu_shortcut() {
        let path = temp_settings_path("shortcut");
        assert_eq!(load(&path).quick_menu_shortcut, None);
        set_quick_menu_shortcut(&path, Some("Ctrl+Shift+KeyQ".into())).unwrap();
        assert_eq!(load(&path).quick_menu_shortcut.as_deref(), Some("Ctrl+Shift+KeyQ"));
        set_quick_menu_shortcut(&path, None).unwrap();
        assert_eq!(load(&path).quick_menu_shortcut, None);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
