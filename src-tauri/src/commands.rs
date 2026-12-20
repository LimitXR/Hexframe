//! Comandos que llama la interfaz. Capa fina: la lógica vive en `wfm-core`.
use crate::overlay;
use crate::state::AppState;
use serde::Serialize;
use std::collections::HashSet;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_global_shortcut::GlobalShortcutExt;
use wfm_core::cart::{Cart, CartLine};
use wfm_core::catalog::CatalogItem;
use wfm_core::favorites::{Favorite, RankMode};
use wfm_core::models::OrderType;
use wfm_core::orders::{lowest_price, visible_orders, OrderRow, OrderView, StatusFilter};
use wfm_core::search::{search, Lang};
use wfm_core::set_compare::{compare_set as core_compare, set_family, set_parts, PartPrice, SetComparison};
use wfm_core::store::{Settings, CART, FAVORITES, RECENTS, SETTINGS};
use wfm_core::whisper::{sell_whisper, whisper};

pub const ASSET_BASE: &str = "https://warframe.market/static/assets/";
const SEARCH_LIMIT: usize = 20;

type CmdResult<T> = Result<T, String>;

pub fn asset_url(path: &Option<String>) -> Option<String> {
    path.as_ref().filter(|p| !p.is_empty()).map(|p| {
        if p.starts_with("http") { p.clone() } else { format!("{ASSET_BASE}{}", p.trim_start_matches('/')) }
    })
}

/// (ícono, miniatura): primero la imagen de WFCD; si no hay, la ruta de warframe.market.
pub fn image_urls(state: &AppState, it: &CatalogItem) -> (Option<String>, Option<String>) {
    match state.images.read().unwrap().image_url(it) {
        Some(u) => (Some(u.clone()), Some(u)),
        None => (asset_url(&it.icon), asset_url(&it.thumb)),
    }
}

/// Nombre para mostrar en el idioma de la app (en español, el oficial si existe).
pub fn display_name(it: &CatalogItem) -> String {
    match wfm_core::i18n::lang() {
        Lang::Es => it.name_es.clone().unwrap_or_else(|| it.name_en.clone()),
        Lang::En => it.name_en.clone(),
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SearchResultDto {
    pub slug: String,
    pub name: String,
    pub other_name: Option<String>,
    pub thumb_url: Option<String>,
}

impl SearchResultDto {
    pub fn with_thumb(mut self, state: &AppState, it: &CatalogItem) -> Self {
        self.thumb_url = image_urls(state, it).1;
        self
    }

    /// Nombre principal en el idioma con el que coincidió la búsqueda. Como segundo nombre:
    /// con la app en español, el inglés (el de warframe.market); con la app en inglés,
    /// el español solo si se buscó en español.
    pub fn from_item(it: &CatalogItem, matched: Lang, app: Lang) -> Self {
        let (name, other) = match (matched, &it.name_es, app) {
            (Lang::Es, Some(es), _) => (es.clone(), Some(it.name_en.clone())),
            (_, es, Lang::Es) => (it.name_en.clone(), es.clone()),
            (_, _, Lang::En) => (it.name_en.clone(), None),
        };
        SearchResultDto { slug: it.slug.clone(), name, other_name: other, thumb_url: asset_url(&it.thumb) }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ItemDto {
    #[serde(flatten)]
    pub item: CatalogItem,
    pub name: String,
    pub icon_url: Option<String>,
    pub thumb_url: Option<String>,
    pub is_ranked: bool,
    /// Efecto por rango (mods y arcanos) y carta de la wiki, en inglés.
    pub effect: Option<wfm_core::images::Effect>,
    /// Set al que pertenece (o el propio set) y sus partes, para saltar entre ellas.
    pub set: Option<SetPartDto>,
    pub parts: Vec<SetPartDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SetPartDto {
    pub slug: String,
    pub name: String,
    pub thumb_url: Option<String>,
    pub quantity: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct FavoriteDto {
    #[serde(flatten)]
    pub favorite: Favorite,
    pub name: String,
    pub thumb_url: Option<String>,
    pub lowest_price: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CartDto {
    pub lines: Vec<CartLine>,
    pub total_platinum: u32,
    pub total_tax: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct SettingsDto {
    #[serde(flatten)]
    pub settings: Settings,
    pub hotkey_error: Option<String>,
}

pub fn item(state: &AppState, slug: &str) -> CmdResult<CatalogItem> {
    let cat = state.catalog.read().unwrap();
    let cat = cat.as_ref().ok_or_else(|| wfm_core::i18n::tr("El catálogo todavía se está cargando", "The catalog is still loading"))?;
    cat.get(slug).cloned().ok_or_else(|| format!("{} {slug}", wfm_core::i18n::tr("No encontré el artículo", "Item not found:")))
}

fn cart_dto(cart: &Cart) -> CartDto {
    CartDto { lines: cart.lines.clone(), total_platinum: cart.total_platinum(), total_tax: cart.total_tax() }
}

/// Copia el mensaje. En modo overlay oculta la ventana y devuelve true.
fn copy_and_hide(app: &AppHandle, text: String) -> CmdResult<bool> {
    app.clipboard().write_text(text).map_err(|e| e.to_string())?;
    let overlay = overlay::is_overlay(app);
    if overlay {
        overlay::hide(app);
    }
    Ok(overlay)
}

#[tauri::command]
pub fn catalog_status(state: State<'_, AppState>) -> crate::state::CatalogStatus {
    state.catalog_status.read().unwrap().clone()
}

#[tauri::command]
pub async fn retry_catalog(app: AppHandle) -> CmdResult<()> {
    crate::load_catalog_into_state(&app).await;
    Ok(())
}

#[tauri::command]
pub fn search_items(query: String, state: State<'_, AppState>) -> Vec<SearchResultDto> {
    let cat = state.catalog.read().unwrap();
    let Some(cat) = cat.as_ref() else { return vec![] };
    search(cat, &query, SEARCH_LIMIT)
        .into_iter()
        .filter_map(|h| cat.get(&h.slug).map(|it| SearchResultDto::from_item(it, h.matched, wfm_core::i18n::lang()).with_thumb(&state, it)))
        .collect()
}

#[tauri::command]
pub async fn get_item(slug: String, state: State<'_, AppState>) -> CmdResult<ItemDto> {
    let it = state.detailed_item(&slug).await?;
    let (icon_url, thumb_url) = image_urls(&state, &it);
    let effect = state.images.read().unwrap().effect(&it).cloned();
    let to_dto = |p: &CatalogItem| SetPartDto {
        slug: p.slug.clone(),
        name: display_name(p),
        thumb_url: image_urls(&state, p).1,
        quantity: p.quantity_in_set,
    };
    let (set, parts) = {
        let cat = state.catalog.read().unwrap();
        match cat.as_ref().and_then(|c| set_family(c, &it)) {
            Some((root, parts)) => (Some(to_dto(root)), parts.into_iter().map(to_dto).collect()),
            None => (None, Vec::new()),
        }
    };
    Ok(ItemDto {
        effect,
        set,
        parts,
        name: display_name(&it),
        icon_url,
        thumb_url,
        is_ranked: it.max_rank.is_some(),
        item: it,
    })
}

#[tauri::command]
pub async fn get_orders(
    slug: String,
    status: StatusFilter,
    min_price: Option<u32>,
    max_price: Option<u32>,
    force: Option<bool>,
    kind: Option<OrderType>,
    state: State<'_, AppState>,
) -> CmdResult<Vec<OrderRow>> {
    let it = item(&state, &slug)?;
    let orders = state.orders(&slug, force.unwrap_or(false)).await.map_err(|e| e.to_string())?;
    let view = OrderView { only_maxed: state.only_maxed.load(Ordering::Relaxed), status, min_price, max_price };
    Ok(visible_orders(&orders, kind.unwrap_or(OrderType::Sell), it.max_rank, &view))
}

#[tauri::command]
pub fn get_only_maxed(state: State<'_, AppState>) -> bool {
    state.only_maxed.load(Ordering::Relaxed)
}

#[tauri::command]
pub fn set_only_maxed(v: bool, state: State<'_, AppState>) {
    state.only_maxed.store(v, Ordering::Relaxed);
}

#[tauri::command]
pub async fn copy_whisper(slug: String, order_id: String, app: AppHandle, state: State<'_, AppState>) -> CmdResult<bool> {
    let it = item(&state, &slug)?;
    let orders = state.orders(&slug, false).await.map_err(|e| e.to_string())?;
    let o = orders.iter().find(|o| o.id == order_id).ok_or_else(|| wfm_core::i18n::tr("Esa orden ya no está disponible", "That order is no longer available"))?;
    let rank = it.max_rank.map(|_| o.rank.unwrap_or(0));
    // A un comprador se le escribe para venderle; a un vendedor, para comprarle.
    let text = match o.r#type {
        OrderType::Buy => sell_whisper(&o.user.ingame_name, &it.name_en, o.platinum, rank),
        OrderType::Sell => whisper(&o.user.ingame_name, &it.name_en, o.platinum, rank),
    };
    copy_and_hide(&app, text)
}

#[tauri::command]
pub async fn compare_set(slug: String, state: State<'_, AppState>) -> CmdResult<SetComparison> {
    let set = state.detailed_item(&slug).await?;
    let part_slugs: Vec<String> = {
        let cat = state.catalog.read().unwrap();
        set_parts(cat.as_ref().ok_or_else(|| wfm_core::i18n::tr("Catálogo no cargado", "Catalog not loaded"))?, &set).into_iter().map(|p| p.slug.clone()).collect()
    };
    let mut parts: Vec<CatalogItem> = Vec::new();
    for s in part_slugs {
        // El detalle de cada parte trae su cantidad dentro del set.
        parts.push(state.detailed_item(&s).await?);
    }
    let set_orders = state.orders(&slug, false).await.map_err(|e| e.to_string())?;
    let mut prices = Vec::new();
    for p in parts {
        let o = state.orders(&p.slug, false).await.map_err(|e| e.to_string())?;
        prices.push(PartPrice { slug: p.slug.clone(), name_en: display_name(&p), quantity: p.quantity_in_set, unit_price: lowest_price(&o, None) });
    }
    Ok(core_compare(lowest_price(&set_orders, None), prices))
}

#[tauri::command]
pub fn recents(state: State<'_, AppState>) -> Vec<SearchResultDto> {
    let cat = state.catalog.read().unwrap();
    let Some(cat) = cat.as_ref() else { return vec![] };
    state.recents.lock().unwrap().slugs.iter()
        .filter_map(|s| cat.get(s).map(|it| SearchResultDto::from_item(it, wfm_core::i18n::lang(), wfm_core::i18n::lang()).with_thumb(&state, it)))
        .collect()
}

#[tauri::command]
pub fn push_recent(slug: String, state: State<'_, AppState>) -> CmdResult<()> {
    let mut r = state.recents.lock().unwrap();
    r.push(&slug);
    state.store.save(RECENTS, &*r).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn favorites(state: State<'_, AppState>) -> CmdResult<Vec<FavoriteDto>> {
    let favs = state.favorites.lock().unwrap().items.clone();
    let mut out = Vec::new();
    for f in favs {
        let Ok(it) = item(&state, &f.slug) else { continue };
        let rank = match (it.max_rank, f.rank_mode) {
            (Some(max), Some(RankMode::Max)) => Some(max),
            (Some(_), _) => Some(0),
            (None, _) => None,
        };
        let lowest = state.orders(&f.slug, false).await.ok().and_then(|o| lowest_price(&o, rank));
        out.push(FavoriteDto { name: display_name(&it), thumb_url: image_urls(&state, &it).1, lowest_price: lowest, favorite: f });
    }
    Ok(out)
}

#[tauri::command]
pub fn is_favorite(slug: String, rank_mode: Option<RankMode>, state: State<'_, AppState>) -> bool {
    state.favorites.lock().unwrap().get(&slug, rank_mode).is_some()
}

#[tauri::command]
pub fn toggle_favorite(slug: String, rank_mode: Option<RankMode>, state: State<'_, AppState>) -> CmdResult<bool> {
    let mut f = state.favorites.lock().unwrap();
    let on = f.toggle(&slug, rank_mode);
    state.store.save(FAVORITES, &*f).map_err(|e| e.to_string())?;
    Ok(on)
}

#[tauri::command]
pub fn cart_count(state: State<'_, AppState>) -> u32 {
    state.cart.lock().unwrap().lines.iter().map(|l| l.quantity).sum()
}

#[tauri::command]
pub fn cart(state: State<'_, AppState>) -> CartDto {
    cart_dto(&state.cart.lock().unwrap())
}

fn save_cart(state: &AppState, cart: &Cart) -> CmdResult<CartDto> {
    state.store.save(CART, cart).map_err(|e| e.to_string())?;
    Ok(cart_dto(cart))
}

#[tauri::command]
pub async fn cart_add(slug: String, order_id: String, quantity: u32, state: State<'_, AppState>) -> CmdResult<CartDto> {
    let it = state.detailed_item(&slug).await?;
    let orders = state.orders(&slug, false).await.map_err(|e| e.to_string())?;
    let o = orders.iter().find(|o| o.id == order_id).ok_or_else(|| wfm_core::i18n::tr("Esa orden ya no está disponible", "That order is no longer available"))?;
    let rank = it.max_rank.map(|_| o.rank.unwrap_or(0));
    let mut c = state.cart.lock().unwrap();
    c.add(CartLine::new(&slug, &it.name_en, &o.user.ingame_name, &o.id, o.platinum, quantity, rank, it.trading_tax));
    save_cart(&state, &c)
}

#[tauri::command]
pub fn cart_remove(id: String, state: State<'_, AppState>) -> CmdResult<CartDto> {
    let mut c = state.cart.lock().unwrap();
    c.remove(&id);
    save_cart(&state, &c)
}

#[tauri::command]
pub fn cart_set_quantity(id: String, quantity: u32, state: State<'_, AppState>) -> CmdResult<CartDto> {
    let mut c = state.cart.lock().unwrap();
    c.set_quantity(&id, quantity);
    save_cart(&state, &c)
}

#[tauri::command]
pub async fn cart_refresh(state: State<'_, AppState>) -> CmdResult<CartDto> {
    let slugs: HashSet<String> = state.cart.lock().unwrap().lines.iter().map(|l| l.slug.clone()).collect();
    let mut alive = HashSet::new();
    for s in slugs {
        let o = state.orders(&s, true).await.map_err(|e| e.to_string())?;
        alive.extend(o.into_iter().map(|o| o.id));
    }
    let mut c = state.cart.lock().unwrap();
    c.mark_unavailable(&alive);
    save_cart(&state, &c)
}

#[tauri::command]
pub fn cart_copy_whisper(id: String, app: AppHandle, state: State<'_, AppState>) -> CmdResult<bool> {
    let text = {
        let c = state.cart.lock().unwrap();
        let l = c.lines.iter().find(|l| l.id == id).ok_or_else(|| wfm_core::i18n::tr("Esa línea ya no está en el carrito", "That line is no longer in the cart"))?;
        whisper(&l.seller, &l.item_name_en, l.platinum, l.rank)
    };
    copy_and_hide(&app, text)
}

#[tauri::command]
pub fn settings(state: State<'_, AppState>) -> SettingsDto {
    SettingsDto { settings: state.settings.lock().unwrap().clone(), hotkey_error: state.hotkey_error.lock().unwrap().clone() }
}

pub fn hotkey_taken() -> &'static str {
    wfm_core::i18n::tr("Ese atajo está en uso, elige otro", "That shortcut is in use, pick another one")
}

/// Qué atajo queda activo tras intentar cambiarlo: si el nuevo no se pudo
/// registrar, se conserva el anterior y se informa el error.
pub fn hotkey_outcome(new_ok: bool, old: &str, new: &str) -> (String, Option<String>) {
    if new_ok {
        (new.to_string(), None)
    } else {
        (old.to_string(), Some(hotkey_taken().to_string()))
    }
}

/// Registra `new`; si falla, vuelve a registrar `old`. Devuelve el atajo activo
/// y deja el error (si hubo) para mostrarlo en la interfaz.
pub fn apply_hotkey(app: &AppHandle, state: &AppState, old: &str, new: &str) -> String {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let ok = gs.register(new).is_ok();
    let (active, err) = hotkey_outcome(ok, old, new);
    if !ok && old != new {
        let _ = gs.register(old);
    }
    *state.hotkey_error.lock().unwrap() = err;
    active
}

#[tauri::command]
pub fn save_settings(mut s: Settings, app: AppHandle, state: State<'_, AppState>) -> CmdResult<SettingsDto> {
    let (old, cur) = {
        let cur = state.settings.lock().unwrap();
        (cur.hotkey.clone(), cur.clone())
    };
    // Estos los manejan el selector de estado y la bienvenida, no esta pantalla.
    s.status_saved = cur.status_saved;
    s.device_id = cur.device_id;
    s.welcome_done = cur.welcome_done;
    s.fissure_mode = cur.fissure_mode;
    if s.language != cur.language {
        wfm_core::i18n::set_lang(wfm_core::i18n::parse(&s.language));
        crate::refresh_tray(&app);
    }
    s.hotkey = apply_hotkey(&app, &state, &old, &s.hotkey);
    let al = app.autolaunch();
    let _ = if s.autostart { al.enable() } else { al.disable() };
    state.store.save(SETTINGS, &s).map_err(|e| e.to_string())?;
    *state.settings.lock().unwrap() = s;
    Ok(settings(state))
}

#[tauri::command]
pub fn minimize_window(app: AppHandle) {
    overlay::minimize(&app);
}

#[tauri::command]
pub fn window_mode(app: AppHandle) -> &'static str {
    if overlay::is_overlay(&app) { "overlay" } else { "window" }
}

#[tauri::command]
pub fn hide_window(app: AppHandle) {
    overlay::hide(&app);
}


/// Cambia el idioma de la app ("en" o "es") y lo guarda.
#[tauri::command]
pub fn set_language(language: String, app: AppHandle, state: State<'_, AppState>) -> SettingsDto {
    let lang = wfm_core::i18n::parse(&language);
    wfm_core::i18n::set_lang(lang);
    {
        let mut s = state.settings.lock().unwrap();
        s.language = if lang == Lang::Es { "es".into() } else { "en".into() };
        let _ = state.store.save(SETTINGS, &*s);
    }
    crate::refresh_tray(&app);
    settings(state)
}

/// Termina la bienvenida de la primera vez.
#[tauri::command]
pub fn finish_welcome(state: State<'_, AppState>) -> SettingsDto {
    {
        let mut s = state.settings.lock().unwrap();
        s.welcome_done = true;
        let _ = state.store.save(SETTINGS, &*s);
    }
    settings(state)
}

#[tauri::command]
pub fn set_fissure_mode(mode: String, state: State<'_, AppState>) -> SettingsDto {
    {
        let mut s = state.settings.lock().unwrap();
        s.fissure_mode = if mode == "normal" { "normal".into() } else { "steel".into() };
        let _ = state.store.save(SETTINGS, &*s);
    }
    settings(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn it(es: Option<&str>) -> CatalogItem {
        CatalogItem {
            id: "i".into(), slug: "s".into(), game_ref: None, name_en: "Primed Continuity".into(), name_es: es.map(Into::into),
            icon: None, thumb: Some("items/images/en/thumbs/x.png".into()), wiki_link: None, trading_tax: 0,
            ducats: None, vaulted: None, max_rank: None, set_root: false, set_parts: vec![], quantity_in_set: 1,
        }
    }

    #[test]
    fn failed_hotkey_change_keeps_previous() {
        let (keep, err) = hotkey_outcome(false, "Alt+Shift+M", "Ctrl+K");
        assert_eq!(keep, "Alt+Shift+M");
        assert_eq!(err.as_deref(), Some(hotkey_taken()));
        let (keep, err) = hotkey_outcome(true, "Alt+Shift+M", "Ctrl+K");
        assert_eq!(keep, "Ctrl+K");
        assert_eq!(err, None);
    }

    #[test]
    fn asset_url_joins_base() {
        assert_eq!(asset_url(&Some("items/a.png".into())).unwrap(), "https://warframe.market/static/assets/items/a.png");
        assert_eq!(asset_url(&Some("/items/a.png".into())).unwrap(), "https://warframe.market/static/assets/items/a.png");
        assert_eq!(asset_url(&Some("https://x/y.png".into())).unwrap(), "https://x/y.png");
        assert_eq!(asset_url(&None), None);
        assert_eq!(asset_url(&Some(String::new())), None);
    }

    #[test]
    fn search_dto_uses_matched_language() {
        let es = SearchResultDto::from_item(&it(Some("Continuidad Primaria")), Lang::Es, Lang::Es);
        assert_eq!(es.name, "Continuidad Primaria");
        assert_eq!(es.other_name.as_deref(), Some("Primed Continuity"));
        let en = SearchResultDto::from_item(&it(Some("Continuidad Primaria")), Lang::En, Lang::Es);
        assert_eq!(en.name, "Primed Continuity");
        assert_eq!(en.other_name.as_deref(), Some("Continuidad Primaria"));
        let only_en = SearchResultDto::from_item(&it(None), Lang::Es, Lang::Es);
        assert_eq!(only_en.name, "Primed Continuity");
        assert_eq!(only_en.other_name, None);
        // App en inglés: sin nombre en español salvo que se haya buscado en español.
        let app_en = SearchResultDto::from_item(&it(Some("Continuidad Primaria")), Lang::En, Lang::En);
        assert_eq!((app_en.name.as_str(), app_en.other_name.as_deref()), ("Primed Continuity", None));
        let app_en_es = SearchResultDto::from_item(&it(Some("Continuidad Primaria")), Lang::Es, Lang::En);
        assert_eq!(app_en_es.other_name.as_deref(), Some("Primed Continuity"));
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct RotationsDto {
    #[serde(flatten)]
    pub rotations: wfm_core::world::Rotations,
    /// Por qué faltan datos (sin conexión con warframestat), si pasó.
    pub error: Option<String>,
}

#[tauri::command]
pub async fn rotations(force: bool, state: State<'_, AppState>) -> CmdResult<RotationsDto> {
    use wfm_core::world;
    let mut w = state.world.lock().await;
    let http = world::http_client();
    let stale = force || w.fetched.map_or(true, |t| t.elapsed() >= crate::state::WORLD_TTL);
    if stale {
        match world::fetch_raw(&http).await {
            Ok(raw) => {
                w.raw = Some(raw);
                w.error = None;
            }
            Err(e) => w.error = Some(format!("{}: {e}", wfm_core::i18n::tr("No pude actualizar las rotaciones", "Couldn't update the rotations"))),
        }
        // Las fisuras salen del estado oficial: warframestat a veces queda horas atrasado.
        if let Some((f, cetus_end)) = world::fetch_official(&http).await {
            let raw = w.raw.get_or_insert_with(world::RawWorld::default);
            raw.fissures = f;
            raw.cetus_bounty_end = cetus_end;
        }
        w.fetched = Some(std::time::Instant::now());
    }
    // El calendario de arbitrajes cubre años: se pide una vez al día.
    if w.arbys.is_empty() || w.arbys_fetched.map_or(true, |t| t.elapsed() >= std::time::Duration::from_secs(24 * 3600)) {
        let a = world::fetch_arbys(&http).await;
        if !a.is_empty() {
            w.arbys = a;
            w.arbys_fetched = Some(std::time::Instant::now());
        }
    }
    if w.nodes.is_empty() {
        w.nodes = world::fetch_nodes(&http).await;
    }
    let empty = world::RawWorld::default();
    let raw = w.raw.as_ref().unwrap_or(&empty);
    Ok(RotationsDto { rotations: world::build(raw, &w.arbys, &w.nodes, chrono::Utc::now(), wfm_core::i18n::lang()), error: w.error.clone() })
}
