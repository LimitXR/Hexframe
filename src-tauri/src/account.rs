//! Sesión de warframe.market.
//!
//! "Iniciar sesión" abre la página oficial en una ventana aparte: el usuario entra como
//! siempre (Steam, Google o email) y pasa él mismo la verificación de Cloudflare. La app
//! solo toma el token de sesión de esa ventana, lo comprueba con `/me` y lo guarda en el
//! almacén de credenciales de Windows. Nunca ve ni guarda contraseñas.
use crate::state::AppState;
use serde::Serialize;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
use wfm_core::account::{token_candidates, Me};
use wfm_core::api::ApiError;

const LOGIN_LABEL: &str = "wfm-login";
const LOGIN_URL: &str = "https://warframe.market/auth/signin";
const KEYRING_SERVICE: &str = "Hexframe";
const KEYRING_USER: &str = "warframe.market";
const POLL: Duration = Duration::from_millis(1500);
const LOGIN_TIMEOUT: Duration = Duration::from_secs(15 * 60);
/// Copia tokens guardados por la página en localStorage/sessionStorage a una cookie
/// efímera, para poder leerlos igual que las cookies (la página no tiene acceso a la app).
const STORAGE_PROBE: &str = r#"(function(){try{var out=[],re=/eyJ[\w-]+\.[\w-]+\.[\w-]+/g;[window.localStorage,window.sessionStorage].forEach(function(st){for(var i=0;i<st.length;i++){var m=(st.getItem(st.key(i))||'').match(re);if(m)out=out.concat(m);}});if(out.length){document.cookie='hexframe_probe='+encodeURIComponent(out.slice(0,4).join(' '))+';path=/;max-age=60;secure;samesite=strict';}}catch(e){}})();"#;

#[derive(Default)]
pub struct AccountState {
    pub token: Option<String>,
    pub me: Option<Me>,
    /// Ya se intentó cargar el token guardado en este arranque.
    pub loaded: bool,
    /// Último problema al comprobar la sesión (sin conexión, etc.).
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountDto {
    pub logged_in: bool,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub error: Option<String>,
}

fn entry() -> Option<keyring::Entry> {
    keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER).ok()
}

fn load_token() -> Option<String> {
    entry()?.get_password().ok().filter(|t| !t.is_empty())
}

fn save_token(token: &str) -> Result<(), String> {
    entry().ok_or("No pude abrir el almacén de credenciales")?.set_password(token).map_err(|e| e.to_string())
}

fn delete_token() {
    if let Some(e) = entry() {
        let _ = e.delete_credential();
    }
}

fn dto(acc: &AccountState) -> AccountDto {
    AccountDto {
        logged_in: acc.token.is_some(),
        name: acc.me.as_ref().map(|m| m.ingame_name.clone()),
        slug: acc.me.as_ref().map(|m| m.slug.clone()),
        error: acc.error.clone(),
    }
}

/// Token vigente para llamar a la API, o error legible si no hay sesión.
pub async fn token(state: &AppState) -> Result<String, String> {
    ensure_loaded(state).await;
    state.account.lock().await.token.clone().ok_or_else(|| "Iniciá sesión en warframe.market (Configuración)".into())
}

/// Si la API dice que la sesión venció, se borra para pedir login de nuevo.
pub async fn forget_if_unauthorized(app: &AppHandle, state: &AppState, e: &ApiError) {
    if *e == ApiError::Unauthorized {
        delete_token();
        *state.account.lock().await = AccountState { loaded: true, ..Default::default() };
        let _ = app.emit("account-changed", ());
    }
}

async fn ensure_loaded(state: &AppState) {
    let token = {
        let mut acc = state.account.lock().await;
        if acc.loaded {
            return;
        }
        acc.loaded = true;
        acc.token = load_token();
        acc.token.clone()
    };
    let Some(token) = token else { return };
    let result = state.api.me(&token).await;
    let mut acc = state.account.lock().await;
    match result {
        Ok(me) => {
            acc.me = Some(me);
            acc.error = None;
        }
        Err(ApiError::Unauthorized) => {
            delete_token();
            *acc = AccountState { loaded: true, ..Default::default() };
        }
        // Sin conexión: se conserva el token y se reintenta en la próxima consulta.
        Err(e) => {
            acc.loaded = false;
            acc.error = Some(e.to_string());
        }
    }
}

#[tauri::command]
pub async fn account_status(state: State<'_, AppState>) -> Result<AccountDto, String> {
    ensure_loaded(&state).await;
    Ok(dto(&*state.account.lock().await))
}

#[tauri::command]
pub async fn logout(app: AppHandle, state: State<'_, AppState>) -> Result<AccountDto, String> {
    delete_token();
    *state.account.lock().await = AccountState { loaded: true, ..Default::default() };
    let _ = app.emit("account-changed", ());
    Ok(dto(&*state.account.lock().await))
}

/// Abre (o enfoca) la ventana con la página de inicio de sesión y espera la sesión.
#[tauri::command]
pub async fn login_start(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window(LOGIN_LABEL) {
        let _ = w.unminimize();
        let _ = w.set_focus();
        return Ok(());
    }
    let url = url::Url::parse(LOGIN_URL).map_err(|e| e.to_string())?;
    WebviewWindowBuilder::new(&app, LOGIN_LABEL, WebviewUrl::External(url))
        .title("Iniciar sesión en warframe.market")
        .inner_size(560.0, 800.0)
        .center()
        .always_on_top(true)
        .build()
        .map_err(|e| format!("No pude abrir la ventana de inicio de sesión: {e}"))?;
    let h = app.clone();
    tauri::async_runtime::spawn(async move { watch_login(h).await });
    Ok(())
}

/// Lee las cookies de la ventana de login (en otro hilo: en Windows bloquearía el principal).
async fn login_cookies(app: &AppHandle) -> Option<Vec<(String, String)>> {
    let w = app.get_webview_window(LOGIN_LABEL)?;
    let _ = w.eval(STORAGE_PROBE);
    let w2 = w.clone();
    let cookies = tauri::async_runtime::spawn_blocking(move || w2.cookies()).await.ok()?.ok()?;
    let mut out = Vec::new();
    for c in cookies {
        let domain = c.domain().unwrap_or("").to_ascii_lowercase();
        if !domain.is_empty() && !domain.contains("warframe.market") {
            continue;
        }
        if c.name() == "hexframe_probe" {
            let raw = c.value().replace("%20", " ");
            for (i, part) in raw.split(' ').enumerate() {
                out.push((format!("storage{i}"), part.to_string()));
            }
        } else {
            out.push((c.name().to_string(), c.value().to_string()));
        }
    }
    Some(out)
}

async fn watch_login(app: AppHandle) {
    let state = app.state::<AppState>();
    let started = Instant::now();
    let mut tried: Vec<String> = Vec::new();
    let mut diag = Diag::default();
    while started.elapsed() < LOGIN_TIMEOUT {
        tokio::time::sleep(POLL).await;
        let Some(cookies) = login_cookies(&app).await else {
            if app.get_webview_window(LOGIN_LABEL).is_none() {
                diag.write(&app, "ventana cerrada sin sesión");
                let _ = app.emit("login-closed", ());
                return;
            }
            continue;
        };
        diag.note_names(&cookies);
        for cand in token_candidates(&cookies) {
            if tried.contains(&cand) {
                continue;
            }
            tried.push(cand.clone());
            match state.api.me(&cand).await {
                Ok(me) => {
                    let saved = save_token(&cand);
                    {
                        let mut acc = state.account.lock().await;
                        *acc = AccountState { token: Some(cand), me: Some(me.clone()), loaded: true, error: saved.err() };
                    }
                    diag.results.push("candidato aceptado por /me".into());
                    diag.write(&app, &format!("sesión iniciada como {}", me.ingame_name));
                    let _ = app.emit("account-changed", ());
                    if let Some(w) = app.get_webview_window(LOGIN_LABEL) {
                        let _ = w.close();
                    }
                    crate::overlay::show_window(&app);
                    return;
                }
                Err(e) => diag.results.push(format!("candidato rechazado: {e}")),
            }
        }
    }
    diag.write(&app, "tiempo agotado");
    if let Some(w) = app.get_webview_window(LOGIN_LABEL) {
        let _ = w.close();
    }
    let _ = app.emit("login-closed", ());
}

/// Registro para diagnosticar el login: nombres de cookies y resultados, nunca valores.
#[derive(Default)]
struct Diag {
    names: Vec<String>,
    results: Vec<String>,
}

impl Diag {
    fn note_names(&mut self, cookies: &[(String, String)]) {
        for (n, _) in cookies {
            if !self.names.contains(n) {
                self.names.push(n.clone());
            }
        }
    }

    fn write(&self, app: &AppHandle, outcome: &str) {
        let Ok(dir) = app.path().app_data_dir() else { return };
        let text = format!(
            "{}\nresultado: {outcome}\ncookies vistas: {}\n{}\n",
            chrono::Local::now().to_rfc3339(),
            self.names.join(", "),
            self.results.join("\n")
        );
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("login-diag.txt"), text);
    }
}
