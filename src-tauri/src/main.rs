// Sin ventana de consola en Windows (release).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod account;
mod commands;
mod overlay;
mod presence;
mod sell;
mod state;

use state::{AppState, CatalogStatus};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::ShortcutState;
use wfm_core::api::{load_catalog, ApiClient, PROD_BASE_URL};
use wfm_core::store::{Store, SETTINGS};

/// Carga el catálogo (caché o red) y actualiza el estado.
pub async fn load_catalog_into_state(app: &AppHandle) {
    let state = app.state::<AppState>();
    *state.catalog_status.write().unwrap() = CatalogStatus { source: "Loading".into(), error: None };
    let result = load_catalog(&state.api, &state.store).await;
    let status = match result {
        Ok((cat, src)) => {
            *state.catalog.write().unwrap() = Some(cat);
            CatalogStatus { source: format!("{src:?}"), error: None }
        }
        Err(e) => CatalogStatus { source: "Error".into(), error: Some(e.to_string()) },
    };
    *state.catalog_status.write().unwrap() = status;
}

/// Menú de la bandeja en el idioma de la app.
pub fn tray_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    use wfm_core::i18n::tr;
    let open = MenuItem::with_id(app, "open", tr("Abrir", "Open"), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", tr("Salir", "Quit"), true, None::<&str>)?;
    Menu::with_items(app, &[&open, &quit])
}

/// Al cambiar de idioma: vuelve a armar el menú de la bandeja.
pub fn refresh_tray(app: &AppHandle) {
    if let (Some(tray), Ok(menu)) = (app.tray_by_id("main"), tray_menu(app)) {
        let _ = tray.set_menu(Some(menu));
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| overlay::show_window(app)))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec!["--hidden"])))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        overlay::toggle_overlay(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let state = AppState::new(ApiClient::new(PROD_BASE_URL), Store::new(dir));
            let settings = state.settings.lock().unwrap().clone();
            app.manage(state);
            let handle = app.handle().clone();
            let st = app.state::<AppState>();
            commands::apply_hotkey(&handle, &st, &settings.hotkey, &settings.hotkey);

            // En cada arranque se vuelve a registrar el inicio con Windows con la ruta actual del
            // ejecutable: así sobrevive a reinstalaciones y al cambio de nombre de la app.
            let autolaunch = app.autolaunch();
            if settings.autostart {
                if let Err(e) = autolaunch.enable() {
                    eprintln!("No pude activar el inicio con Windows: {e}");
                }
            } else if autolaunch.is_enabled().unwrap_or(false) {
                let _ = autolaunch.disable();
            }
            if !settings.first_run_done {
                let mut s = settings.clone();
                s.first_run_done = true;
                let _ = st.store.save(SETTINGS, &s);
                *st.settings.lock().unwrap() = s;
            }
            // Al abrirla a mano se muestra; al arrancar con Windows (--hidden) queda en la bandeja.
            if !std::env::args().any(|a| a == "--hidden") {
                overlay::show_window(&handle);
            }

            let menu = tray_menu(&handle)?;
            TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().cloned().expect("ícono"))
                .tooltip("Hexframe")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "open" => overlay::show_window(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        overlay::show_window(tray.app_handle());
                    }
                })
                .build(app)?;

            let h = handle.clone();
            tauri::async_runtime::spawn(async move {
                load_catalog_into_state(&h).await;
                let store = h.state::<AppState>().store.clone();
                let idx = wfm_core::images::load_image_index(&store).await;
                *h.state::<AppState>().images.write().unwrap() = idx;
            });
            presence::spawn(handle.clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::catalog_status,
            commands::retry_catalog,
            commands::search_items,
            commands::get_item,
            commands::get_orders,
            commands::get_only_maxed,
            commands::set_only_maxed,
            commands::copy_whisper,
            commands::compare_set,
            commands::recents,
            commands::push_recent,
            commands::favorites,
            commands::is_favorite,
            commands::toggle_favorite,
            commands::cart,
            commands::cart_count,
            commands::cart_add,
            commands::cart_remove,
            commands::cart_set_quantity,
            commands::cart_refresh,
            commands::cart_copy_whisper,
            commands::settings,
            commands::save_settings,
            commands::hide_window,
            commands::minimize_window,
            commands::window_mode,
            commands::rotations,
            account::account_status,
            account::login_start,
            account::logout,
            presence::presence_get,
            presence::presence_set,
            presence::presence_auto,
            commands::set_language,
            commands::finish_welcome,
            commands::set_fissure_mode,
            sell::my_orders,
            sell::suggest_price,
            sell::create_order,
            sell::update_my_order,
            sell::close_my_order,
            sell::delete_my_order,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar la app");
}
