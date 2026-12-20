//! Cuenta de warframe.market: sesión (token) y órdenes propias.
//!
//! El token sale de la sesión de la página oficial (ventana de inicio de sesión);
//! la app nunca ve contraseñas. Todas las acciones las dispara el usuario, una por clic.
use crate::api::{ApiClient, ApiError};
use crate::models::{Envelope, OrderType};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Me {
    #[serde(default)]
    pub id: String,
    pub ingame_name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub avatar: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MyOrder {
    pub id: String,
    pub r#type: OrderType,
    pub platinum: u32,
    pub quantity: u32,
    #[serde(default)]
    pub rank: Option<u8>,
    #[serde(default = "yes")]
    pub visible: bool,
    pub item_id: String,
    #[serde(default)]
    pub updated_at: Option<String>,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NewOrder {
    pub item_id: String,
    pub r#type: OrderType,
    pub platinum: u32,
    pub quantity: u32,
    pub visible: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<u8>,
}

/// Cambios a una orden: solo se envían los campos con valor.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OrderPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platinum: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<u8>,
}

#[derive(Serialize)]
struct CloseBody {
    quantity: u32,
}

impl ApiClient {
    pub async fn me(&self, token: &str) -> Result<Me, ApiError> {
        Ok(self.send::<Envelope<Me>, ()>(Method::GET, "/me", None, Some(token), None).await?.data)
    }

    pub async fn my_orders(&self, token: &str) -> Result<Vec<MyOrder>, ApiError> {
        Ok(self.send::<Envelope<Vec<MyOrder>>, ()>(Method::GET, "/orders/my", None, Some(token), None).await?.data)
    }

    pub async fn create_order(&self, token: &str, order: &NewOrder) -> Result<MyOrder, ApiError> {
        Ok(self.send::<Envelope<MyOrder>, _>(Method::POST, "/order", None, Some(token), Some(order)).await?.data)
    }

    pub async fn update_order(&self, token: &str, id: &str, patch: &OrderPatch) -> Result<MyOrder, ApiError> {
        let path = format!("/order/{id}");
        Ok(self.send::<Envelope<MyOrder>, _>(Method::PATCH, &path, None, Some(token), Some(patch)).await?.data)
    }

    /// Marca `quantity` unidades como vendidas (si es todo, la orden desaparece).
    pub async fn close_order(&self, token: &str, id: &str, quantity: u32) -> Result<(), ApiError> {
        let path = format!("/order/{id}/close");
        self.send::<serde_json::Value, _>(Method::POST, &path, None, Some(token), Some(&CloseBody { quantity })).await?;
        Ok(())
    }

    pub async fn delete_order(&self, token: &str, id: &str) -> Result<(), ApiError> {
        let path = format!("/order/{id}");
        self.send::<serde_json::Value, ()>(Method::DELETE, &path, None, Some(token), None).await?;
        Ok(())
    }
}

/// ¿Tiene forma de JWT? (tres partes base64url, la primera empieza con `eyJ`).
pub fn looks_like_jwt(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() == 3
        && s.starts_with("eyJ")
        && parts.iter().all(|p| p.len() >= 4 && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'))
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Tokens posibles entre las cookies de la página: primero la cookie `JWT`,
/// después cualquier otra cuyo valor tenga forma de JWT. Sin repetidos.
pub fn token_candidates(cookies: &[(String, String)]) -> Vec<String> {
    let clean = |v: &str| {
        let v = percent_decode(v);
        let v = v.trim().trim_matches('"').trim();
        let v = v.strip_prefix("JWT ").or_else(|| v.strip_prefix("Bearer ")).unwrap_or(v);
        v.trim().to_string()
    };
    let mut sorted: Vec<&(String, String)> = cookies.iter().collect();
    sorted.sort_by_key(|(n, _)| if n.eq_ignore_ascii_case("jwt") { 0 } else { 1 });
    let mut out: Vec<String> = Vec::new();
    for (_, v) in sorted {
        let v = clean(v);
        if looks_like_jwt(&v) && !out.contains(&v) {
            out.push(v);
        }
    }
    out
}
