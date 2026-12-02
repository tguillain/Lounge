//! A converted game's own settings, as nxnative's settings window shows them
//! (docs/frontends.md, "The settings list" and "Saved choices").
//!
//! The list comes from the app's Contents/Resources/dm/launcher.json. The
//! player's choices live in the app's preferences domain (its bundle ID), one
//! string per setting under `launcher.<env>`, and only when they differ from
//! the tested default: the game reads them at every start, from Lounge, Finder
//! or the Dock alike.

use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

const LIST_FILE: &str = "Contents/Resources/dm/launcher.json";
const KEY_PREFIX: &str = "launcher.";
const DEFAULTS: &str = "/usr/bin/defaults";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Setting {
    pub env: String,
    pub kind: Kind,
    pub section: String,
    pub label: String,
    #[serde(default)]
    pub note: String,
    #[serde(rename(deserialize = "default"))]
    pub default_value: String,
    #[serde(default)]
    pub options: Vec<[String; 2]>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub on: Option<String>,
    pub off: Option<String>,
    pub level: Option<String>,
    pub needs: Option<String>,
    /// The value the game starts with: the saved choice when this build still
    /// offers it, else the default. Not in launcher.json.
    #[serde(default, skip_deserializing)]
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Choice,
    Range,
    Toggle,
}

#[derive(Deserialize)]
struct List {
    settings: Vec<Setting>,
}

/// A list the app doesn't have, or can't be read, means no settings to offer.
pub fn read_list(app: &Path) -> Vec<Setting> {
    std::fs::read_to_string(app.join(LIST_FILE))
        .ok()
        .and_then(|content| parse_list(&content))
        .unwrap_or_default()
}

pub fn parse_list(content: &str) -> Option<Vec<Setting>> {
    let list: List = serde_json::from_str(content).ok()?;
    Some(list.settings.into_iter().filter(|setting| setting.env.starts_with("DM_")).collect())
}

/// The value the launcher accepts for this setting, as it checks a saved one.
pub fn offers(setting: &Setting, value: &str) -> bool {
    match setting.kind {
        Kind::Choice => setting.options.iter().any(|[option, _]| option == value),
        Kind::Toggle => setting.on.as_deref() == Some(value) || setting.off.as_deref() == Some(value),
        Kind::Range => match (value.parse::<f64>(), setting.min, setting.max) {
            (Ok(number), Some(min), Some(max)) => number.is_finite() && number >= min - 1e-9 && number <= max + 1e-9,
            _ => false,
        },
    }
}

pub fn resolve(mut settings: Vec<Setting>, saved: &plist::Dictionary) -> Vec<Setting> {
    for setting in &mut settings {
        let chosen = saved
            .get(&format!("{KEY_PREFIX}{}", setting.env))
            .and_then(|value| value.as_string())
            .filter(|value| offers(setting, value));
        setting.value = chosen.unwrap_or(&setting.default_value).to_string();
    }
    settings
}

pub fn load(app: &Path, bundle_id: &str) -> Vec<Setting> {
    resolve(read_list(app), &saved_choices(bundle_id))
}

pub fn choose(app: &Path, bundle_id: &str, env: &str, value: &str) -> Result<Vec<Setting>, String> {
    let list = read_list(app);
    let setting = list.iter().find(|setting| setting.env == env).ok_or("This game has no such setting.")?;
    if !offers(setting, value) {
        return Err(format!("{} can't be {value}.", setting.label));
    }
    let key = format!("{KEY_PREFIX}{env}");
    if same_value(setting, value, &setting.default_value) {
        forget(bundle_id, &key);
    } else {
        run(Command::new(DEFAULTS).args(["write", bundle_id, &key, "-string", value]))?;
    }
    Ok(load(app, bundle_id))
}

/// Back to the tested defaults: the saved choice of every setting goes.
pub fn reset(app: &Path, bundle_id: &str) -> Vec<Setting> {
    for setting in read_list(app) {
        forget(bundle_id, &format!("{KEY_PREFIX}{}", setting.env));
    }
    load(app, bundle_id)
}

fn same_value(setting: &Setting, a: &str, b: &str) -> bool {
    if setting.kind == Kind::Range
        && let (Ok(a), Ok(b)) = (a.parse::<f64>(), b.parse::<f64>())
    {
        return (a - b).abs() < 1e-9;
    }
    a == b
}

fn forget(bundle_id: &str, key: &str) {
    let _ = Command::new(DEFAULTS).args(["delete", bundle_id, key]).output();
}

fn saved_choices(bundle_id: &str) -> plist::Dictionary {
    Command::new(DEFAULTS)
        .args(["export", bundle_id, "-"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| plist::from_bytes(&output.stdout).ok())
        .unwrap_or_default()
}

fn run(command: &mut Command) -> Result<(), String> {
    let output = command.output().map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"{"schema": 1, "game": "0100152000022000", "future": true, "settings": [
        {"env": "DM_OPMODE", "kind": "choice", "section": "Game", "label": "Console mode", "note": "", "default": "1",
         "options": [["1", "Docked"], ["0", "Handheld"]], "level": "basic"},
        {"env": "DM_RUMBLE", "kind": "toggle", "section": "Controls", "label": "Game rumble", "note": "", "default": "1", "on": "1", "off": "0", "level": "basic"},
        {"env": "DM_RUMBLE_GAIN", "kind": "range", "section": "Controls", "label": "Rumble strength", "note": "", "default": "1.0",
         "min": 0.0, "max": 3.0, "step": 0.1, "needs": "DM_RUMBLE=1"}
    ]}"#;

    fn saved(pairs: &[(&str, plist::Value)]) -> plist::Dictionary {
        pairs.iter().map(|(key, value)| (key.to_string(), value.clone())).collect()
    }

    #[test]
    fn reads_the_list_and_ignores_fields_it_does_not_know() {
        let list = parse_list(LIST).unwrap();
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].kind, Kind::Choice);
        assert_eq!(list[0].default_value, "1");
        assert_eq!(list[2].needs.as_deref(), Some("DM_RUMBLE=1"));
    }

    #[test]
    fn checks_values_as_the_launcher_does() {
        let list = parse_list(LIST).unwrap();
        assert!(offers(&list[0], "0"));
        assert!(!offers(&list[0], "2"));
        assert!(offers(&list[1], "0"));
        assert!(!offers(&list[1], "off"));
        assert!(offers(&list[2], "2.5"));
        assert!(!offers(&list[2], "3.5"));
        assert!(!offers(&list[2], "loud"));
    }

    #[test]
    fn starts_from_saved_choices_this_build_still_offers() {
        let list = parse_list(LIST).unwrap();
        let resolved = resolve(
            list,
            &saved(&[
                ("launcher.DM_OPMODE", "0".into()),
                ("launcher.DM_RUMBLE", "maybe".into()),
                ("launcher.DM_RUMBLE_GAIN", plist::Value::Integer(2.into())),
            ]),
        );
        let values: Vec<&str> = resolved.iter().map(|setting| setting.value.as_str()).collect();
        assert_eq!(values, ["0", "1", "1.0"]);
    }

    #[test]
    fn sends_the_default_under_its_own_name() {
        let list = parse_list(LIST).unwrap();
        let json = serde_json::to_value(&list[0]).unwrap();
        assert_eq!(json["defaultValue"], "1");
        assert_eq!(json["options"][1][1], "Handheld");
    }

    #[test]
    fn compares_numbers_as_numbers() {
        let list = parse_list(LIST).unwrap();
        assert!(same_value(&list[2], "1", "1.0"));
        assert!(!same_value(&list[0], "1", "1.0"));
    }
}
