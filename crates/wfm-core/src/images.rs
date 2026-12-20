//! Imágenes de artículos desde los datos comunitarios de WFCD (warframe-items),
//! porque las de warframe.market están detrás de un desafío de Cloudflare.
use crate::catalog::CatalogItem;
use crate::search::normalize;
use crate::store::Store;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Origen directo de las imágenes (cdn.warframestat.us redirige acá).
pub const CDN_BASE: &str = "https://raw.githubusercontent.com/wfcd/warframe-items/master/data/img/";
const RELIC_ERAS: &[&str] = &["Lith", "Meso", "Neo", "Axi", "Requiem"];
/// WFCD no tiene imagen de Requiem; se usa la de la wiki.
const REQUIEM_RELIC: &str = "https://wiki.warframe.com/images/RequiemRelicIntact.png";
pub const DATA_BASE: &str = "https://raw.githubusercontent.com/WFCD/warframe-items/master/data/json/";
/// Categorías con artículos comerciables (Relics se omite: pesa ~9 MB).
pub const CATEGORIES: &[&str] = &[
    "Mods", "Arcanes", "Warframes", "Primary", "Secondary", "Melee", "Sentinels", "SentinelWeapons",
    "Archwing", "Arch-Gun", "Arch-Melee", "Pets", "Misc", "Resources", "Fish", "Gear",
];
pub const IMAGES_FILE: &str = "images.json";
const MAX_AGE: Duration = Duration::from_secs(7 * 24 * 3600);

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ImageIndex {
    by_ref: HashMap<String, String>,
    by_name: HashMap<String, String>,
    #[serde(default)]
    saved_at: u64,
    /// Formato del archivo en disco; uno distinto se descarta.
    #[serde(default)]
    format: u32,
    /// Efecto de mods y arcanos, por ruta del juego y por nombre.
    #[serde(default)]
    effects_by_ref: HashMap<String, Effect>,
    #[serde(default)]
    effects_by_name: HashMap<String, Effect>,
}

/// Qué hace un mod o arcano (texto en inglés de WFCD) y su carta de la wiki.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Effect {
    /// Carta completa (solo mods tienen texto en la imagen); solo wiki.warframe.com.
    pub card: Option<String>,
    /// Líneas del efecto para cada rango, desde el 0.
    pub ranks: Vec<Vec<String>>,
}

const FORMAT: u32 = 3;

#[derive(Deserialize)]
struct WfcdLevel {
    #[serde(default)]
    stats: Vec<String>,
}

/// Quita etiquetas del juego (`<DT_FIRE_COLOR>`), convierte `\n` en salto de línea
/// y descarta líneas que ya aparecen dentro de otra.
fn clean_stats(stats: &[String]) -> Vec<String> {
    let cleaned: Vec<String> = stats
        .iter()
        .map(|s| {
            let s = s.replace("\\n", "\n");
            let mut out = String::with_capacity(s.len());
            let mut in_tag = false;
            for ch in s.chars() {
                match ch {
                    '<' => in_tag = true,
                    '>' if in_tag => in_tag = false,
                    c if !in_tag => out.push(c),
                    _ => {}
                }
            }
            out.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
        })
        .filter(|s| !s.is_empty())
        .collect();
    let mut keep: Vec<String> = Vec::new();
    for (i, s) in cleaned.iter().enumerate() {
        let inside_other = cleaned.iter().enumerate().any(|(j, o)| j != i && o.len() > s.len() && o.lines().any(|l| l == s));
        if !inside_other && !keep.contains(s) {
            keep.push(s.clone());
        }
    }
    keep
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WfcdEntry {
    unique_name: Option<String>,
    name: Option<String>,
    image_name: Option<String>,
    wikia_thumbnail: Option<String>,
    #[serde(default)]
    components: Vec<WfcdEntry>,
    #[serde(default)]
    level_stats: Vec<WfcdLevel>,
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_ascii_uppercase().to_string() + &c.as_str().to_ascii_lowercase()).unwrap_or_default()
}

/// Imagen propia de las partes prime de warframes, para que no repitan la del set.
/// "X Prime Blueprint" → plano; Chassis/Systems → genéricas de la wiki; Neuroptics → casco genérico de la wiki.
fn prime_part_image(words: &[&str]) -> Option<String> {
    let mut w: Vec<&str> = words.to_vec();
    let had_bp = w.last().is_some_and(|l| l.eq_ignore_ascii_case("blueprint"));
    if had_bp {
        w.pop();
    }
    let prime_at = w.iter().position(|x| x.eq_ignore_ascii_case("prime"))?;
    let last = *w.last()?;
    if prime_at == w.len() - 1 {
        return had_bp.then(|| "https://wiki.warframe.com/images/Blueprint.png".to_string());
    }
    const WIKI: &str = "https://wiki.warframe.com/images/";
    let tail = &w[prime_at + 1..];
    if tail.len() == 1 {
        match last.to_ascii_lowercase().as_str() {
            "chassis" => return Some(format!("{WIKI}PrimeChassis.png")),
            "systems" => return Some(format!("{WIKI}PrimeSystems.png")),
            "neuroptics" => return Some(format!("{WIKI}PrimeHelmet.png")),
            "barrel" | "receiver" | "stock" => return Some(format!("{WIKI}GenericGunPrime{}.png", capitalize(last))),
            _ => {}
        }
    }
    // Partes de armas cuerpo a cuerpo, arcos y otras: "Blade", "Hilt", "Upper Limb"…
    // Solo los genéricos que existen en la wiki; el resto usa la imagen del set.
    const WEAPON_PARTS: &[&str] = &["blade", "guard", "hilt"];
    let name = tail.join(" ").to_ascii_lowercase();
    if WEAPON_PARTS.contains(&name.as_str()) {
        let camel: String = tail.iter().map(|t| capitalize(t)).collect();
        return Some(format!("{WIKI}GenericWeaponPrime{camel}.png"));
    }
    None
}

impl ImageIndex {
    /// Agrega un archivo de WFCD (un array JSON). Las entradas mal formadas se ignoran.
    pub fn add_json(&mut self, json: &str) -> Result<(), serde_json::Error> {
        let values: Vec<serde_json::Value> = serde_json::from_str(json)?;
        for v in values {
            let Ok(e) = serde_json::from_value::<WfcdEntry>(v) else { continue };
            self.add_entry(&e);
        }
        Ok(())
    }

    fn add_entry(&mut self, e: &WfcdEntry) {
        if !e.level_stats.is_empty() {
            let effect = Effect {
                card: e.wikia_thumbnail.clone().filter(|w| w.starts_with("https://wiki.warframe.com/")),
                ranks: e.level_stats.iter().map(|l| clean_stats(&l.stats)).collect(),
            };
            if let Some(u) = &e.unique_name {
                self.effects_by_ref.insert(u.clone(), effect.clone());
            }
            if let Some(n) = &e.name {
                self.effects_by_name.insert(normalize(n), effect);
            }
        }
        // Se guarda la URL completa: la imagen de WFCD o, si no hay, la de la wiki.
        let url = e
            .image_name
            .as_ref()
            .map(|i| format!("{CDN_BASE}{i}"))
            .or_else(|| e.wikia_thumbnail.clone().filter(|w| w.starts_with("https://")));
        if let Some(img) = &url {
            if let Some(u) = &e.unique_name {
                self.by_ref.insert(u.clone(), img.clone());
            }
            if let Some(n) = &e.name {
                self.by_name.insert(normalize(n), img.clone());
            }
        }
        let parent = e.name.as_deref().unwrap_or_default();
        for c in &e.components {
            let Some(img) = c.image_name.as_ref().map(|i| format!("{CDN_BASE}{i}")) else { continue };
            let img = &img;
            if let Some(u) = &c.unique_name {
                self.by_ref.entry(u.clone()).or_insert_with(|| img.clone());
            }
            if let Some(n) = &c.name {
                self.by_name.entry(normalize(&format!("{parent} {n}"))).or_insert_with(|| img.clone());
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.by_ref.is_empty() && self.by_name.is_empty()
    }

    /// URL de la imagen: por ruta del juego; reliquias por era; luego por nombre,
    /// quitando palabras del final ("Rhino Prime Chassis Blueprint" → "Rhino Prime").
    pub fn image_url(&self, item: &CatalogItem) -> Option<String> {
        if let Some(u) = item.game_ref.as_ref().and_then(|r| self.by_ref.get(r)) {
            return Some(u.clone());
        }
        let words: Vec<&str> = item.name_en.split_whitespace().collect();
        if words.len() >= 2 && words.last().is_some_and(|w| w.eq_ignore_ascii_case("relic")) {
            if let Some(era) = RELIC_ERAS.iter().find(|e| e.eq_ignore_ascii_case(words[0])) {
                if *era == "Requiem" {
                    return Some(REQUIEM_RELIC.to_string());
                }
                return Some(format!("{CDN_BASE}Relic{era}A.png"));
            }
        }
        // Nombre exacto, o sin el "Blueprint" final (las partes de WFCD no lo llevan)
        // Sin "Blueprint" solo para partes ("X Prime Chassis Blueprint"), no para el plano
        // principal ("X Prime Blueprint"), que si no tomaría la imagen del warframe.
        let ends_bp = words.len() > 2
            && words.last().is_some_and(|w| w.eq_ignore_ascii_case("blueprint"))
            && !words[words.len() - 2].eq_ignore_ascii_case("prime");
        let shortest = if ends_bp { words.len() - 1 } else { words.len() };
        if let Some(u) = (shortest..=words.len()).rev().find_map(|n| self.by_name.get(&normalize(&words[..n].join(" ")))) {
            return Some(u.clone());
        }
        if let Some(u) = prime_part_image(&words) {
            return Some(u);
        }
        (1..=words.len()).rev().find_map(|n| self.by_name.get(&normalize(&words[..n].join(" "))).cloned())
    }

    /// Efecto del mod o arcano: por ruta del juego o por nombre exacto.
    pub fn effect(&self, item: &CatalogItem) -> Option<&Effect> {
        item.game_ref
            .as_ref()
            .and_then(|r| self.effects_by_ref.get(r))
            .or_else(|| self.effects_by_name.get(&normalize(&item.name_en)))
    }

    /// `true` si el índice está en el formato actual (URLs completas).
    pub fn is_current(&self) -> bool {
        self.format == FORMAT
    }

    fn fresh(&self) -> bool {
        if !self.is_current() {
            return false;
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        !self.is_empty() && now.saturating_sub(self.saved_at) < MAX_AGE.as_secs()
    }
}

/// Índice de imágenes: caché si tiene menos de 7 días; si no, descarga de WFCD.
/// Sin red usa la caché vieja; sin nada devuelve un índice vacío.
pub async fn load_image_index(store: &Store) -> ImageIndex {
    let cached: ImageIndex = store.load(IMAGES_FILE);
    if cached.fresh() {
        return cached;
    }
    let http = reqwest::Client::builder().timeout(Duration::from_secs(60)).build();
    let Ok(http) = http else { return cached };
    let mut idx = ImageIndex::default();
    for cat in CATEGORIES {
        let url = format!("{DATA_BASE}{cat}.json");
        let Ok(resp) = http.get(&url).send().await else { continue };
        let Ok(text) = resp.text().await else { continue };
        let _ = idx.add_json(&text);
    }
    if idx.is_empty() {
        return if cached.is_current() { cached } else { ImageIndex::default() };
    }
    idx.format = FORMAT;
    idx.saved_at = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let _ = store.save(IMAGES_FILE, &idx);
    idx
}
