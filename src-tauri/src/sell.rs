//! Ventas: órdenes propias en warframe.market. Cada comando es una acción del usuario
//! (un clic); la app nunca cambia precios por su cuenta.
use crate::account::{forget_if_unauthorized, token};
use crate::commands::{display_name, image_urls, item};
use crate::state::AppState;
use serde::Serialize;
use tauri::{AppHandle, State};
use wfm_core::account::{MyOrder, NewOrder, OrderPatch};
use wfm_core::api::ApiError;
use wfm_core::models::OrderType;
use wfm_core::orders::suggested_price;

type CmdResult<T> = Result<T, String>;

#[derive(Debug, Clone, Serialize)]
pub struct MyOrderDto {
    pub id: String,
    pub r#type: OrderType,
    pub platinum: u32,
    pub quantity: u32,
    pub rank: Option<u8>,
    pub visible: bool,
    pub slug: String,
    pub name: String,
    pub thumb_url: Option<String>,
    pub max_rank: Option<u8>,
}

fn to_dto(state: &AppState, o: MyOrder) -> MyOrderDto {
    let it = state.catalog.read().unwrap().as_ref().and_then(|c| c.by_id(&o.item_id).cloned());
    let (slug, name, thumb_url, max_rank) = match &it {
        Some(it) => (it.slug.clone(), display_name(it), image_urls(state, it).1, it.max_rank),
        None => (String::new(), wfm_core::i18n::tr("Artículo desconocido", "Unknown item").to_string(), None, None),
    };
    MyOrderDto { id: o.id, r#type: o.r#type, platinum: o.platinum, quantity: o.quantity, rank: o.rank, visible: o.visible, slug, name, thumb_url, max_rank }
}

/// Convierte el error de la API en texto y, si la sesión venció, la olvida.
async fn fail(app: &AppHandle, state: &AppState, e: ApiError) -> String {
    forget_if_unauthorized(app, state, &e).await;
    e.to_string()
}

/// Las órdenes del artículo cambiaron: la lista de vendedores se vuelve a pedir.
fn invalidate(state: &AppState, slug: &str) {
    state.orders_cache.lock().unwrap().remove(slug);
}

#[tauri::command]
pub async fn my_orders(app: AppHandle, state: State<'_, AppState>) -> CmdResult<Vec<MyOrderDto>> {
    let t = token(&state).await?;
    match state.api.my_orders(&t).await {
        Ok(list) => {
            let mut out: Vec<MyOrderDto> = list.into_iter().map(|o| to_dto(&state, o)).collect();
            out.sort_by(|a, b| a.name.cmp(&b.name).then(a.rank.cmp(&b.rank)));
            Ok(out)
        }
        Err(e) => Err(fail(&app, &state, e).await),
    }
}

/// Precio sugerido: para vender, el vendedor más barato en el juego; para comprar, el
/// comprador en el juego que más paga. Del mismo rango.
#[tauri::command]
pub async fn suggest_price(slug: String, rank: Option<u8>, kind: Option<OrderType>, state: State<'_, AppState>) -> CmdResult<Option<u32>> {
    let it = item(&state, &slug)?;
    let rank = it.max_rank.map(|_| rank.unwrap_or(0));
    let me = state.account.lock().await.me.as_ref().map(|m| m.ingame_name.clone()).unwrap_or_default();
    let orders = state.orders(&slug, false).await.map_err(|e| e.to_string())?;
    Ok(suggested_price(&orders, kind.unwrap_or(OrderType::Sell), rank, &me))
}

#[tauri::command]
pub async fn create_order(
    slug: String,
    kind: OrderType,
    platinum: u32,
    quantity: u32,
    rank: Option<u8>,
    visible: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CmdResult<MyOrderDto> {
    if platinum == 0 || quantity == 0 {
        return Err(wfm_core::i18n::tr("El precio y la cantidad tienen que ser al menos 1", "Price and quantity must be at least 1").into());
    }
    let it = item(&state, &slug)?;
    let t = token(&state).await?;
    let order = NewOrder {
        item_id: it.id.clone(),
        r#type: kind,
        platinum,
        quantity,
        visible,
        rank: it.max_rank.map(|m| rank.unwrap_or(0).min(m)),
    };
    match state.api.create_order(&t, &order).await {
        Ok(o) => {
            invalidate(&state, &slug);
            Ok(to_dto(&state, o))
        }
        Err(e) => Err(fail(&app, &state, e).await),
    }
}

#[tauri::command]
pub async fn update_my_order(
    id: String,
    slug: String,
    platinum: Option<u32>,
    quantity: Option<u32>,
    visible: Option<bool>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CmdResult<MyOrderDto> {
    if platinum == Some(0) || quantity == Some(0) {
        return Err(wfm_core::i18n::tr("El precio y la cantidad tienen que ser al menos 1", "Price and quantity must be at least 1").into());
    }
    let t = token(&state).await?;
    let patch = OrderPatch { platinum, quantity, visible, rank: None };
    match state.api.update_order(&t, &id, &patch).await {
        Ok(o) => {
            invalidate(&state, &slug);
            Ok(to_dto(&state, o))
        }
        Err(e) => Err(fail(&app, &state, e).await),
    }
}

/// "Vendido": cierra una unidad (si era la última, la orden desaparece).
#[tauri::command]
pub async fn close_my_order(id: String, slug: String, app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    let t = token(&state).await?;
    match state.api.close_order(&t, &id, 1).await {
        Ok(()) => {
            invalidate(&state, &slug);
            Ok(())
        }
        Err(e) => Err(fail(&app, &state, e).await),
    }
}

#[tauri::command]
pub async fn delete_my_order(id: String, slug: String, app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    let t = token(&state).await?;
    match state.api.delete_order(&t, &id).await {
        Ok(()) => {
            invalidate(&state, &slug);
            Ok(())
        }
        Err(e) => Err(fail(&app, &state, e).await),
    }
}
