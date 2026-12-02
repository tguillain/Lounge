//! Turns a Switch dump into a Mac app with nxnative's build script, one game
//! at a time, and tells the interface how far it got.
//!
//! The script runs with `--progress json`: one JSON event per line (stage,
//! progress, stage_end, say, game) and no questions asked. A SIGTERM stops it
//! cleanly, tools included, which is what Cancel sends.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::thread;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::game::{Download, DownloadKind, DownloadState};
use crate::switch::{self, BUILD_SCRIPT};

pub const EVENT: &str = "switch-conversion";
const TOOL_PATHS: &str = "/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin";
const PYTHONS: [&str; 3] = ["/opt/homebrew/bin/python3", "/usr/local/bin/python3", "/usr/bin/python3"];

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub dump_id: String,
    pub name: String,
    pub stage: Option<String>,
    pub percent: Option<u8>,
}

impl Progress {
    pub fn as_download(&self) -> Download {
        Download { kind: DownloadKind::Convert, state: DownloadState::Downloading, percent: self.percent }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Running,
    Done,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct News {
    #[serde(flatten)]
    pub progress: Progress,
    pub state: State,
    pub message: Option<String>,
    pub game_id: Option<String>,
}

struct Job {
    progress: Progress,
    pid: u32,
    cancelled: bool,
}

static JOB: Mutex<Option<Job>> = Mutex::new(None);
static CONVERTED_FILE: OnceLock<PathBuf> = OnceLock::new();

fn job() -> std::sync::MutexGuard<'static, Option<Job>> {
    JOB.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn init(app: &AppHandle) {
    if let Ok(dir) = app.path().app_config_dir() {
        let _ = CONVERTED_FILE.set(dir.join("switch-conversions.json"));
    }
}

pub fn current() -> Option<Progress> {
    job().as_ref().map(|job| job.progress.clone())
}

/// Which dump became which game, so a converted dump leaves the list.
pub fn converted_sources() -> BTreeMap<PathBuf, String> {
    CONVERTED_FILE
        .get()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or_default()
}

fn remember_converted(source: &Path, game_id: &str) {
    let Some(path) = CONVERTED_FILE.get() else {
        return;
    };
    let mut converted = converted_sources();
    converted.insert(source.to_path_buf(), game_id.to_string());
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(content) = serde_json::to_string_pretty(&converted) {
        let _ = fs::write(path, content);
    }
}

pub fn python(engine: &Path) -> PathBuf {
    let own = engine.join(".venv/bin/python3");
    if own.is_file() {
        return own;
    }
    PYTHONS.iter().map(PathBuf::from).find(|path| path.is_file()).unwrap_or_else(|| PathBuf::from("python3"))
}

pub fn start<R: Runtime>(app: &AppHandle<R>, dump_id: &str) -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return Err("Switch games can only be converted on a Mac.".into());
    }
    if let Some(running) = current() {
        return Err(format!("Lounge is already converting {}. One game at a time.", running.name));
    }
    let config = switch::config().ok_or("Switch games aren't set up yet.")?;
    let dump = switch::dump(dump_id).ok_or("Lounge couldn't find this dump any more.")?;
    let engine = config
        .engine_dir
        .clone()
        .filter(|dir| dir.join(BUILD_SCRIPT).is_file())
        .ok_or("Lounge needs nxnative to convert games. Install it (or NX2Apple) and choose its folder in Settings.")?;
    if dump.needs_keys && !config.keys_file.is_file() {
        return Err(format!(
            "This dump needs your console's prod.keys. Put them at {} or choose the file in Settings.",
            config.keys_file.display()
        ));
    }
    fs::create_dir_all(&config.games_dir).map_err(|error| error.to_string())?;
    let out = config.games_dir.join(switch::app_file_name(&dump.name));
    let log_path = log_path(app, &dump.name);

    let mut command = Command::new(python(&engine));
    command
        .arg(engine.join(BUILD_SCRIPT))
        .arg(&dump.source)
        .args(["--platform", "mac-app", "--progress", "json", "-o"])
        .arg(&out)
        .current_dir(&engine)
        .env("PATH", TOOL_PATHS)
        .env("PYTHONUNBUFFERED", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped());
    if dump.needs_keys {
        command.arg("-k").arg(&config.keys_file);
    }
    match log_path.as_ref().and_then(|path| File::create(path).ok()) {
        Some(file) => command.stderr(file),
        None => command.stderr(Stdio::null()),
    };
    let mut child = command.spawn().map_err(|error| format!("Couldn't start nxnative: {error}"))?;
    let stdout = child.stdout.take().ok_or("Couldn't read nxnative's progress")?;
    let progress = Progress { dump_id: dump.id.clone(), name: dump.name.clone(), stage: None, percent: Some(0) };
    *job() = Some(Job { progress: progress.clone(), pid: child.id(), cancelled: false });
    emit(app, &progress, State::Running, None, None);

    let app = app.clone();
    thread::spawn(move || {
        let mut parsed = Parsed::default();
        let mut log = log_path.as_ref().and_then(|path| fs::OpenOptions::new().append(true).open(path).ok());
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Some(log) = log.as_mut() {
                let _ = writeln!(log, "{line}");
            }
            if !parsed.apply(&line) {
                continue;
            }
            let latest = Progress { stage: parsed.stage.clone(), percent: parsed.percent(), ..progress.clone() };
            let changed = {
                let mut guard = job();
                match guard.as_mut() {
                    Some(job) if job.progress != latest => {
                        job.progress = latest.clone();
                        true
                    }
                    _ => false,
                }
            };
            if changed {
                emit(&app, &latest, State::Running, None, None);
            }
        }
        let status = child.wait();
        let cancelled = job().take().is_some_and(|job| job.cancelled);
        let succeeded = status.as_ref().is_ok_and(|status| status.success()) && out.is_dir();
        let finished = Progress { stage: None, percent: None, ..progress };
        if succeeded {
            let game_id = switch::apps(&config.games_dir)
                .into_iter()
                .find(|app| app.path == out)
                .map(|app| app.id)
                .or_else(|| parsed.title_id.as_ref().map(|title| format!("{}{title}", switch::GAME_PREFIX)));
            if let Some(game_id) = &game_id {
                remember_converted(&dump.source, game_id);
            }
            emit(&app, &finished, State::Done, None, game_id);
        } else if cancelled {
            emit(&app, &finished, State::Cancelled, None, None);
        } else {
            let reason = parsed.error.clone().unwrap_or_else(|| match &status {
                Ok(status) => format!("nxnative stopped (exit code {})", status.code().unwrap_or(-1)),
                Err(error) => error.to_string(),
            });
            let message = match &log_path {
                Some(path) => format!("{reason} (log: {})", path.display()),
                None => reason,
            };
            emit(&app, &finished, State::Failed, Some(message), None);
        }
    });
    Ok(())
}

pub fn cancel() -> Result<(), String> {
    let mut guard = job();
    let job = guard.as_mut().ok_or("No game is being converted")?;
    job.cancelled = true;
    terminate(job.pid)
}

#[cfg(unix)]
fn terminate(pid: u32) -> Result<(), String> {
    let result = unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    if result == 0 { Ok(()) } else { Err(std::io::Error::last_os_error().to_string()) }
}

#[cfg(not(unix))]
fn terminate(_pid: u32) -> Result<(), String> {
    Err("Not supported on this system".into())
}

fn log_path<R: Runtime>(app: &AppHandle<R>, name: &str) -> Option<PathBuf> {
    let dir = app.path().app_log_dir().ok()?.join("conversions");
    fs::create_dir_all(&dir).ok()?;
    let file: String = name.chars().map(|c| if c.is_alphanumeric() || c == ' ' { c } else { '_' }).collect();
    Some(dir.join(format!("{file}.log")))
}

fn emit<R: Runtime>(app: &AppHandle<R>, progress: &Progress, state: State, message: Option<String>, game_id: Option<String>) {
    let _ = app.emit(EVENT, News { progress: progress.clone(), state, message, game_id });
}

#[derive(Deserialize)]
struct Event {
    ev: String,
    k: Option<u32>,
    n: Option<u32>,
    name: Option<String>,
    step: Option<String>,
    frac: Option<f64>,
    msg: Option<String>,
    title_id: Option<String>,
}

/// What the build's JSON events said so far.
#[derive(Debug, Default, PartialEq)]
pub struct Parsed {
    pub stage_index: u32,
    pub stages: u32,
    pub fraction: f64,
    pub stage: Option<String>,
    pub error: Option<String>,
    pub title_id: Option<String>,
}

impl Parsed {
    /// Reads one line; true when it changed what the interface shows.
    pub fn apply(&mut self, line: &str) -> bool {
        let Ok(event) = serde_json::from_str::<Event>(line) else {
            return false;
        };
        match event.ev.as_str() {
            "stage" => {
                self.stage_index = event.k.unwrap_or(self.stage_index + 1);
                self.stages = event.n.unwrap_or(self.stages).max(self.stage_index);
                self.fraction = 0.0;
                self.stage = event.name.map(|name| with_step(name, event.step));
                true
            }
            "step" => {
                self.fraction = 0.0;
                if let Some(name) = event.name {
                    self.stage = Some(with_step(name, event.step));
                }
                true
            }
            "progress" => {
                self.fraction = event.frac.unwrap_or(self.fraction).clamp(0.0, 1.0);
                true
            }
            "stage_end" => {
                self.fraction = 1.0;
                true
            }
            "say" => {
                if let Some(error) = event.msg.as_deref().and_then(|msg| msg.strip_prefix("[RED]")) {
                    self.error = Some(error.trim().to_string());
                }
                false
            }
            "game" => {
                self.title_id = event.title_id;
                false
            }
            _ => false,
        }
    }

    pub fn percent(&self) -> Option<u8> {
        if self.stages == 0 {
            return Some(0);
        }
        let done = (self.stage_index.saturating_sub(1) as f64 + self.fraction) / self.stages as f64;
        Some((done * 100.0).floor().clamp(0.0, 99.0) as u8)
    }
}

fn with_step(name: String, step: Option<String>) -> String {
    match step.filter(|step| !step.is_empty()) {
        Some(step) => format!("{name} · {step}"),
        None => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_stages_of_a_build() {
        let mut parsed = Parsed::default();
        assert_eq!(parsed.percent(), Some(0));
        assert!(parsed.apply(r#"{"ev":"stage","k":1,"n":4,"name":"extract","step":"","t":1.0}"#));
        assert_eq!(parsed.stage.as_deref(), Some("extract"));
        assert!(parsed.apply(r#"{"ev":"progress","k":1,"name":"extract","step":"","done":5,"total":10,"frac":0.5}"#));
        assert_eq!(parsed.percent(), Some(12));
        assert!(parsed.apply(r#"{"ev":"stage_end","k":1,"name":"extract","ok":true}"#));
        assert!(parsed.apply(r#"{"ev":"stage","k":3,"n":4,"name":"shaders","step":"metal"}"#));
        assert_eq!(parsed.stage.as_deref(), Some("shaders · metal"));
        assert_eq!(parsed.percent(), Some(50));
        assert!(parsed.apply(r#"{"ev":"stage_end","k":4,"name":"pack","ok":true}"#));
    }

    #[test]
    fn never_shows_100_before_the_build_ends() {
        let mut parsed = Parsed::default();
        parsed.apply(r#"{"ev":"stage","k":2,"n":2,"name":"pack"}"#);
        parsed.apply(r#"{"ev":"stage_end","k":2,"name":"pack","ok":true}"#);
        assert_eq!(parsed.percent(), Some(99));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn converts_a_dump_with_a_stand_in_for_nxnative() {
        use std::sync::mpsc;
        use std::time::Duration;
        use tauri::Listener;

        let root = std::env::temp_dir().join(format!("lounge-convert-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (games, dumps, engine) = (root.join("games"), root.join("dumps"), root.join("engine"));
        fs::create_dir_all(dumps.join("Hades II [0100A00019DE0000]")).unwrap();
        fs::write(dumps.join("Hades II [0100A00019DE0000]/game.nsp"), b"").unwrap();
        fs::write(root.join("prod.keys"), b"").unwrap();
        fs::create_dir_all(engine.join("scripts")).unwrap();
        fs::write(
            engine.join(BUILD_SCRIPT),
            r#"import json, os, plistlib, sys
args = sys.argv[1:]
assert "-k" in args and args[args.index("--platform") + 1] == "mac-app"
out = args[args.index("-o") + 1]
print(json.dumps({"ev": "game", "title_id": "0100A00019DE0000"}), flush=True)
for k in (1, 2):
    print(json.dumps({"ev": "stage", "k": k, "n": 2, "name": "stage %d" % k}), flush=True)
    print(json.dumps({"ev": "progress", "k": k, "frac": 0.5}), flush=True)
os.makedirs(out + "/Contents")
with open(out + "/Contents/Info.plist", "wb") as f:
    plistlib.dump({"CFBundleIdentifier": "org.nxnative.0100a00019de0000", "CFBundleName": "Hades II"}, f)
"#,
        )
        .unwrap();
        let settings = crate::settings::Settings {
            switch_games_dir: Some(games.to_string_lossy().into()),
            switch_dumps_dir: Some(dumps.to_string_lossy().into()),
            switch_keys_file: Some(root.join("prod.keys").to_string_lossy().into()),
            switch_engine_dir: Some(engine.to_string_lossy().into()),
            ..Default::default()
        };
        switch::configure(&settings);
        let _ = CONVERTED_FILE.set(root.join("switch-conversions.json"));

        let app = tauri::test::mock_app();
        let (sender, receiver) = mpsc::channel::<String>();
        app.listen_any(EVENT, move |event| {
            let _ = sender.send(event.payload().to_string());
        });
        let dump = switch::dumps(&dumps).remove(0);
        assert!(dump.needs_keys);
        start(app.handle(), &dump.id).unwrap();
        assert!(start(app.handle(), &dump.id).unwrap_err().contains("already converting"));

        let mut news = Vec::new();
        while let Ok(payload) = receiver.recv_timeout(Duration::from_secs(30)) {
            let done = !payload.contains(r#""state":"running""#);
            news.push(payload);
            if done {
                break;
            }
        }
        let last = news.last().unwrap();
        assert!(last.contains(r#""state":"done""#), "{news:?}");
        assert!(last.contains(r#""gameId":"switch:0100A00019DE0000""#), "{last}");
        assert!(news.iter().any(|payload| payload.contains(r#""percent":75"#)), "{news:?}");
        assert_eq!(current(), None);
        let library = switch::scan(&Default::default(), None, None);
        assert_eq!(library.iter().map(|game| (game.id.as_str(), game.installed)).collect::<Vec<_>>(), [("switch:0100A00019DE0000", true)]);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn keeps_the_error_and_the_title_id() {
        let mut parsed = Parsed::default();
        assert!(!parsed.apply(r#"{"ev":"say","msg":"[RED] prod.keys has no key for this game"}"#));
        assert!(!parsed.apply(r#"{"ev":"game","title_id":"0100000000010000","name":"Odyssey"}"#));
        assert!(!parsed.apply("plain text from a tool"));
        assert_eq!(parsed.error.as_deref(), Some("prod.keys has no key for this game"));
        assert_eq!(parsed.title_id.as_deref(), Some("0100000000010000"));
    }
}
