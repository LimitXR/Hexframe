//! Texto del susurro para pegar en el chat del juego (mismo formato que la web).

/// `rank` solo debe venir con valor para artículos con rango.
pub fn whisper(seller: &str, item_name_en: &str, platinum: u32, rank: Option<u8>) -> String {
    message(seller, "buy", item_name_en, platinum, rank)
}

/// Mensaje para venderle a alguien que publicó una orden de compra.
pub fn sell_whisper(buyer: &str, item_name_en: &str, platinum: u32, rank: Option<u8>) -> String {
    message(buyer, "sell", item_name_en, platinum, rank)
}

fn message(to: &str, verb: &str, item_name_en: &str, platinum: u32, rank: Option<u8>) -> String {
    let item = match rank {
        Some(n) => format!("{item_name_en} (rank {n})"),
        None => item_name_en.to_string(),
    };
    format!("/w {to} Hi! I want to {verb}: \"{item}\" for {platinum} platinum. (warframe.market)")
}
