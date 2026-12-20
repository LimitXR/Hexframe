use std::collections::HashMap;
use wfm_core::catalog::Catalog;
use wfm_core::models::*;
use wfm_core::search::*;

fn items(json: &str) -> Vec<ApiItem> {
    serde_json::from_str::<Envelope<Vec<ApiItem>>>(json).unwrap().data
}

fn cat() -> Catalog {
    Catalog::from_api(
        items(include_str!("fixtures/items_en.json")),
        items(include_str!("fixtures/items_es.json")),
    )
}

fn item(id: &str, slug: &str, en: &str) -> ApiItem {
    let mut i18n = HashMap::new();
    i18n.insert("en".to_string(), ApiI18n { name: en.into(), ..Default::default() });
    ApiItem { id: id.into(), slug: slug.into(), i18n, ..Default::default() }
}

#[test]
fn finds_by_english() {
    assert_eq!(search(&cat(), "primed continuity", 5)[0].slug, "primed_continuity");
}

#[test]
fn finds_by_spanish_without_accents() {
    let c = cat();
    let es = c.get("primed_continuity").unwrap().name_es.clone().unwrap();
    let h = search(&c, &normalize(&es), 5);
    assert_eq!(h[0].slug, "primed_continuity");
    assert_eq!(h[0].matched, Lang::Es);
    let h = search(&c, "nucleo de fusion", 5);
    assert_eq!(h[0].slug, "fusion_core");
    assert_eq!(h[0].matched, Lang::Es);
}

#[test]
fn case_and_accents_ignored() {
    assert_eq!(normalize("Fusión  PRIMARIA"), "fusion primaria");
}

#[test]
fn prefix_beats_contains() {
    let c = Catalog::from_api(
        vec![item("a", "primed_rhino_x", "Primed Rhino X"), item("b", "rhino_prime_set", "Rhino Prime Set")],
        vec![],
    );
    let h = search(&c, "rhino", 5);
    assert_eq!(h[0].slug, "rhino_prime_set");
    assert_eq!(h[1].slug, "primed_rhino_x");
}

#[test]
fn word_prefix_beats_contains() {
    let c = Catalog::from_api(
        vec![item("a", "xprimex", "Xprimex"), item("b", "rhino_prime", "Rhino Prime")],
        vec![],
    );
    let h = search(&c, "prime", 5);
    assert_eq!(h[0].slug, "rhino_prime");
}

#[test]
fn missing_spanish_falls_back_to_english() {
    let c = cat();
    let bp = c.get("rhino_prime_blueprint").unwrap();
    assert_eq!(bp.name_es, None);
    assert_eq!(search(&c, "rhino prime blueprint", 5)[0].slug, "rhino_prime_blueprint");
}

#[test]
fn empty_query_returns_nothing() {
    assert!(search(&cat(), "  ", 5).is_empty());
}

#[test]
fn respects_limit() {
    assert_eq!(search(&cat(), "rhino", 2).len(), 2);
}

#[test]
fn catalog_defaults_and_lookup() {
    let c = cat();
    let fus = c.get("fusion_core").unwrap();
    assert_eq!(fus.quantity_in_set, 1);
    assert_eq!(fus.trading_tax, 0);
    assert_eq!(c.by_id("rpb").unwrap().slug, "rhino_prime_blueprint");
    assert!(c.get("rhino_prime_set").unwrap().set_root);
    assert_eq!(c.get("primed_continuity").unwrap().icon.as_deref(), Some("items/images/en/primed_continuity.png"));
}

#[test]
fn bilingual_single_list() {
    let c = Catalog::from_bilingual(items(include_str!("fixtures/items_bilingual.json")));
    let pc = c.get("primed_continuity").unwrap();
    assert_eq!(pc.name_en, "Primed Continuity");
    assert_eq!(pc.name_es.as_deref(), Some("Continuidad Primaria"));
    assert_eq!(c.get("rhino_prime_blueprint").unwrap().name_es, None);
}

#[test]
fn merge_detail_fills_missing_fields() {
    let mut c = Catalog::from_bilingual(items(include_str!("fixtures/items_bilingual.json")));
    assert_eq!(c.get("rhino_prime_set").unwrap().set_parts.len(), 0);
    let d: Envelope<ApiItem> = serde_json::from_str(include_str!("fixtures/item_detail_set.json")).unwrap();
    c.merge_detail(&d.data);
    let set = c.get("rhino_prime_set").unwrap();
    assert_eq!(set.set_parts.len(), 5);
    assert_eq!(set.vaulted, Some(true));
    assert!(set.set_root);
    let d: Envelope<ApiItem> = serde_json::from_str(include_str!("fixtures/item_detail_mod.json")).unwrap();
    c.merge_detail(&d.data);
    let pc = c.get("primed_continuity").unwrap();
    assert_eq!(pc.trading_tax, 1_000_000);
    assert_eq!(pc.name_es.as_deref(), Some("Continuidad Primaria"), "no pisa datos que el detalle no trae");
    assert!(c.is_detailed("primed_continuity"));
    assert!(!c.is_detailed("fusion_core"));
}

fn item_bi(id: &str, slug: &str, en: &str, es: &str) -> ApiItem {
    let mut i = item(id, slug, en);
    i.i18n.insert("es".to_string(), ApiI18n { name: es.into(), ..Default::default() });
    i
}

#[test]
fn words_in_any_order_match() {
    let c = Catalog::from_api(
        vec![
            item_bi("a", "mesa_prime_chassis_blueprint", "Mesa Prime Chassis Blueprint", "Planos del chasis de Mesa Prime"),
            item_bi("b", "mesa_prime_set", "Mesa Prime Set", "Set de Mesa Prime"),
        ],
        vec![],
    );
    let h = search(&c, "mesa chasis", 5);
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].slug, "mesa_prime_chassis_blueprint");
    assert_eq!(h[0].matched, Lang::Es);
    // Palabras en inglés desordenadas y prefijos
    assert_eq!(search(&c, "chas mesa", 5)[0].slug, "mesa_prime_chassis_blueprint");
    // Mezcla de idiomas
    assert_eq!(search(&c, "mesa chasis blueprint", 5)[0].slug, "mesa_prime_chassis_blueprint");
}

#[test]
fn whole_phrase_ranks_above_scattered_words() {
    let c = Catalog::from_api(
        vec![item("a", "x", "Prime Mesa Thing"), item("b", "y", "Mesa Prime Systems")],
        vec![],
    );
    let h = search(&c, "mesa prime", 5);
    assert_eq!(h[0].slug, "y");
    assert_eq!(h[1].slug, "x");
}
