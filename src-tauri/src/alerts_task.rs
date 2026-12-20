//! Revisión periódica de favoritos con precio objetivo.
use crate::state::AppState;
use std::time::Duration;
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;
use wfm_core::alerts::due_alerts;

pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            let minutes = app.state::<AppState>().settings.lock().unwrap().alert_interval_min.max(1);
            tokio::time::sleep(Duration::from_secs(minutes as u64 * 60)).await;
            check_once(&app).await;
        }
    });
}

async fn check_once(app: &AppHandle) {
    let state = app.state::<AppState>();
    let favs: Vec<_> = state.favorites.lock().unwrap().items.iter().filter(|f| f.target_price.is_some()).cloned().collect();
    for fav in favs {
        let item = {
            let cat = state.catalog.read().unwrap();
            match cat.as_ref().and_then(|c| c.get(&fav.slug)).cloned() {
                Some(i) => i,
                None => continue,
            }
        };
        // El limitador del cliente reparte las consultas (máx. 3/s).
        let Ok(orders) = state.orders(&fav.slug, true).await else { continue };
        let alert = due_alerts(&fav, &item, &orders, &mut state.alert_tracker.lock().unwrap());
        if let Some(a) = alert {
            let rank = a.rank.map(|r| format!(" (rango {r})")).unwrap_or_default();
            let _ = app
                .notification()
                .builder()
                .title(format!("{}{} a {} p", a.item_name, rank, a.platinum))
                .body(format!("Vendedor: {}. Abre el overlay para comprarlo.", a.seller))
                .show();
            *state.pending_item.lock().unwrap() = Some(a.slug);
        }
    }
}
