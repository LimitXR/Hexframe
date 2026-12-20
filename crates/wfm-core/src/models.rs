//! Tipos de la API v2 de warframe.market (solo lo que usa la app).
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Envoltorio `{ "data": ... }` de todas las respuestas v2.
#[derive(Debug, Clone, Deserialize)]
pub struct Envelope<T> {
    pub data: T,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ApiI18n {
    pub name: String,
    pub icon: Option<String>,
    pub thumb: Option<String>,
    pub wiki_link: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ApiItem {
    pub id: String,
    pub slug: String,
    pub game_ref: Option<String>,
    pub tags: Vec<String>,
    pub set_root: Option<bool>,
    pub set_parts: Vec<String>,
    pub quantity_in_set: Option<u32>,
    pub max_rank: Option<u8>,
    pub ducats: Option<u32>,
    pub vaulted: Option<bool>,
    pub trading_tax: Option<u32>,
    pub i18n: HashMap<String, ApiI18n>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum UserStatus {
    Ingame,
    Online,
    Invisible,
    /// Cualquier valor desconocido se trata como desconectado.
    #[serde(other)]
    Offline,
}

impl UserStatus {
    /// `Ingame` y `Online` cuentan como disponibles para comerciar.
    pub fn is_available(self) -> bool {
        matches!(self, UserStatus::Ingame | UserStatus::Online)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ApiUser {
    pub ingame_name: String,
    #[serde(default)]
    pub slug: String,
    pub status: UserStatus,
    #[serde(default)]
    pub reputation: Option<i32>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum OrderType {
    Sell,
    Buy,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ApiOrder {
    pub id: String,
    pub r#type: OrderType,
    pub platinum: u32,
    pub quantity: u32,
    #[serde(default)]
    pub rank: Option<u8>,
    pub user: ApiUser,
}
