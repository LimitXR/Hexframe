//! Carrito de compras planeadas.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CartLine {
    pub id: String,
    pub slug: String,
    pub item_name_en: String,
    pub seller: String,
    pub order_id: String,
    pub platinum: u32,
    pub quantity: u32,
    pub rank: Option<u8>,
    pub trading_tax: u32,
    #[serde(default)]
    pub unavailable: bool,
}

impl CartLine {
    #[allow(clippy::too_many_arguments)]
    pub fn new(slug: &str, item_name_en: &str, seller: &str, order_id: &str, platinum: u32, quantity: u32, rank: Option<u8>, trading_tax: u32) -> Self {
        CartLine {
            id: uuid::Uuid::new_v4().to_string(),
            slug: slug.into(),
            item_name_en: item_name_en.into(),
            seller: seller.into(),
            order_id: order_id.into(),
            platinum,
            quantity: quantity.max(1),
            rank,
            trading_tax,
            unavailable: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Cart {
    pub lines: Vec<CartLine>,
}

impl Cart {
    pub fn add(&mut self, line: CartLine) {
        self.lines.push(line);
    }
    pub fn remove(&mut self, id: &str) {
        self.lines.retain(|l| l.id != id);
    }
    /// Cantidad 0 elimina la línea.
    pub fn set_quantity(&mut self, id: &str, q: u32) {
        if q == 0 {
            return self.remove(id);
        }
        if let Some(l) = self.lines.iter_mut().find(|l| l.id == id) {
            l.quantity = q;
        }
    }
    pub fn total_platinum(&self) -> u32 {
        self.lines.iter().map(|l| l.platinum * l.quantity).sum()
    }
    pub fn total_tax(&self) -> u64 {
        self.lines.iter().map(|l| l.trading_tax as u64 * l.quantity as u64).sum()
    }
    pub fn mark_unavailable(&mut self, existing_order_ids: &HashSet<String>) {
        for l in &mut self.lines {
            l.unavailable = !existing_order_ids.contains(&l.order_id);
        }
    }
}
