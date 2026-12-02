//! Every controller Lounge reads, whatever reads it (DualSense over HID,
//! XInput on Windows, Apple's GameController on the Mac), each with a player
//! number: the lowest one free when it connects, as a console numbers them.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::pad::Battery;

pub const CHANGED_EVENT: &str = "controllers-changed";
pub const PRESSED_EVENT: &str = "controller-pressed";
pub const BATTERY_EVENT: &str = "controller-battery";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    DualSense,
    Xbox,
    Phone,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Controller {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub player: u8,
    pub wireless: Option<bool>,
    pub battery: Option<Battery>,
}

#[derive(Default)]
pub struct Controllers(Mutex<Vec<Controller>>);

impl Controllers {
    fn with<T>(&self, change: impl FnOnce(&mut Vec<Controller>) -> T) -> T {
        let mut list = self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        change(&mut list)
    }

    pub fn list(&self) -> Vec<Controller> {
        self.with(|list| {
            let mut sorted = list.clone();
            sorted.sort_by_key(|controller| controller.player);
            sorted
        })
    }

    pub fn player_of(&self, id: &str) -> Option<u8> {
        self.with(|list| list.iter().find(|controller| controller.id == id).map(|controller| controller.player))
    }

    /// What the clock shows: player 1's battery, or the next player's that has one.
    pub fn shown_battery(&self) -> Option<Battery> {
        self.list().into_iter().find_map(|controller| controller.battery)
    }
}

pub fn lowest_free_player(taken: &[u8]) -> u8 {
    (1..=u8::MAX).find(|player| !taken.contains(player)).unwrap_or(u8::MAX)
}

fn state(app: &AppHandle) -> tauri::State<'_, Controllers> {
    app.state::<Controllers>()
}

fn changed(app: &AppHandle, battery_before: Option<Battery>) {
    let controllers = state(app);
    let _ = app.emit(CHANGED_EVENT, controllers.list());
    let battery = controllers.shown_battery();
    if battery != battery_before {
        let _ = app.emit(BATTERY_EVENT, battery);
    }
}

/// Adds a controller, or leaves it as it is when it's already there. Returns its player number.
pub fn connect(app: &AppHandle, id: &str, name: &str, kind: Kind, wireless: Option<bool>) -> u8 {
    let controllers = state(app);
    let before = controllers.shown_battery();
    let (player, added) = controllers.with(|list| {
        if let Some(known) = list.iter().find(|controller| controller.id == id) {
            return (known.player, false);
        }
        let taken: Vec<u8> = list.iter().map(|controller| controller.player).collect();
        let player = lowest_free_player(&taken);
        list.push(Controller { id: id.to_string(), name: name.to_string(), kind, player, wireless, battery: None });
        (player, true)
    });
    if added {
        changed(app, before);
    }
    player
}

pub fn disconnect(app: &AppHandle, id: &str) {
    let controllers = state(app);
    let before = controllers.shown_battery();
    let removed = controllers.with(|list| {
        let count = list.len();
        list.retain(|controller| controller.id != id);
        list.len() != count
    });
    if removed {
        changed(app, before);
    }
}

/// Keeps only the controllers of one reader that are still connected.
pub fn keep_only(app: &AppHandle, prefix: &str, connected: &[String]) {
    let gone: Vec<String> = state(app).with(|list| {
        list.iter()
            .filter(|controller| controller.id.starts_with(prefix) && !connected.contains(&controller.id))
            .map(|controller| controller.id.clone())
            .collect()
    });
    for id in gone {
        disconnect(app, &id);
    }
}

pub fn set_battery(app: &AppHandle, id: &str, battery: Option<Battery>) {
    let controllers = state(app);
    let before = controllers.shown_battery();
    let updated = controllers.with(|list| match list.iter_mut().find(|controller| controller.id == id) {
        Some(controller) if controller.battery != battery => {
            controller.battery = battery;
            true
        }
        _ => false,
    });
    if updated {
        changed(app, before);
    }
}

/// The game numbers a phone itself (nxnative answers its player): the
/// Players screen shows that number, and a controller that had it moves to
/// the lowest one free.
pub fn set_player(app: &AppHandle, id: &str, player: u8) {
    let controllers = state(app);
    let before = controllers.shown_battery();
    let changed_any = controllers.with(|list| {
        let Some(index) = list.iter().position(|controller| controller.id == id) else {
            return false;
        };
        if list[index].player == player {
            return false;
        }
        list[index].player = player;
        let taken: Vec<u8> = list.iter().map(|controller| controller.player).collect();
        if let Some(other) = list.iter().position(|controller| controller.id != id && controller.player == player) {
            let free = lowest_free_player(&taken);
            list[other].player = free;
        }
        true
    });
    if changed_any {
        changed(app, before);
    }
}

/// A button was pressed on this controller: the Players screen lights its card.
pub fn pressed(app: &AppHandle, id: &str) {
    let _ = app.emit(PRESSED_EVENT, id);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_players_as_a_console_does() {
        assert_eq!(lowest_free_player(&[]), 1);
        assert_eq!(lowest_free_player(&[1, 2]), 3);
        assert_eq!(lowest_free_player(&[2, 3]), 1);
        assert_eq!(lowest_free_player(&[1, 3]), 2);
    }

    #[test]
    fn shows_the_battery_of_the_lowest_player_that_has_one() {
        let controllers = Controllers::default();
        let battery = Battery { percent: 55, charging: false };
        controllers.with(|list| {
            list.push(Controller { id: "b".into(), name: "DualSense".into(), kind: Kind::DualSense, player: 2, wireless: Some(true), battery: Some(battery) });
            list.push(Controller { id: "a".into(), name: "Xbox".into(), kind: Kind::Xbox, player: 1, wireless: None, battery: None });
        });
        assert_eq!(controllers.list()[0].id, "a");
        assert_eq!(controllers.shown_battery(), Some(battery));
        assert_eq!(controllers.player_of("b"), Some(2));
    }
}
