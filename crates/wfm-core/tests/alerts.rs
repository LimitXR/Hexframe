use wfm_core::alerts::*;
use wfm_core::catalog::CatalogItem;
use wfm_core::favorites::*;
use wfm_core::models::*;

fn item(max_rank: Option<u8>, es: Option<&str>) -> CatalogItem {
    CatalogItem {
        id: "i".into(), slug: "s".into(), game_ref: None, name_en: "Item".into(), name_es: es.map(Into::into),
        icon: None, thumb: None, wiki_link: None, trading_tax: 0, ducats: None, vaulted: None,
        max_rank, set_root: false, set_parts: vec![], quantity_in_set: 1,
    }
}
fn o(id: &str, p: u32, rank: Option<u8>, st: UserStatus) -> ApiOrder {
    ApiOrder { id: id.into(), r#type: OrderType::Sell, platinum: p, quantity: 1, rank,
        user: ApiUser { ingame_name: format!("u{id}"), slug: id.into(), status: st, reputation: None } }
}
fn fav(mode: Option<RankMode>, target: Option<u32>) -> Favorite {
    Favorite { slug: "s".into(), rank_mode: mode, target_price: target }
}
use UserStatus::*;

#[test]
fn fires_at_or_below_target() {
    let mut t = AlertTracker::default();
    let a = due_alerts(&fav(None, Some(40)), &item(None, Some("Artículo")), &[o("a", 45, None, Ingame), o("b", 40, None, Online)], &mut t).unwrap();
    assert_eq!(a.order_id, "b");
    assert_eq!(a.platinum, 40);
    assert_eq!(a.seller, "ub");
    assert_eq!(a.item_name, "Artículo");
}

#[test]
fn picks_cheapest_new_order() {
    let mut t = AlertTracker::default();
    let orders = [o("a", 30, None, Ingame), o("b", 20, None, Ingame)];
    assert_eq!(due_alerts(&fav(None, Some(40)), &item(None, None), &orders, &mut t).unwrap().order_id, "b");
    assert_eq!(due_alerts(&fav(None, Some(40)), &item(None, None), &orders, &mut t).unwrap().order_id, "a");
}

#[test]
fn does_not_repeat_same_order() {
    let mut t = AlertTracker::default();
    let orders = [o("a", 10, None, Ingame)];
    assert!(due_alerts(&fav(None, Some(40)), &item(None, None), &orders, &mut t).is_some());
    assert!(due_alerts(&fav(None, Some(40)), &item(None, None), &orders, &mut t).is_none());
}

#[test]
fn ignores_offline_sellers() {
    let mut t = AlertTracker::default();
    assert!(due_alerts(&fav(None, Some(40)), &item(None, None), &[o("a", 10, None, Offline)], &mut t).is_none());
}

#[test]
fn lowest_mode_watches_rank_zero_only() {
    let mut t = AlertTracker::default();
    let orders = [o("a", 10, Some(10), Ingame), o("b", 30, None, Ingame)];
    let a = due_alerts(&fav(Some(RankMode::Lowest), Some(40)), &item(Some(10), None), &orders, &mut t).unwrap();
    assert_eq!(a.order_id, "b");
    assert_eq!(a.rank, Some(0));
}

#[test]
fn max_mode_watches_max_rank_only() {
    let mut t = AlertTracker::default();
    let orders = [o("a", 10, Some(0), Ingame), o("b", 90, Some(10), Ingame)];
    let a = due_alerts(&fav(Some(RankMode::Max), Some(100)), &item(Some(10), None), &orders, &mut t).unwrap();
    assert_eq!(a.order_id, "b");
    assert_eq!(a.item_name, "Item");
}

#[test]
fn no_target_no_alert() {
    let mut t = AlertTracker::default();
    assert!(due_alerts(&fav(None, None), &item(None, None), &[o("a", 1, None, Ingame)], &mut t).is_none());
}
