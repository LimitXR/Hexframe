use wfm_core::models::*;
use wfm_core::orders::*;
use wfm_core::whisper::{sell_whisper, whisper};

fn o(id: &str, t: OrderType, p: u32, rank: Option<u8>, seller: &str, st: UserStatus) -> ApiOrder {
    ApiOrder {
        id: id.into(),
        r#type: t,
        platinum: p,
        quantity: 1,
        rank,
        user: ApiUser { ingame_name: seller.into(), slug: seller.to_lowercase(), status: st, reputation: Some(7) },
    }
}
use OrderType::*;
use UserStatus::*;

const DEF: OrderView = OrderView { only_maxed: false, status: StatusFilter::Connected, min_price: None, max_price: None };

fn ids(rows: &[OrderRow]) -> Vec<&str> {
    rows.iter().map(|r| r.order_id.as_str()).collect()
}

#[test]
fn whisper_plain() {
    assert_eq!(
        whisper("Seller1", "Rhino Prime Set", 80, None),
        r#"/w Seller1 Hi! I want to buy: "Rhino Prime Set" for 80 platinum. (warframe.market)"#
    );
}

#[test]
fn whisper_ranked() {
    assert_eq!(
        whisper("S", "Primed Continuity", 120, Some(10)),
        r#"/w S Hi! I want to buy: "Primed Continuity (rank 10)" for 120 platinum. (warframe.market)"#
    );
}

#[test]
fn whisper_keeps_odd_names_verbatim() {
    let w = whisper("x_Y-1.", "A \"B\"", 1, None);
    assert!(w.starts_with("/w x_Y-1. "));
    assert!(w.contains("\"A \"B\"\""));
}

#[test]
fn hides_offline_by_default() {
    let v = [o("a", Sell, 10, None, "A", Ingame), o("b", Sell, 11, None, "B", Online), o("c", Sell, 5, None, "C", Offline)];
    assert_eq!(ids(&visible_orders(&v, Sell, None, &DEF)), ["a", "b"]);
}

#[test]
fn show_offline_includes_offline_and_invisible() {
    let v = [o("a", Sell, 10, None, "A", Ingame), o("c", Sell, 5, None, "C", Offline), o("d", Sell, 7, None, "D", Invisible)];
    let view = OrderView { status: StatusFilter::All, ..DEF };
    assert_eq!(ids(&visible_orders(&v, Sell, None, &view)), ["a", "c", "d"], "en el juego primero, después por precio");
}

#[test]
fn ranked_sorted_rank_then_price() {
    let v = [o("x", Sell, 50, Some(10), "X", Ingame), o("y", Sell, 30, Some(0), "Y", Ingame), o("z", Sell, 20, Some(0), "Z", Ingame)];
    assert_eq!(ids(&visible_orders(&v, Sell, Some(10), &DEF)), ["z", "y", "x"]);
}

#[test]
fn only_maxed_keeps_max_rank_only() {
    let v = [o("x", Sell, 50, Some(10), "X", Ingame), o("w", Sell, 40, Some(10), "W", Online), o("y", Sell, 30, Some(0), "Y", Ingame)];
    let view = OrderView { only_maxed: true, ..DEF };
    assert_eq!(ids(&visible_orders(&v, Sell, Some(10), &view)), ["x", "w"]);
}

#[test]
fn null_rank_is_zero() {
    let v = [o("a", Sell, 30, Some(3), "A", Ingame), o("b", Sell, 40, None, "B", Ingame), o("c", Sell, 35, Some(0), "C", Ingame)];
    let rows = visible_orders(&v, Sell, Some(10), &DEF);
    assert_eq!(ids(&rows), ["c", "b", "a"]);
    assert_eq!(rows[1].rank, Some(0));
}

#[test]
fn ignores_buy_orders() {
    let v = [o("a", Buy, 10, None, "A", Ingame), o("b", Sell, 12, None, "B", Ingame)];
    assert_eq!(ids(&visible_orders(&v, Sell, None, &DEF)), ["b"]);
}

#[test]
fn buyers_sorted_by_status_then_highest_price() {
    let v = [
        o("a", Buy, 10, None, "A", Ingame),
        o("b", Buy, 30, None, "B", Online),
        o("c", Buy, 20, None, "C", Ingame),
        o("d", Buy, 99, None, "D", Offline),
        o("s", Sell, 5, None, "S", Ingame),
    ];
    let view = OrderView { status: StatusFilter::All, ..DEF };
    assert_eq!(ids(&visible_orders(&v, Buy, None, &view)), ["c", "a", "b", "d"]);
}

#[test]
fn status_filter_defaults_to_all() {
    assert_eq!(StatusFilter::default(), StatusFilter::All);
}

#[test]
fn whisper_to_sell_to_a_buyer() {
    assert_eq!(
        sell_whisper("Buyer1", "Primed Continuity", 90, Some(10)),
        r#"/w Buyer1 Hi! I want to sell: "Primed Continuity (rank 10)" for 90 platinum. (warframe.market)"#
    );
}

#[test]
fn ingame_before_online_on_same_price() {
    let v = [o("a", Sell, 10, None, "Aa", Online), o("b", Sell, 10, None, "Bb", Ingame)];
    assert_eq!(ids(&visible_orders(&v, Sell, None, &DEF)), ["b", "a"]);
}

#[test]
fn unranked_item_rows_have_no_rank() {
    let v = [o("a", Sell, 10, Some(0), "A", Ingame)];
    assert_eq!(visible_orders(&v, Sell, None, &DEF)[0].rank, None);
}

#[test]
fn lowest_price_none_when_no_visible_sellers() {
    let v = [o("a", Sell, 10, None, "A", Offline), o("b", Buy, 5, None, "B", Ingame)];
    assert_eq!(lowest_price(&v, None), None);
}

#[test]
fn lowest_price_filters_rank() {
    let v = [o("a", Sell, 100, Some(10), "A", Ingame), o("b", Sell, 20, None, "B", Online), o("c", Sell, 25, Some(0), "C", Ingame)];
    assert_eq!(lowest_price(&v, Some(0)), Some(20));
    assert_eq!(lowest_price(&v, Some(10)), Some(100));
    assert_eq!(lowest_price(&v, None), Some(20));
}

#[test]
fn status_filter_ingame_and_online_only() {
    let v = [o("a", Sell, 10, None, "A", Ingame), o("b", Sell, 11, None, "B", Online), o("c", Sell, 5, None, "C", Offline)];
    assert_eq!(ids(&visible_orders(&v, Sell, None, &OrderView { status: StatusFilter::Ingame, ..DEF })), ["a"]);
    assert_eq!(ids(&visible_orders(&v, Sell, None, &OrderView { status: StatusFilter::Online, ..DEF })), ["b"]);
}

#[test]
fn price_range_filter() {
    let v = [o("a", Sell, 10, None, "A", Ingame), o("b", Sell, 20, None, "B", Ingame), o("c", Sell, 30, None, "C", Ingame)];
    let view = OrderView { min_price: Some(15), max_price: Some(25), ..DEF };
    assert_eq!(ids(&visible_orders(&v, Sell, None, &view)), ["b"]);
    let view = OrderView { max_price: Some(10), ..DEF };
    assert_eq!(ids(&visible_orders(&v, Sell, None, &view)), ["a"]);
}

#[test]
fn row_carries_reputation() {
    let v = [o("a", Sell, 10, None, "A", Ingame)];
    assert_eq!(visible_orders(&v, Sell, None, &DEF)[0].reputation, 7);
}

#[test]
fn status_filter_parses_from_ui_names() {
    let f: StatusFilter = serde_json::from_str("\"ingame\"").unwrap();
    assert_eq!(f, StatusFilter::Ingame);
}

#[test]
fn suggested_price_is_cheapest_ingame_seller_of_that_rank_excluding_me() {
    let orders = vec![
        o("a", Sell, 30, Some(0), "Me", Ingame),
        o("b", Sell, 35, Some(0), "Other", Online),
        o("c", Sell, 40, Some(0), "Third", Ingame),
        o("d", Sell, 20, Some(10), "Maxed", Ingame),
        o("e", Buy, 50, Some(0), "Buyer", Ingame),
    ];
    assert_eq!(suggested_price(&orders, Sell, Some(0), "me"), Some(40));
    assert_eq!(suggested_price(&orders, Sell, Some(10), "me"), Some(20));
    assert_eq!(suggested_price(&orders, Sell, None, "me"), Some(20));
    assert_eq!(suggested_price(&orders, Sell, Some(5), "me"), None);
    // Para comprar: el comprador que más paga en el juego.
    assert_eq!(suggested_price(&orders, Buy, Some(0), "me"), Some(50));
}
