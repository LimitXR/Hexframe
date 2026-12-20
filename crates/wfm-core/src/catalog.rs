//! Catálogo local de artículos con nombres en inglés y español.
use crate::models::ApiItem;
use crate::search::normalize;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CatalogItem {
    pub id: String,
    pub slug: String,
    /// Ruta interna del juego (`/Lotus/...`); sirve para buscar la imagen en otra fuente.
    #[serde(default)]
    pub game_ref: Option<String>,
    pub name_en: String,
    pub name_es: Option<String>,
    pub icon: Option<String>,
    pub thumb: Option<String>,
    pub wiki_link: Option<String>,
    pub trading_tax: u32,
    pub ducats: Option<u32>,
    pub vaulted: Option<bool>,
    pub max_rank: Option<u8>,
    pub set_root: bool,
    /// Ids (no slugs) de los artículos del set, como los da la API.
    pub set_parts: Vec<String>,
    pub quantity_in_set: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Catalog {
    pub items: Vec<CatalogItem>,
    #[serde(skip)]
    index: Index,
    /// Slugs cuyo detalle (`/item/{slug}`) ya se fusionó en esta sesión.
    #[serde(skip)]
    detailed: std::collections::HashSet<String>,
}

/// Índices precalculados (no se guardan en disco; se rearman al cargar).
#[derive(Debug, Clone, Default)]
pub(crate) struct Index {
    by_slug: HashMap<String, usize>,
    by_id: HashMap<String, usize>,
    /// (nombre en normalizado, nombre es normalizado) por posición.
    pub(crate) norm: Vec<(String, Option<String>)>,
}

impl Catalog {
    /// Fusiona las descargas en inglés y español. El inglés manda: un
    /// artículo que solo aparece en la lista en español se ignora.
    pub fn from_api(en: Vec<ApiItem>, es: Vec<ApiItem>) -> Catalog {
        let es_names: HashMap<String, String> = es
            .into_iter()
            .filter_map(|i| {
                let name = i.i18n.get("es")?.name.trim().to_string();
                (!name.is_empty()).then_some((i.slug, name))
            })
            .collect();
        let items = en
            .into_iter()
            .map(|i| {
                let en18 = i.i18n.get("en").cloned().unwrap_or_default();
                let name_es = es_names
                    .get(&i.slug)
                    .cloned()
                    .or_else(|| i.i18n.get("es").map(|e| e.name.clone()).filter(|n| !n.trim().is_empty()));
                CatalogItem {
                    name_en: if en18.name.is_empty() { i.slug.clone() } else { en18.name },
                    name_es,
                    icon: en18.icon,
                    thumb: en18.thumb,
                    wiki_link: en18.wiki_link,
                    trading_tax: i.trading_tax.unwrap_or(0),
                    ducats: i.ducats,
                    vaulted: i.vaulted,
                    max_rank: i.max_rank,
                    set_root: i.set_root.unwrap_or(false),
                    set_parts: i.set_parts,
                    quantity_in_set: i.quantity_in_set.unwrap_or(1).max(1),
                    game_ref: i.game_ref,
                    id: i.id,
                    slug: i.slug,
                }
            })
            .collect();
        Catalog::from_items(items)
    }

    /// Construye el catálogo (y sus índices) a partir de artículos ya fusionados,
    /// por ejemplo al leerlo de la caché en disco.
    pub fn from_items(items: Vec<CatalogItem>) -> Catalog {
        let mut index = Index::default();
        for (n, it) in items.iter().enumerate() {
            index.by_slug.insert(it.slug.clone(), n);
            index.by_id.insert(it.id.clone(), n);
            index.norm.push((normalize(&it.name_en), it.name_es.as_deref().map(normalize)));
        }
        Catalog { items, index, detailed: Default::default() }
    }

    /// La lista de `/items` pedida en español ya trae los nombres en inglés y en español.
    pub fn from_bilingual(items: Vec<ApiItem>) -> Catalog {
        Catalog::from_api(items.clone(), items)
    }

    /// Fusiona el detalle de `/item/{slug}` (tax, ducados, partes del set…),
    /// que la lista general no trae. Solo pisa lo que el detalle sí trae.
    pub fn merge_detail(&mut self, d: &ApiItem) {
        let Some(&n) = self.index.by_slug.get(&d.slug) else { return };
        let it = &mut self.items[n];
        if let Some(t) = d.trading_tax {
            it.trading_tax = t;
        }
        if d.ducats.is_some() {
            it.ducats = d.ducats;
        }
        if d.vaulted.is_some() {
            it.vaulted = d.vaulted;
        }
        if d.max_rank.is_some() {
            it.max_rank = d.max_rank;
        }
        if let Some(r) = d.set_root {
            it.set_root = r;
        }
        if !d.set_parts.is_empty() {
            it.set_parts = d.set_parts.clone();
        }
        if let Some(q) = d.quantity_in_set {
            it.quantity_in_set = q.max(1);
        }
        if let Some(en) = d.i18n.get("en") {
            if it.icon.is_none() {
                it.icon = en.icon.clone();
            }
            if it.thumb.is_none() {
                it.thumb = en.thumb.clone();
            }
            if it.wiki_link.is_none() {
                it.wiki_link = en.wiki_link.clone();
            }
        }
        self.detailed.insert(d.slug.clone());
    }

    pub fn is_detailed(&self, slug: &str) -> bool {
        self.detailed.contains(slug)
    }

    pub fn get(&self, slug: &str) -> Option<&CatalogItem> {
        self.index.by_slug.get(slug).map(|&n| &self.items[n])
    }

    pub fn by_id(&self, id: &str) -> Option<&CatalogItem> {
        self.index.by_id.get(id).map(|&n| &self.items[n])
    }

    pub(crate) fn index(&self) -> &Index {
        &self.index
    }
}
