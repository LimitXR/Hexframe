//! ¿Conviene comprar el set completo o las partes por separado?
use crate::catalog::{Catalog, CatalogItem};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PartPrice {
    pub slug: String,
    pub name_en: String,
    pub quantity: u32,
    pub unit_price: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind")]
pub enum SetVerdict {
    BuySet { saves: u32 },
    BuyParts { saves: u32 },
    Same,
    MissingParts { slugs: Vec<String> },
    NoSetSellers,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SetComparison {
    pub set_price: Option<u32>,
    pub parts: Vec<PartPrice>,
    pub parts_total: Option<u32>,
    pub verdict: SetVerdict,
}

/// Partes del set (sin el propio set), en el orden que da la API.
pub fn set_parts<'a>(catalog: &'a Catalog, set: &CatalogItem) -> Vec<&'a CatalogItem> {
    set.set_parts
        .iter()
        .filter(|id| **id != set.id)
        .filter_map(|id| catalog.by_id(id))
        .filter(|it| !it.set_root)
        .collect()
}

fn is_root(it: &CatalogItem) -> bool {
    it.set_root || it.slug.ends_with("_set")
}

/// Set al que pertenece el artículo (o él mismo si es el set) y sus partes, en el orden de la API.
/// `None` si no forma parte de un set. Usa los `set_parts` del propio artículo, que en las partes
/// también listan a sus hermanas y al set.
pub fn set_family<'a>(catalog: &'a Catalog, item: &CatalogItem) -> Option<(&'a CatalogItem, Vec<&'a CatalogItem>)> {
    let members: Vec<&CatalogItem> = item.set_parts.iter().filter_map(|id| catalog.by_id(id)).collect();
    let root = if is_root(item) { catalog.by_id(&item.id)? } else { *members.iter().find(|m| is_root(m))? };
    let parts: Vec<&CatalogItem> = members.into_iter().filter(|m| m.id != root.id).collect();
    (!parts.is_empty()).then_some((root, parts))
}

pub fn compare_set(set_price: Option<u32>, parts: Vec<PartPrice>) -> SetComparison {
    let missing: Vec<String> = parts.iter().filter(|p| p.unit_price.is_none()).map(|p| p.slug.clone()).collect();
    let parts_total = missing
        .is_empty()
        .then(|| parts.iter().map(|p| p.unit_price.unwrap() * p.quantity).sum::<u32>());
    let verdict = match (set_price, parts_total) {
        _ if !missing.is_empty() => SetVerdict::MissingParts { slugs: missing },
        (None, _) => SetVerdict::NoSetSellers,
        (Some(s), Some(t)) if s < t => SetVerdict::BuySet { saves: t - s },
        (Some(s), Some(t)) if t < s => SetVerdict::BuyParts { saves: s - t },
        _ => SetVerdict::Same,
    };
    SetComparison { set_price, parts, parts_total, verdict }
}
