//! Dos modos de ventana: overlay (con el atajo) y ventana normal (bandeja o acceso directo).
use crate::state::AppState;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager, Runtime};

fn set_mode<R: Runtime>(app: &AppHandle<R>, overlay: bool) {
    if let Some(st) = app.try_state::<AppState>() {
        st.overlay_mode.store(overlay, Ordering::Relaxed);
    }
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_always_on_top(overlay);
        let _ = w.set_skip_taskbar(overlay);
    }
    let _ = app.emit("window-mode", if overlay { "overlay" } else { "window" });
}

fn show<R: Runtime>(app: &AppHandle<R>) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Abre como ventana normal: aparece en la barra de tareas y no queda encima de todo.
pub fn show_window<R: Runtime>(app: &AppHandle<R>) {
    set_mode(app, false);
    show(app);
}

/// Abre como overlay encima del juego.
pub fn show_overlay<R: Runtime>(app: &AppHandle<R>) {
    set_mode(app, true);
    show(app);
}

pub fn is_overlay<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<AppState>().map(|s| s.overlay_mode.load(Ordering::Relaxed)).unwrap_or(false)
}

pub fn hide<R: Runtime>(app: &AppHandle<R>) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
}

pub fn minimize<R: Runtime>(app: &AppHandle<R>) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.minimize();
    }
}

/// Atajo: si está a la vista y enfocada se oculta; si no, aparece como overlay.
pub fn toggle_overlay<R: Runtime>(app: &AppHandle<R>) {
    if let Some(w) = app.get_webview_window("main") {
        if w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false) && !w.is_minimized().unwrap_or(false) {
            hide(app);
        } else {
            show_overlay(app);
        }
    }
}
