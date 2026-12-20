use std::collections::HashSet;
use wfm_core::cart::*;
use wfm_core::favorites::*;
use wfm_core::recents::Recents;
use wfm_core::store::*;

fn line(order: &str, p: u32, q: u32, tax: u32) -> CartLine {
    CartLine::new("slug", "Item", "Seller", order, p, q, None, tax)
}

#[test]
fn recents_dedupe_and_cap() {
    let mut r = Recents::default();
    for i in 0..12 {
        r.push(&format!("s{i}"));
    }
    r.push("s3");
    assert_eq!(r.slugs.len(), 10);
    assert_eq!(r.slugs[0], "s3");
    assert_eq!(r.slugs.iter().filter(|s| *s == "s3").count(), 1);
    assert_eq!(r.slugs[1], "s11");
}

#[test]
fn cart_totals() {
    let mut c = Cart::default();
    c.add(line("o1", 80, 1, 2000));
    c.add(line("o2", 15, 3, 4000));
    assert_eq!(c.total_platinum(), 125);
    assert_eq!(c.total_tax(), 14000);
}

#[test]
fn cart_quantity_and_remove() {
    let mut c = Cart::default();
    c.add(line("o1", 10, 1, 0));
    let id = c.lines[0].id.clone();
    c.set_quantity(&id, 4);
    assert_eq!(c.total_platinum(), 40);
    c.set_quantity(&id, 0);
    assert!(c.lines.is_empty());
    c.add(line("o2", 10, 1, 0));
    let id = c.lines[0].id.clone();
    c.remove(&id);
    assert!(c.lines.is_empty());
}

#[test]
fn cart_marks_unavailable() {
    let mut c = Cart::default();
    c.add(line("o1", 10, 1, 0));
    c.add(line("o2", 10, 1, 0));
    let alive: HashSet<String> = ["o2".to_string()].into();
    c.mark_unavailable(&alive);
    assert!(c.lines[0].unavailable);
    assert!(!c.lines[1].unavailable);
}

#[test]
fn settings_defaults() {
    let s = Settings::default();
    assert_eq!(s.hotkey, "Alt+Shift+M");
    assert!(s.autostart);
    assert!(!s.first_run_done);
    assert_eq!(s.language, "en", "inglés por defecto");
    assert!(!s.welcome_done);
    assert_eq!(s.fissure_mode, "steel", "fisuras: Camino de Acero por defecto");
}

#[test]
fn old_settings_file_gets_english_and_shows_welcome() {
    // Configuración guardada por una versión anterior (sin idioma ni bienvenida).
    let old = r#"{"hotkey":"Ctrl+K","alert_interval_min":5,"autostart":true,"first_run_done":true}"#;
    let s: Settings = serde_json::from_str(old).unwrap();
    assert_eq!(s.hotkey, "Ctrl+K");
    assert_eq!(s.language, "en");
    assert!(!s.welcome_done);
}

#[test]
fn store_roundtrip_in_tempdir() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    let mut r = Recents::default();
    r.push("a");
    store.save(RECENTS, &r).unwrap();
    let back: Recents = store.load(RECENTS);
    assert_eq!(back.slugs, vec!["a"]);
    let missing: Cart = store.load(CART);
    assert!(missing.lines.is_empty());
}

#[test]
fn corrupt_file_yields_default_and_backup() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(SETTINGS), "{not json").unwrap();
    let store = Store::new(dir.path());
    let s: Settings = store.load(SETTINGS);
    assert_eq!(s, Settings::default());
    assert!(dir.path().join(format!("{SETTINGS}.bak")).exists());
}

#[test]
fn favorite_lowest_and_max_coexist() {
    let mut f = Favorites::default();
    f.toggle("pc", Some(RankMode::Lowest));
    f.toggle("pc", Some(RankMode::Max));
    assert_eq!(f.items.len(), 2);
    f.set_target("pc", Some(RankMode::Max), Some(90));
    assert_eq!(f.get("pc", Some(RankMode::Max)).unwrap().target_price, Some(90));
    assert_eq!(f.get("pc", Some(RankMode::Lowest)).unwrap().target_price, None);
    f.toggle("pc", Some(RankMode::Lowest));
    assert_eq!(f.items.len(), 1);
}
