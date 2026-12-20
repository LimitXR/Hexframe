use wfm_core::models::*;

#[test]
fn parses_items_fixture() {
    let e: Envelope<Vec<ApiItem>> = serde_json::from_str(include_str!("fixtures/items_en.json")).unwrap();
    let pc = e.data.iter().find(|i| i.slug == "primed_continuity").unwrap();
    assert_eq!(pc.max_rank, Some(10));
    assert!(pc.trading_tax.unwrap() > 0);
    assert!(pc.i18n.contains_key("en"));
    assert_eq!(pc.i18n["en"].name, "Primed Continuity");
    let set = e.data.iter().find(|i| i.slug == "rhino_prime_set").unwrap();
    assert_eq!(set.set_root, Some(true));
    assert_eq!(set.set_parts.len(), 5);
}

#[test]
fn parses_orders_fixture() {
    let e: Envelope<Vec<ApiOrder>> = serde_json::from_str(include_str!("fixtures/orders_mod.json")).unwrap();
    assert!(e.data.iter().any(|o| o.r#type == OrderType::Sell));
    assert!(e.data.iter().any(|o| o.r#type == OrderType::Buy));
    let o4 = e.data.iter().find(|o| o.id == "o4").unwrap();
    assert_eq!(o4.rank, None);
    assert_eq!(o4.user.status, UserStatus::Offline);
}

#[test]
fn unknown_status_is_offline() {
    let u: ApiUser = serde_json::from_str(r#"{"ingameName":"a","slug":"a","status":"weird"}"#).unwrap();
    assert_eq!(u.status, UserStatus::Offline);
}
