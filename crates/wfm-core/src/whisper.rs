//! Texto del susurro para pegar en el chat del juego (mismo formato que la web).

/// `rank` solo debe venir con valor para artículos con rango.
pub fn whisper(seller: &str, item_name_en: &str, platinum: u32, rank: Option<u8>) -> String {
    let item = match rank {
        Some(n) => format!("{item_name_en} (rank {n})"),
        None => item_name_en.to_string(),
    };
    format!("/w {seller} Hi! I want to buy: \"{item}\" for {platinum} platinum. (warframe.market)")
}
