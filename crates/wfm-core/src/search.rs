//! Búsqueda bilingüe sin tildes ni mayúsculas.
use crate::catalog::Catalog;
use serde::{Deserialize, Serialize};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SearchHit {
    pub slug: String,
    pub matched: Lang,
}

/// Minúsculas, sin marcas diacríticas y con espacios colapsados.
pub fn normalize(s: &str) -> String {
    let stripped: String = s.nfd().filter(|c| !is_combining_mark(*c)).collect();
    stripped.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Puntaje de coincidencia: menor es mejor; `None` si no coincide.
fn score(name: &str, q: &str) -> Option<u8> {
    if name == q {
        Some(0)
    } else if name.starts_with(q) {
        Some(1)
    } else if name.split(' ').any(|w| w.starts_with(q)) {
        Some(2)
    } else if name.contains(q) {
        Some(3)
    } else {
        None
    }
}

/// Cada palabra de la consulta es prefijo de alguna palabra de `words`, en cualquier orden.
fn all_words_match<'a>(tokens: &[&str], words: impl Iterator<Item = &'a str> + Clone) -> bool {
    tokens.iter().all(|t| words.clone().any(|w| w.starts_with(t)))
}

pub fn search(catalog: &Catalog, query: &str, limit: usize) -> Vec<SearchHit> {
    let q = normalize(query);
    if q.is_empty() {
        return Vec::new();
    }
    let tokens: Vec<&str> = q.split(' ').collect();
    let multi = tokens.len() > 1;
    let norm = &catalog.index().norm;
    let mut hits: Vec<(u8, usize, &str, Lang, usize)> = Vec::new();
    for (n, (en, es)) in norm.iter().enumerate() {
        let s_en = score(en, &q);
        let s_es = es.as_deref().and_then(|e| score(e, &q));
        let best = match (s_en, s_es) {
            (Some(a), Some(b)) if a < b => Some((a, en.as_str(), Lang::En)),
            (Some(_), Some(b)) => Some((b, es.as_deref().unwrap(), Lang::Es)),
            (Some(a), None) => Some((a, en.as_str(), Lang::En)),
            (None, Some(b)) => Some((b, es.as_deref().unwrap(), Lang::Es)),
            (None, None) if multi => {
                let es_s = es.as_deref().unwrap_or("");
                if all_words_match(&tokens, es_s.split(' ').filter(|w| !w.is_empty())) && !es_s.is_empty() {
                    Some((4, es_s, Lang::Es))
                } else if all_words_match(&tokens, en.split(' ')) {
                    Some((4, en.as_str(), Lang::En))
                } else if all_words_match(&tokens, en.split(' ').chain(es_s.split(' '))) {
                    Some((5, en.as_str(), Lang::En))
                } else {
                    None
                }
            }
            (None, None) => None,
        };
        if let Some((s, name, lang)) = best {
            hits.push((s, name.len(), name, lang, n));
        }
    }
    hits.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(b.2)));
    hits.into_iter()
        .take(limit)
        .map(|(_, _, _, lang, n)| SearchHit { slug: catalog.items[n].slug.clone(), matched: lang })
        .collect()
}
