//! Phones as controllers, for Switch games on the Mac. The Players screen
//! shows a QR code; a phone that scans it opens a controller page that Lounge
//! serves on the local network, and every press goes, through Lounge, to the
//! game's remote controller socket (nxnative's DM_REMOTE_PADS, see its
//! pad_remote.h). The game answers each phone's player number, which goes back
//! to the phone, and sets each player's button layout when the phone asks.
//!
//! The address carries a random token, made anew each time Lounge starts: a
//! device that hasn't scanned the code can't connect.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

pub const GAME_SOCKET: &str = "pads.sock";
const LOUNGE_SOCKET: &str = "lounge-pads.sock";

/// What the Players screen shows to invite phones.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneLink {
    pub url: String,
    pub qr_svg: String,
}

/// The socket a Switch game listens on for remote controllers.
pub fn game_socket(app: &AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_cache_dir().ok()?;
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join(GAME_SOCKET))
}

/// What a phone's page sends.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum FromPhone {
    Hello { id: String },
    Pad { b: u64, lx: i32, ly: i32 },
    Layout { ps: bool },
}

/// A phone's name for the game: its page's own id, kept to what nxnative takes.
pub fn pad_id(raw: &str) -> Option<String> {
    let clean: String = raw.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(16).collect();
    (!clean.is_empty()).then(|| format!("phone-{clean}"))
}

pub fn pad_message(id: &str, buttons: u64, lx: i32, ly: i32) -> String {
    const STICK_MAX: i32 = 32767;
    format!("pad {id} {:x} {} {} 0 0\n", buttons & 0xFFFF, lx.clamp(-STICK_MAX, STICK_MAX), ly.clamp(-STICK_MAX, STICK_MAX))
}

/// Changes a player's layout in the game running now, if it listens for
/// remote controllers; a game that doesn't gets it at its next start.
#[cfg(unix)]
pub fn send_layout(app: &AppHandle, player: u8, playstation: bool) {
    if let Some(socket) = game_socket(app)
        && let Ok(sender) = std::os::unix::net::UnixDatagram::unbound()
    {
        let _ = sender.send_to(layout_message(player, playstation).as_bytes(), socket);
    }
}

#[cfg(not(unix))]
pub fn send_layout(_app: &AppHandle, _player: u8, _playstation: bool) {}

pub fn layout_message(player: u8, playstation: bool) -> String {
    format!("layout {player} {}\n", if playstation { "playstation" } else { "nintendo" })
}

/// The game's answer `player <id> <n>`.
pub fn parse_player(reply: &str) -> Option<(String, u8)> {
    let mut words = reply.split_whitespace();
    if words.next()? != "player" {
        return None;
    }
    let id = words.next()?.to_string();
    let player = words.next()?.parse().ok()?;
    words.next().is_none().then_some((id, player))
}

#[cfg(target_os = "macos")]
pub use platform::start;

#[cfg(not(target_os = "macos"))]
pub fn start(_app: &AppHandle) -> Result<PhoneLink, String> {
    Err("Phones as controllers work with Switch games on the Mac.".into())
}

#[cfg(target_os = "macos")]
mod platform {
    use std::collections::HashMap;
    use std::net::{IpAddr, SocketAddr, UdpSocket};
    use std::os::unix::net::UnixDatagram;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex, OnceLock};
    use std::thread;

    use axum::Router;
    use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
    use axum::extract::{Query, State};
    use axum::http::{StatusCode, header};
    use axum::response::{IntoResponse, Response};
    use axum::routing::get;
    use qrcode::QrCode;
    use qrcode::render::svg;
    use serde::Deserialize;
    use tauri::AppHandle;
    use tokio::sync::mpsc;

    use super::{FromPhone, LOUNGE_SOCKET, PhoneLink, game_socket, layout_message, pad_id, pad_message, parse_player};
    use crate::controllers::{self, Kind};

    const PORT: u16 = 47613;
    const PAGE: &str = include_str!("../phone/index.html");

    struct Phone {
        to_page: mpsc::UnboundedSender<String>,
        player: Option<u8>,
        playstation: bool,
    }

    struct Hub {
        app: AppHandle,
        token: String,
        game: PathBuf,
        socket: UnixDatagram,
        phones: Mutex<HashMap<String, Phone>>,
    }

    impl Hub {
        fn send(&self, message: &str) {
            let _ = self.socket.send_to(message.as_bytes(), &self.game);
        }

        fn phones(&self) -> std::sync::MutexGuard<'_, HashMap<String, Phone>> {
            self.phones.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
        }
    }

    static LINK: OnceLock<Result<PhoneLink, String>> = OnceLock::new();

    /// Starts the server the first time, then gives the same address.
    pub fn start(app: &AppHandle) -> Result<PhoneLink, String> {
        LINK.get_or_init(|| launch(app)).clone()
    }

    fn launch(app: &AppHandle) -> Result<PhoneLink, String> {
        let ip = local_ip().ok_or("This Mac isn't on a network: connect it to the same Wi-Fi as the phones.")?;
        let game = game_socket(app).ok_or("Lounge couldn't find its cache folder.")?;
        let own = game.with_file_name(LOUNGE_SOCKET);
        let _ = std::fs::remove_file(&own);
        let socket = UnixDatagram::bind(&own).map_err(|error| format!("Couldn't open Lounge's controller socket: {error}"))?;
        let mut token = [0u8; 16];
        getrandom::getrandom(&mut token).map_err(|error| error.to_string())?;
        let token: String = token.iter().map(|byte| format!("{byte:02x}")).collect();
        let replies = socket.try_clone().map_err(|error| error.to_string())?;
        let hub = Arc::new(Hub { app: app.clone(), token: token.clone(), game, socket, phones: Mutex::new(HashMap::new()) });

        let listener = std::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], PORT)))
            .or_else(|_| std::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], 0))))
            .map_err(|error| format!("Couldn't open the phones' page: {error}"))?;
        listener.set_nonblocking(true).map_err(|error| error.to_string())?;
        let port = listener.local_addr().map_err(|error| error.to_string())?.port();

        let reader = hub.clone();
        thread::spawn(move || read_replies(&reader, &replies));

        let router = Router::new().route("/", get(page)).route("/ws", get(connect)).with_state(hub);
        tauri::async_runtime::spawn(async move {
            if let Ok(listener) = tokio::net::TcpListener::from_std(listener) {
                let _ = axum::serve(listener, router).await;
            }
        });

        let url = format!("http://{ip}:{port}/?t={token}");
        let qr_svg = QrCode::new(url.as_bytes())
            .map_err(|error| error.to_string())?
            .render::<svg::Color>()
            .min_dimensions(220, 220)
            .quiet_zone(true)
            .dark_color(svg::Color("#0a0a0c"))
            .light_color(svg::Color("#ffffff"))
            .build();
        Ok(PhoneLink { url, qr_svg })
    }

    /// The address phones reach this Mac at: the one its traffic to the
    /// outside would leave from. Connecting a UDP socket sends nothing.
    fn local_ip() -> Option<IpAddr> {
        let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
        socket.connect("192.0.2.1:9").ok()?;
        let ip = socket.local_addr().ok()?.ip();
        (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
    }

    #[derive(Deserialize)]
    struct Token {
        t: Option<String>,
    }

    fn allowed(hub: &Hub, token: &Token) -> bool {
        token.t.as_deref().is_some_and(|given| constant_time_eq(given.as_bytes(), hub.token.as_bytes()))
    }

    fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
        a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
    }

    async fn page(State(hub): State<Arc<Hub>>, Query(token): Query<Token>) -> Response {
        if !allowed(&hub, &token) {
            return (StatusCode::FORBIDDEN, "Scan the QR code on Lounge's Players screen.").into_response();
        }
        ([(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-store")], PAGE).into_response()
    }

    async fn connect(State(hub): State<Arc<Hub>>, Query(token): Query<Token>, upgrade: WebSocketUpgrade) -> Response {
        if !allowed(&hub, &token) {
            return StatusCode::FORBIDDEN.into_response();
        }
        upgrade.on_upgrade(move |socket| play(hub, socket))
    }

    async fn play(hub: Arc<Hub>, mut socket: WebSocket) {
        let (to_page, mut for_page) = mpsc::unbounded_channel::<String>();
        let mut id: Option<String> = None;
        let mut previous = 0u64;
        loop {
            tokio::select! {
                incoming = socket.recv() => {
                    let Some(Ok(Message::Text(text))) = incoming else {
                        if matches!(incoming, Some(Ok(_))) { continue; }
                        break;
                    };
                    let Ok(message) = serde_json::from_str::<FromPhone>(&text) else { continue };
                    match message {
                        FromPhone::Hello { id: raw } => {
                            let Some(pad) = pad_id(&raw) else { break };
                            controllers::connect(&hub.app, &pad, "Phone", Kind::Phone, Some(true));
                            hub.phones().insert(pad.clone(), Phone { to_page: to_page.clone(), player: None, playstation: false });
                            id = Some(pad);
                        }
                        FromPhone::Pad { b, lx, ly } => {
                            let Some(pad) = &id else { continue };
                            if b & !previous != 0 {
                                controllers::pressed(&hub.app, pad);
                            }
                            previous = b;
                            hub.send(&pad_message(pad, b, lx, ly));
                        }
                        FromPhone::Layout { ps } => {
                            let Some(pad) = &id else { continue };
                            let player = {
                                let mut phones = hub.phones();
                                phones.get_mut(pad).and_then(|phone| { phone.playstation = ps; phone.player })
                            };
                            if let Some(player) = player {
                                hub.send(&layout_message(player, ps));
                            }
                        }
                    }
                }
                Some(out) = for_page.recv() => {
                    if socket.send(Message::Text(out.into())).await.is_err() { break; }
                }
            }
        }
        if let Some(pad) = id {
            hub.send(&format!("bye {pad}\n"));
            hub.phones().remove(&pad);
            controllers::disconnect(&hub.app, &pad);
        }
    }

    /// The game's answers: each phone's player number, sent on to its page,
    /// with the layout it asked for applied to that player.
    fn read_replies(hub: &Hub, socket: &UnixDatagram) {
        let mut buffer = [0u8; 256];
        while let Ok(length) = socket.recv(&mut buffer) {
            let Some((pad, player)) = std::str::from_utf8(&buffer[..length]).ok().and_then(parse_player) else {
                continue;
            };
            let layout = {
                let mut phones = hub.phones();
                phones.get_mut(&pad).map(|phone| {
                    phone.player = Some(player);
                    let _ = phone.to_page.send(format!("{{\"player\":{player}}}"));
                    phone.playstation
                })
            };
            if let Some(playstation) = layout {
                hub.send(&layout_message(player, playstation));
                controllers::set_player(&hub.app, &pad, player);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_a_phone_for_the_game() {
        assert_eq!(pad_id("a1b2-C3").as_deref(), Some("phone-a1b2-C3"));
        assert_eq!(pad_id("<script>").as_deref(), Some("phone-script"));
        assert_eq!(pad_id("0123456789abcdefXYZ").as_deref(), Some("phone-0123456789abcdef"));
        assert_eq!(pad_id("!!!"), None);
    }

    #[test]
    fn speaks_nxnative_s_remote_controller_messages() {
        assert_eq!(pad_message("phone-a", 0x2001, 40000, -12), "pad phone-a 2001 32767 -12 0 0\n");
        assert_eq!(pad_message("phone-a", 1 << 63, 0, 0), "pad phone-a 0 0 0 0 0\n");
        assert_eq!(layout_message(2, true), "layout 2 playstation\n");
        assert_eq!(layout_message(1, false), "layout 1 nintendo\n");
        assert_eq!(parse_player("player phone-a 3\n"), Some(("phone-a".to_string(), 3)));
        assert_eq!(parse_player("player phone-a"), None);
        assert_eq!(parse_player("hello phone-a 3"), None);
    }

    #[test]
    fn reads_what_a_phone_sends() {
        assert_eq!(serde_json::from_str::<FromPhone>(r#"{"t":"hello","id":"x1"}"#).unwrap(), FromPhone::Hello { id: "x1".into() });
        assert_eq!(serde_json::from_str::<FromPhone>(r#"{"t":"pad","b":3,"lx":5,"ly":-5}"#).unwrap(), FromPhone::Pad { b: 3, lx: 5, ly: -5 });
        assert_eq!(serde_json::from_str::<FromPhone>(r#"{"t":"layout","ps":true}"#).unwrap(), FromPhone::Layout { ps: true });
        assert!(serde_json::from_str::<FromPhone>(r#"{"t":"rm -rf"}"#).is_err());
    }
}
