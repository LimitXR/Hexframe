//! Estado en warframe.market por su conexión en vivo (WebSocket).
//!
//! Mientras haya sesión, la app mantiene la conexión abierta (de eso depende figurar
//! conectado) y envía el estado que corresponda: el elegido a mano o el automático.
//! El automático solo mira la lista de procesos de Windows cada pocos segundos para
//! saber si Warframe está abierto; no toca ni inyecta nada en el juego.
use crate::state::AppState;
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;
use wfm_core::presence::{is_game_process, Keep, Presence, Status};
use wfm_core::store::SETTINGS;

const SOCKET_URLS: [&str; 2] = ["wss://ws.warframe.market/socket", "wss://warframe.market/socket-v2"];
const GAME_POLL: Duration = Duration::from_secs(5);
const TICK: Duration = Duration::from_secs(5);

pub struct PresenceState {
    pub presence: Presence,
    pub game_running: bool,
    pub connected: bool,
    /// Último estado enviado en esta conexión.
    pub sent: Option<Status>,
}

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

impl PresenceState {
    pub fn new(saved: Option<wfm_core::presence::SavedStatus>) -> Self {
        PresenceState { presence: Presence::from_saved(saved, now_ms()), game_running: false, connected: false, sent: None }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PresenceDto {
    pub logged_in: bool,
    /// Estado que corresponde ahora (lo que ven los demás si hay conexión).
    pub status: Status,
    pub manual: bool,
    /// Hasta cuándo se mantiene (ms epoch). `keep_forever` si es ∞.
    pub keep_until: Option<i64>,
    pub keep_forever: bool,
    pub game_running: bool,
    pub connected: bool,
}

async fn dto(state: &AppState) -> PresenceDto {
    let logged_in = state.account.lock().await.token.is_some();
    let p = state.presence.lock().unwrap();
    let saved = p.presence.saved().cloned();
    PresenceDto {
        logged_in,
        status: p.presence.effective(now_ms(), p.game_running),
        manual: p.presence.is_manual(),
        keep_until: saved.as_ref().and_then(|s| s.until),
        keep_forever: saved.as_ref().is_some_and(|s| s.until.is_none()),
        game_running: p.game_running,
        connected: p.connected,
    }
}

/// Avisa que algo cambió (sesión, elección, juego) para reenviar el estado.
pub fn poke(app: &AppHandle) {
    app.state::<AppState>().presence_wake.notify_one();
}

async fn emit(app: &AppHandle) {
    let d = dto(&app.state::<AppState>()).await;
    let _ = app.emit("presence-changed", d);
}

fn save_choice(state: &AppState) {
    let saved = state.presence.lock().unwrap().presence.saved().cloned();
    let mut s = state.settings.lock().unwrap();
    s.status_saved = saved;
    let _ = state.store.save(SETTINGS, &*s);
}

#[tauri::command]
pub async fn presence_get(state: State<'_, AppState>) -> Result<PresenceDto, String> {
    Ok(dto(&state).await)
}

#[tauri::command]
pub async fn presence_set(status: Status, keep: Keep, app: AppHandle, state: State<'_, AppState>) -> Result<PresenceDto, String> {
    state.presence.lock().unwrap().presence.set_manual(status, keep, now_ms());
    save_choice(&state);
    poke(&app);
    emit(&app).await;
    Ok(dto(&state).await)
}

#[tauri::command]
pub async fn presence_auto(app: AppHandle, state: State<'_, AppState>) -> Result<PresenceDto, String> {
    state.presence.lock().unwrap().presence.set_auto();
    save_choice(&state);
    poke(&app);
    emit(&app).await;
    Ok(dto(&state).await)
}

/// Arranca la vigilancia del juego y la conexión en vivo.
pub fn spawn(app: AppHandle) {
    let a = app.clone();
    tauri::async_runtime::spawn(async move { watch_game(a).await });
    tauri::async_runtime::spawn(async move { socket_loop(app).await });
}

async fn watch_game(app: AppHandle) {
    let mut sys = sysinfo::System::new();
    loop {
        let (s, running) = tauri::async_runtime::spawn_blocking(move || {
            sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
            let running = sys.processes().values().any(|p| is_game_process(&p.name().to_string_lossy()));
            (sys, running)
        })
        .await
        .expect("vigilancia del juego");
        sys = s;
        let changed = {
            let state = app.state::<AppState>();
            let mut p = state.presence.lock().unwrap();
            let changed = p.game_running != running;
            p.game_running = running;
            changed
        };
        if changed {
            poke(&app);
            emit(&app).await;
        }
        tokio::time::sleep(GAME_POLL).await;
    }
}

type Socket = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn connect(token: &str) -> Option<Socket> {
    for url in SOCKET_URLS {
        let Ok(mut req) = url.into_client_request() else { continue };
        let h = req.headers_mut();
        h.insert("Sec-WebSocket-Protocol", "wfm".parse().unwrap());
        if let Ok(v) = format!("Bearer {token}").parse() {
            h.insert("Authorization", v);
        }
        h.insert("User-Agent", concat!("hexframe/", env!("CARGO_PKG_VERSION")).parse().unwrap());
        match tokio::time::timeout(Duration::from_secs(15), tokio_tungstenite::connect_async(req)).await {
            Ok(Ok((ws, _))) => return Some(ws),
            Ok(Err(e)) => eprintln!("WebSocket {url}: {e}"),
            Err(_) => eprintln!("WebSocket {url}: tiempo agotado"),
        }
    }
    None
}

fn command(route: &str, payload: serde_json::Value) -> Message {
    Message::Text(serde_json::json!({ "route": route, "payload": payload, "id": uuid::Uuid::new_v4().to_string() }).to_string().into())
}

async fn socket_loop(app: AppHandle) {
    let mut backoff = Duration::from_secs(5);
    loop {
        let state = app.state::<AppState>();
        let token = crate::account::token(&state).await.ok();
        let Some(token) = token else {
            // Sin sesión: esperar a que inicie sesión.
            let _ = tokio::time::timeout(Duration::from_secs(30), state.presence_wake.notified()).await;
            continue;
        };
        let Some(mut ws) = connect(&token).await else {
            tokio::time::sleep(backoff).await;
            backoff = (backoff * 2).min(Duration::from_secs(120));
            continue;
        };
        let device = state.settings.lock().unwrap().device_id.clone();
        if ws.send(command("@wfm|cmd/auth/signIn", serde_json::json!({ "token": token, "deviceId": device }))).await.is_err() {
            continue;
        }
        backoff = Duration::from_secs(5);
        {
            let mut p = state.presence.lock().unwrap();
            p.connected = true;
            p.sent = None;
        }
        emit(&app).await;
        // Margen para que procese el inicio de sesión antes del primer estado.
        tokio::time::sleep(Duration::from_millis(500)).await;

        loop {
            // ¿Sigue la misma sesión?
            let current = state.account.lock().await.token.clone();
            if current.as_deref() != Some(token.as_str()) {
                let _ = ws.close(None).await;
                break;
            }
            let send = {
                let mut p = state.presence.lock().unwrap();
                let now = now_ms();
                let expired = p.presence.expire(now);
                let eff = p.presence.effective(now, p.game_running);
                let out = (p.sent != Some(eff)).then_some(eff);
                if out.is_some() {
                    p.sent = Some(eff);
                }
                (out, expired)
            };
            if send.1 {
                save_choice(&state);
                emit(&app).await;
            }
            if let Some(s) = send.0 {
                if ws.send(command("@wfm|cmd/status/set", serde_json::json!({ "status": s.as_str() }))).await.is_err() {
                    break;
                }
                emit(&app).await;
            }
            tokio::select! {
                msg = ws.next() => match msg {
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    Some(Ok(Message::Ping(d))) => { let _ = ws.send(Message::Pong(d)).await; }
                    Some(Ok(_)) => {}
                },
                _ = state.presence_wake.notified() => {}
                _ = tokio::time::sleep(TICK) => {}
            }
        }
        {
            let mut p = state.presence.lock().unwrap();
            p.connected = false;
            p.sent = None;
        }
        emit(&app).await;
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}
