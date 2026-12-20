use wfm_core::catalog::CatalogItem;
use wfm_core::images::*;

const WFCD: &str = r#"[
 {"uniqueName":"/Lotus/Upgrades/Mods/Warframe/Expert/AvatarAbilityDurationModExpert","name":"Primed Continuity","imageName":"AbilityDurationMod.jpg"},
 {"uniqueName":"/Lotus/Powersuits/Rhino/RhinoPrime","name":"Rhino Prime","imageName":"rhino-prime.png",
  "components":[
    {"uniqueName":"/Lotus/Types/Recipes/WarframeRecipes/RhinoPrimeSystemsComponent","name":"Systems","imageName":"prime-systems.png"},
    {"uniqueName":"/Lotus/Types/Recipes/WarframeRecipes/RhinoPrimeBlueprint","name":"Blueprint","imageName":"rhino-prime-blueprint.png"}
  ]},
 {"uniqueName":"/Lotus/NoImage","name":"Sin Imagen"}
]"#;

fn item(name: &str, game_ref: Option<&str>) -> CatalogItem {
    CatalogItem {
        id: "i".into(), slug: "s".into(), game_ref: game_ref.map(Into::into), name_en: name.into(), name_es: None,
        icon: None, thumb: None, wiki_link: None, trading_tax: 0, ducats: None, vaulted: None,
        max_rank: None, set_root: false, set_parts: vec![], quantity_in_set: 1,
    }
}

fn idx() -> ImageIndex {
    let mut i = ImageIndex::default();
    i.add_json(WFCD).unwrap();
    i
}

#[test]
fn matches_by_game_ref() {
    let i = idx();
    let pc = item("Primed Continuity", Some("/Lotus/Upgrades/Mods/Warframe/Expert/AvatarAbilityDurationModExpert"));
    assert_eq!(i.image_url(&pc).unwrap(), format!("{CDN_BASE}AbilityDurationMod.jpg"));
}

#[test]
fn falls_back_to_name() {
    assert_eq!(idx().image_url(&item("Primed Continuity", Some("/otra/ruta"))).unwrap(), format!("{CDN_BASE}AbilityDurationMod.jpg"));
}

#[test]
fn set_uses_base_item_image() {
    assert_eq!(idx().image_url(&item("Rhino Prime Set", None)).unwrap(), format!("{CDN_BASE}rhino-prime.png"));
}

#[test]
fn component_blueprint_matches_component() {
    let i = idx();
    assert_eq!(i.image_url(&item("Rhino Prime Systems Blueprint", None)).unwrap(), format!("{CDN_BASE}prime-systems.png"));
    assert_eq!(i.image_url(&item("Rhino Prime Blueprint", None)).unwrap(), format!("{CDN_BASE}rhino-prime-blueprint.png"));
}

#[test]
fn unknown_is_none() {
    let i = idx();
    assert_eq!(i.image_url(&item("Algo Raro", None)), None);
    assert_eq!(i.image_url(&item("Sin Imagen", Some("/Lotus/NoImage"))), None);
}

#[test]
fn ignores_bad_json_entries() {
    let mut i = ImageIndex::default();
    assert!(i.add_json(r#"[{"name":"x"}, 5, {"uniqueName":"/a","name":"A","imageName":"a.png"}]"#).is_ok());
    assert_eq!(i.image_url(&item("A", None)).unwrap(), format!("{CDN_BASE}a.png"));
}

#[test]
fn part_falls_back_to_parent_by_dropping_words() {
    let i = idx();
    // Partes que no son de warframe (cañón, culata…) usan la imagen del arma
    assert_eq!(i.image_url(&item("Rhino Prime Kubrow Collar", Some("/x/RhinoPrimeCollar"))).unwrap(), format!("{CDN_BASE}rhino-prime.png"));
    assert_eq!(i.image_url(&item("Rhino Prime Neuroptics", None)).unwrap(), "https://wiki.warframe.com/images/PrimeHelmet.png");
}

#[test]
fn relics_use_era_image() {
    let i = idx();
    assert_eq!(i.image_url(&item("Requiem IV Relic", None)).unwrap(), "https://wiki.warframe.com/images/RequiemRelicIntact.png");
    assert_eq!(i.image_url(&item("Lith A1 Relic", None)).unwrap(), format!("{CDN_BASE}RelicLithA.png"));
}

#[test]
fn wiki_thumbnail_when_no_image_name() {
    let mut i = ImageIndex::default();
    i.add_json(r#"[{"uniqueName":"/w","name":"Wiki Only","wikiaThumbnail":"https://wiki.warframe.com/images/WikiOnly.png?1"}]"#).unwrap();
    assert_eq!(i.image_url(&item("Wiki Only", None)).unwrap(), "https://wiki.warframe.com/images/WikiOnly.png?1");
}

#[test]
fn image_base_avoids_redirect() {
    assert_eq!(CDN_BASE, "https://raw.githubusercontent.com/wfcd/warframe-items/master/data/img/");
}

#[test]
fn old_cache_format_is_stale() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(IMAGES_FILE), r#"{"by_ref":{"/a":"a.png"},"by_name":{},"saved_at":99999999999}"#).unwrap();
    let store = wfm_core::store::Store::new(dir.path());
    let cached: ImageIndex = store.load(IMAGES_FILE);
    assert!(!cached.is_current());
}

const MODS: &str = r#"[
 {"uniqueName":"/Lotus/Upgrades/Mods/Pistol/WeaponStatusChanceSPMod","name":"Galvanized Shot","imageName":"x.jpg",
  "wikiaThumbnail":"https://wiki.warframe.com/images/GalvanizedShotMod.png?cb675",
  "levelStats":[
   {"stats":["+7.3% Status Chance","On Kill:\\n+3.6% <DT_FIRE_COLOR>Heat Damage"]},
   {"stats":["+80% Status Chance","On Kill:\\n+40% <DT_FIRE_COLOR>Heat Damage"]}
  ]},
 {"uniqueName":"/Lotus/Arcane/Energize","name":"Arcane Energize","imageName":"a.png",
  "wikiaThumbnail":"https://static.wikia.nocookie.net/x.png",
  "levelStats":[{"stats":["Replenish 150 Energy\\n+1 Arcane Revive","+1 Arcane Revive"]}]}
]"#;

#[test]
fn mod_effect_per_rank_cleaned() {
    let mut i = ImageIndex::default();
    i.add_json(MODS).unwrap();
    let e = i.effect(&item("Galvanized Shot", Some("/Lotus/Upgrades/Mods/Pistol/WeaponStatusChanceSPMod"))).unwrap();
    assert_eq!(e.card.as_deref(), Some("https://wiki.warframe.com/images/GalvanizedShotMod.png?cb675"));
    assert_eq!(e.ranks.len(), 2);
    assert_eq!(e.ranks[1], vec!["+80% Status Chance".to_string(), "On Kill:\n+40% Heat Damage".to_string()]);
    // por nombre si no hay ruta
    assert!(i.effect(&item("Galvanized Shot", None)).is_some());
}

#[test]
fn effect_drops_repeated_lines_and_non_wiki_cards() {
    let mut i = ImageIndex::default();
    i.add_json(MODS).unwrap();
    let e = i.effect(&item("Arcane Energize", None)).unwrap();
    assert_eq!(e.card, None);
    assert_eq!(e.ranks[0], vec!["Replenish 150 Energy\n+1 Arcane Revive".to_string()]);
}

#[test]
fn no_effect_for_items_without_stats() {
    assert!(idx().effect(&item("Rhino Prime", None)).is_none());
    // Nombre parcial no cuenta: "Galvanized" no es "Galvanized Shot"
    let mut i = ImageIndex::default();
    i.add_json(MODS).unwrap();
    assert!(i.effect(&item("Galvanized Shot Extra", None)).is_none());
}

#[test]
fn warframe_parts_get_their_own_generic_images() {
    let i = idx();
    // El plano principal no toma la imagen del warframe aunque exista por nombre
    let mut j = ImageIndex::default();
    j.add_json(r#"[{"uniqueName":"/Lotus/Powersuits/Mesa/MesaPrime","name":"Mesa Prime","imageName":"MesaPrime.png"}]"#).unwrap();
    assert_eq!(j.image_url(&item("Mesa Prime Blueprint", None)).unwrap(), "https://wiki.warframe.com/images/Blueprint.png");
    assert_eq!(i.image_url(&item("Mesa Prime Blueprint", None)).unwrap(), "https://wiki.warframe.com/images/Blueprint.png");
    assert_eq!(i.image_url(&item("Mesa Prime Chassis Blueprint", None)).unwrap(), "https://wiki.warframe.com/images/PrimeChassis.png");
    assert_eq!(i.image_url(&item("Mesa Prime Systems Blueprint", None)).unwrap(), "https://wiki.warframe.com/images/PrimeSystems.png");
    assert_eq!(i.image_url(&item("Mesa Prime Neuroptics Blueprint", None)).unwrap(), "https://wiki.warframe.com/images/PrimeHelmet.png");
    // Por ruta del juego sigue teniendo prioridad
    assert_eq!(
        i.image_url(&item("Rhino Prime Systems Blueprint", Some("/Lotus/Types/Recipes/WarframeRecipes/RhinoPrimeSystemsComponent"))).unwrap(),
        format!("{CDN_BASE}prime-systems.png")
    );
}

#[test]
fn weapon_parts_use_generic_wiki_icons() {
    let i = idx();
    let w = "https://wiki.warframe.com/images/";
    assert_eq!(i.image_url(&item("Soma Prime Barrel", None)).unwrap(), format!("{w}GenericGunPrimeBarrel.png"));
    assert_eq!(i.image_url(&item("Soma Prime Receiver", None)).unwrap(), format!("{w}GenericGunPrimeReceiver.png"));
    assert_eq!(i.image_url(&item("Soma Prime Stock", None)).unwrap(), format!("{w}GenericGunPrimeStock.png"));
    assert_eq!(i.image_url(&item("Nikana Prime Blade", None)).unwrap(), format!("{w}GenericWeaponPrimeBlade.png"));
    assert_eq!(i.image_url(&item("Nikana Prime Hilt", None)).unwrap(), format!("{w}GenericWeaponPrimeHilt.png"));
    // Sin genérico en la wiki: no se inventa una URL
    assert!(i.image_url(&item("Paris Prime Upper Limb", None)).is_none());
}
