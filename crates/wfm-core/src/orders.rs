//! Filtro y orden de la lista de vendedores.
use crate::models::{ApiOrder, OrderType, UserStatus};
use serde::{Deserialize, Serialize};

/// Qué vendedores mostrar según su estado.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StatusFilter {
    /// Todos, incluidos los desconectados.
    All,
    /// En el juego o en la página.
    #[default]
    Connected,
    /// Solo en la página (conectados fuera del juego).
    Online,
    /// Solo en el juego.
    Ingame,
}

impl StatusFilter {
    fn allows(self, s: UserStatus) -> bool {
        match self {
            StatusFilter::All => true,
            StatusFilter::Connected => s.is_available(),
            StatusFilter::Online => s == UserStatus::Online,
            StatusFilter::Ingame => s == UserStatus::Ingame,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
pub struct OrderView {
    pub only_maxed: bool,
    pub status: StatusFilter,
    pub min_price: Option<u32>,
    pub max_price: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OrderRow {
    pub order_id: String,
    pub seller: String,
    pub status: UserStatus,
    pub platinum: u32,
    pub quantity: u32,
    pub reputation: i32,
    /// `Some` solo en artículos con rango (un rango nulo cuenta como 0).
    pub rank: Option<u8>,
}

fn status_order(s: UserStatus) -> u8 {
    match s {
        UserStatus::Ingame => 0,
        UserStatus::Online => 1,
        _ => 2,
    }
}

pub fn visible_sell_orders(orders: &[ApiOrder], max_rank: Option<u8>, view: &OrderView) -> Vec<OrderRow> {
    let ranked = max_rank.is_some();
    let mut rows: Vec<OrderRow> = orders
        .iter()
        .filter(|o| o.r#type == OrderType::Sell)
        .filter(|o| view.status.allows(o.user.status))
        .filter(|o| view.min_price.map_or(true, |m| o.platinum >= m))
        .filter(|o| view.max_price.map_or(true, |m| o.platinum <= m))
        .filter(|o| !(ranked && view.only_maxed) || o.rank.unwrap_or(0) == max_rank.unwrap())
        .map(|o| OrderRow {
            order_id: o.id.clone(),
            seller: o.user.ingame_name.clone(),
            status: o.user.status,
            platinum: o.platinum,
            quantity: o.quantity,
            reputation: o.user.reputation.unwrap_or(0),
            rank: ranked.then(|| o.rank.unwrap_or(0)),
        })
        .collect();
    rows.sort_by(|a, b| {
        a.rank
            .cmp(&b.rank)
            .then(a.platinum.cmp(&b.platinum))
            .then(status_order(a.status).cmp(&status_order(b.status)))
            .then(a.seller.cmp(&b.seller))
    });
    rows
}

/// Precio de venta más bajo de vendedores en el juego o conectados.
/// `rank = Some(r)` limita a ese rango (nulo cuenta como 0).
pub fn lowest_price(orders: &[ApiOrder], rank: Option<u8>) -> Option<u32> {
    orders
        .iter()
        .filter(|o| o.r#type == OrderType::Sell && o.user.status.is_available())
        .filter(|o| rank.map_or(true, |r| o.rank.unwrap_or(0) == r))
        .map(|o| o.platinum)
        .min()
}

/// Precio sugerido para vender: el más barato de quienes están en el juego ahora,
/// del mismo rango y sin contar las órdenes propias (`me`, sin distinguir mayúsculas).
pub fn suggested_price(orders: &[ApiOrder], rank: Option<u8>, me: &str) -> Option<u32> {
    orders
        .iter()
        .filter(|o| o.r#type == OrderType::Sell && o.user.status == UserStatus::Ingame)
        .filter(|o| !o.user.ingame_name.eq_ignore_ascii_case(me))
        .filter(|o| rank.map_or(true, |r| o.rank.unwrap_or(0) == r))
        .map(|o| o.platinum)
        .min()
}
