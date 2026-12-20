//! Estado compartido de la app.
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, RwLock};
use std::time::{Duration, Instant};
use wfm_core::alerts::AlertTracker;
use wfm_core::api::{ApiClient, ApiError};
use wfm_core::cart::Cart;
use wfm_core::catalog::{Catalog, CatalogItem};
use wfm_core::favorites::Favorites;
use wfm_core::images::ImageIndex;
use wfm_core::models::ApiOrder;
use wfm_core::recents::Recents;
use wfm_core::store::{Settings, Store, CART, FAVORITES, RECENTS, SETTINGS};

/// Cuánto tiempo se reutilizan las órdenes de un artículo antes de volver a pedirlas.
pub const ORDERS_TTL: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, serde::Serialize)]
pub struct CatalogStatus {
    /// "Loading" | "Fresh" | "Cache" | "CacheStale" | "Error"
    pub source: String,
    pub error: Option<String>,
}

pub struct AppState {
    pub api: ApiClient,
    pub store: Store,
    pub catalog: RwLock<Option<Catalog>>,
    pub catalog_status: RwLock<CatalogStatus>,
    /// Imágenes desde WFCD (se carga en segundo plano).
    pub images: RwLock<ImageIndex>,
    /// Filtro "Solo maxeados": solo en memoria, nunca se guarda.
    pub only_maxed: AtomicBool,
    /// true: abierta con el atajo (encima del juego, se oculta al copiar). false: ventana normal.
    pub overlay_mode: AtomicBool,
    pub orders_cache: Mutex<HashMap<String, (Instant, Vec<ApiOrder>)>>,
    pub recents: Mutex<Recents>,
    pub favorites: Mutex<Favorites>,
    pub cart: Mutex<Cart>,
    pub settings: Mutex<Settings>,
    pub hotkey_error: Mutex<Option<String>>,
    pub alert_tracker: Mutex<AlertTracker>,
    /// Artículo del último aviso, para abrirlo al mostrar la ventana.
    pub pending_item: Mutex<Option<String>>,
    /// Rotaciones: se refresca como mucho cada WORLD_TTL.
    pub world: tokio::sync::Mutex<WorldCache>,
    /// Sesión de warframe.market (token en el almacén de Windows).
    pub account: tokio::sync::Mutex<crate::account::AccountState>,
    /// Estado en warframe.market (automático o elegido a mano).
    pub presence: Mutex<crate::presence::PresenceState>,
    pub presence_wake: tokio::sync::Notify,
}

/// Cada cuánto se vuelve a pedir el estado del mundo.
pub const WORLD_TTL: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct WorldCache {
    pub fetched: Option<Instant>,
    pub raw: Option<wfm_core::world::RawWorld>,
    pub error: Option<String>,
    pub arbys: Vec<(i64, String)>,
    pub arbys_fetched: Option<Instant>,
    pub nodes: wfm_core::world::SolNodes,
}

impl AppState {
    pub fn new(api: ApiClient, store: Store) -> Self {
        let mut settings: Settings = store.load(SETTINGS);
        if settings.device_id.is_empty() {
            settings.device_id = format!("hexframe-{}", uuid::Uuid::new_v4());
            let _ = store.save(SETTINGS, &settings);
        }
        let presence = crate::presence::PresenceState::new(settings.status_saved.clone());
        AppState {
            presence: Mutex::new(presence),
            presence_wake: tokio::sync::Notify::new(),
            recents: Mutex::new(store.load(RECENTS)),
            favorites: Mutex::new(store.load(FAVORITES)),
            cart: Mutex::new(store.load(CART)),
            settings: Mutex::new(settings),
            api,
            store,
            catalog: RwLock::new(None),
            catalog_status: RwLock::new(CatalogStatus { source: "Loading".into(), error: None }),
            images: RwLock::new(ImageIndex::default()),
            only_maxed: AtomicBool::new(false),
            overlay_mode: AtomicBool::new(false),
            orders_cache: Mutex::new(HashMap::new()),
            hotkey_error: Mutex::new(None),
            alert_tracker: Mutex::new(AlertTracker::default()),
            pending_item: Mutex::new(None),
            world: tokio::sync::Mutex::new(WorldCache::default()),
            account: tokio::sync::Mutex::new(Default::default()),
        }
    }

    /// Artículo con su detalle (tax, ducados, partes del set). La lista general
    /// no trae esos datos, así que se piden una vez por sesión. Si falla la red,
    /// devuelve lo que haya en el catálogo.
    pub async fn detailed_item(&self, slug: &str) -> Result<CatalogItem, String> {
        let known = {
            let cat = self.catalog.read().unwrap();
            let cat = cat.as_ref().ok_or("El catálogo todavía se está cargando")?;
            let it = cat.get(slug).cloned().ok_or_else(|| format!("No encontré el artículo {slug}"))?;
            (it, cat.is_detailed(slug))
        };
        if known.1 {
            return Ok(known.0);
        }
        match self.api.item(slug).await {
            Ok(d) => {
                let mut cat = self.catalog.write().unwrap();
                let cat = cat.as_mut().ok_or("Catálogo no cargado")?;
                cat.merge_detail(&d);
                Ok(cat.get(slug).cloned().unwrap_or(known.0))
            }
            Err(_) => Ok(known.0),
        }
    }

    /// Órdenes del artículo, usando la caché de 30 s salvo `force`.
    pub async fn orders(&self, slug: &str, force: bool) -> Result<Vec<ApiOrder>, ApiError> {
        if !force {
            if let Some((t, o)) = self.orders_cache.lock().unwrap().get(slug) {
                if t.elapsed() < ORDERS_TTL {
                    return Ok(o.clone());
                }
            }
        }
        let fresh = self.api.orders(slug).await?;
        self.orders_cache.lock().unwrap().insert(slug.to_string(), (Instant::now(), fresh.clone()));
        Ok(fresh)
    }
}
