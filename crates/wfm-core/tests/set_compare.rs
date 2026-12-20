use wfm_core::catalog::Catalog;
use wfm_core::models::*;
use wfm_core::set_compare::*;

fn pp(slug: &str, q: u32, p: Option<u32>) -> PartPrice {
    PartPrice { slug: slug.into(), name_en: slug.into(), quantity: q, unit_price: p }
}

#[test]
fn parts_cheaper() {
    let c = compare_set(Some(100), vec![pp("a", 1, Some(20)), pp("b", 1, Some(30)), pp("c", 1, Some(25))]);
    assert_eq!(c.parts_total, Some(75));
    assert_eq!(c.verdict, SetVerdict::BuyParts { saves: 25 });
}

#[test]
fn set_cheaper() {
    let c = compare_set(Some(60), vec![pp("a", 1, Some(20)), pp("b", 1, Some(30)), pp("c", 1, Some(25))]);
    assert_eq!(c.verdict, SetVerdict::BuySet { saves: 15 });
}

#[test]
fn same_price() {
    let c = compare_set(Some(50), vec![pp("a", 1, Some(20)), pp("b", 1, Some(30))]);
    assert_eq!(c.verdict, SetVerdict::Same);
}

#[test]
fn quantity_in_set_multiplies() {
    let c = compare_set(Some(100), vec![pp("a", 2, Some(10)), pp("b", 1, Some(5))]);
    assert_eq!(c.parts_total, Some(25));
}

#[test]
fn missing_part_reported_not_summed() {
    let c = compare_set(Some(100), vec![pp("a", 1, Some(10)), pp("b", 1, None)]);
    assert_eq!(c.parts_total, None);
    assert_eq!(c.verdict, SetVerdict::MissingParts { slugs: vec!["b".into()] });
}

#[test]
fn missing_part_beats_no_set_sellers() {
    let c = compare_set(None, vec![pp("a", 1, None)]);
    assert!(matches!(c.verdict, SetVerdict::MissingParts { .. }));
}

#[test]
fn no_set_sellers() {
    let c = compare_set(None, vec![pp("a", 1, Some(10))]);
    assert_eq!(c.verdict, SetVerdict::NoSetSellers);
    assert_eq!(c.parts_total, Some(10));
}

#[test]
fn set_parts_excludes_root() {
    let items = |j: &str| serde_json::from_str::<Envelope<Vec<ApiItem>>>(j).unwrap().data;
    let cat = Catalog::from_api(items(include_str!("fixtures/items_en.json")), vec![]);
    let set = cat.get("rhino_prime_set").unwrap();
    let parts: Vec<&str> = set_parts(&cat, set).iter().map(|i| i.slug.as_str()).collect();
    assert_eq!(parts.len(), 4);
    assert!(!parts.contains(&"rhino_prime_set"));
    assert!(parts.contains(&"rhino_prime_systems"));
}

#[test]
fn verdict_serializes_with_kind_tag() {
    let j = serde_json::to_value(SetVerdict::BuyParts { saves: 3 }).unwrap();
    assert_eq!(j["kind"], "BuyParts");
    assert_eq!(j["saves"], 3);
}

fn ci(id: &str, slug: &str, root: bool, parts: &[&str]) -> wfm_core::catalog::CatalogItem {
    wfm_core::catalog::CatalogItem {
        id: id.into(), slug: slug.into(), game_ref: None, name_en: slug.into(), name_es: None, icon: None, thumb: None,
        wiki_link: None, trading_tax: 0, ducats: None, vaulted: None, max_rank: None, set_root: root,
        set_parts: parts.iter().map(|s| s.to_string()).collect(), quantity_in_set: 1,
    }
}

#[test]
fn set_family_from_a_part() {
    let all = ["s", "bp", "rc", "br"];
    let cat = Catalog::from_items(vec![
        ci("s", "soma_prime_set", true, &all),
        ci("bp", "soma_prime_blueprint", false, &all),
        ci("rc", "soma_prime_receiver", false, &all),
        // la lista no siempre marca setRoot: también vale el sufijo _set
        ci("br", "soma_prime_barrel", false, &all),
    ]);
    let part = cat.get("soma_prime_receiver").unwrap();
    let (root, parts) = set_family(&cat, part).unwrap();
    assert_eq!(root.slug, "soma_prime_set");
    let slugs: Vec<&str> = parts.iter().map(|p| p.slug.as_str()).collect();
    assert_eq!(slugs, ["soma_prime_blueprint", "soma_prime_receiver", "soma_prime_barrel"]);
    // desde el set da lo mismo
    let (root2, parts2) = set_family(&cat, cat.get("soma_prime_set").unwrap()).unwrap();
    assert_eq!(root2.slug, "soma_prime_set");
    assert_eq!(parts2.len(), 3);
}

#[test]
fn set_family_root_by_suffix_and_none_for_loose_items() {
    let all = ["s", "a"];
    let cat = Catalog::from_items(vec![ci("s", "x_prime_set", false, &all), ci("a", "x_prime_a", false, &all), ci("m", "serration", false, &[])]);
    assert_eq!(set_family(&cat, cat.get("x_prime_a").unwrap()).unwrap().0.slug, "x_prime_set");
    assert!(set_family(&cat, cat.get("serration").unwrap()).is_none());
}
