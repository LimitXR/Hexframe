//! Artículos abiertos recientemente.
use serde::{Deserialize, Serialize};

pub const MAX_RECENTS: usize = 10;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Recents {
    pub slugs: Vec<String>,
}

impl Recents {
    pub fn push(&mut self, slug: &str) {
        self.slugs.retain(|s| s != slug);
        self.slugs.insert(0, slug.to_string());
        self.slugs.truncate(MAX_RECENTS);
    }
}
