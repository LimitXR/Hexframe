//! Idioma de los textos que arma el backend (errores, avisos). Inglés por defecto.
use crate::search::Lang;
use std::sync::atomic::{AtomicBool, Ordering};

static SPANISH: AtomicBool = AtomicBool::new(false);

pub fn set_lang(lang: Lang) {
    SPANISH.store(lang == Lang::Es, Ordering::Relaxed);
}

pub fn lang() -> Lang {
    if SPANISH.load(Ordering::Relaxed) { Lang::Es } else { Lang::En }
}

/// Elige el texto según el idioma de la app.
pub fn tr<'a>(es: &'a str, en: &'a str) -> &'a str {
    if SPANISH.load(Ordering::Relaxed) { es } else { en }
}

/// "en" o "es" (como se guarda en la configuración) a `Lang`; cualquier otro valor es inglés.
pub fn parse(code: &str) -> Lang {
    if code.eq_ignore_ascii_case("es") { Lang::Es } else { Lang::En }
}
