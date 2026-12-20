//! Decide cuándo avisar que un favorito bajó de precio.
use crate::catalog::CatalogItem;
use crate::favorites::{Favorite, RankMode};
use crate::models::{ApiOrder, OrderType};
use serde::Serialize;
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Alert {
    pub slug: String,
    pub item_name: String,
    pub seller: String,
    pub platinum: u32,
    pub order_id: String,
    pub rank: Option<u8>,
}

/// Órdenes ya avisadas (solo en memoria, se reinicia con la app).
#[derive(Debug, Clone, Default)]
pub struct AlertTracker {
    notified: HashSet<String>,
}

pub fn due_alerts(fav: &Favorite, item: &CatalogItem, orders: &[ApiOrder], tracker: &mut AlertTracker) -> Option<Alert> {
    let target = fav.target_price?;
    let watched_rank = match (item.max_rank, fav.rank_mode) {
        (Some(max), Some(RankMode::Max)) => Some(max),
        (Some(_), _) => Some(0),
        (None, _) => None,
    };
    let best = orders
        .iter()
        .filter(|o| o.r#type == OrderType::Sell && o.user.status.is_available() && o.platinum <= target)
        .filter(|o| watched_rank.map_or(true, |r| o.rank.unwrap_or(0) == r))
        .filter(|o| !tracker.notified.contains(&o.id))
        .min_by_key(|o| o.platinum)?;
    tracker.notified.insert(best.id.clone());
    Some(Alert {
        slug: item.slug.clone(),
        item_name: item.name_es.clone().unwrap_or_else(|| item.name_en.clone()),
        seller: best.user.ingame_name.clone(),
        platinum: best.platinum,
        order_id: best.id.clone(),
        rank: watched_rank,
    })
}
