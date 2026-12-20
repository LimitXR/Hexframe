//! Favoritos con precio objetivo opcional.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RankMode {
    Lowest,
    Max,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Favorite {
    pub slug: String,
    /// `None` para artículos sin rango.
    pub rank_mode: Option<RankMode>,
    pub target_price: Option<u32>,
}

/// Lista de favoritos; la clave única es (slug, rank_mode).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Favorites {
    pub items: Vec<Favorite>,
}

impl Favorites {
    pub fn get(&self, slug: &str, mode: Option<RankMode>) -> Option<&Favorite> {
        self.items.iter().find(|f| f.slug == slug && f.rank_mode == mode)
    }
    /// Agrega o quita. Devuelve `true` si quedó marcado.
    pub fn toggle(&mut self, slug: &str, mode: Option<RankMode>) -> bool {
        if self.get(slug, mode).is_some() {
            self.items.retain(|f| !(f.slug == slug && f.rank_mode == mode));
            false
        } else {
            self.items.push(Favorite { slug: slug.into(), rank_mode: mode, target_price: None });
            true
        }
    }
    /// Fija el objetivo; marca el favorito si no existía.
    pub fn set_target(&mut self, slug: &str, mode: Option<RankMode>, price: Option<u32>) {
        if self.get(slug, mode).is_none() {
            self.toggle(slug, mode);
        }
        if let Some(f) = self.items.iter_mut().find(|f| f.slug == slug && f.rank_mode == mode) {
            f.target_price = price;
        }
    }
}
