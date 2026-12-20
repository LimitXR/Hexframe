//! Persistencia en archivos JSON dentro de la carpeta de datos de la app.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const CART: &str = "cart.json";
pub const FAVORITES: &str = "favorites.json";
pub const RECENTS: &str = "recents.json";
pub const SETTINGS: &str = "settings.json";
pub const CATALOG: &str = "catalog.json";
pub const VERSIONS: &str = "versions.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub hotkey: String,
    pub autostart: bool,
    pub first_run_done: bool,
    /// Estado elegido a mano con "mantener por" (sobrevive a reinicios hasta vencer).
    pub status_saved: Option<crate::presence::SavedStatus>,
    /// Identificador de este equipo para la conexión en vivo de warframe.market.
    pub device_id: String,
    /// "en" (por defecto) o "es".
    pub language: String,
    /// Ya pasó por la bienvenida (idioma e inicio de sesión opcional).
    pub welcome_done: bool,
    /// Qué fisuras mostrar: "normal" o "steel" (Camino de Acero).
    pub fissure_mode: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { hotkey: "Alt+Shift+M".into(), autostart: true, first_run_done: false, status_saved: None, device_id: String::new(), language: "en".into(), welcome_done: false, fissure_mode: "steel".into() }
    }
}

#[derive(Debug, Clone)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: impl AsRef<Path>) -> Self {
        Store { dir: dir.as_ref().to_path_buf() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Lee `name`; si falta devuelve `Default`. Si está corrupto lo renombra
    /// a `<name>.bak` y devuelve `Default`.
    pub fn load<T: DeserializeOwned + Default>(&self, name: &str) -> T {
        let path = self.dir.join(name);
        let Ok(text) = std::fs::read_to_string(&path) else { return T::default() };
        match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(_) => {
                let _ = std::fs::rename(&path, self.dir.join(format!("{name}.bak")));
                T::default()
            }
        }
    }

    /// Escritura atómica: `<name>.tmp` y luego rename.
    pub fn save<T: Serialize>(&self, name: &str, value: &T) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(format!("{name}.tmp"));
        std::fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
        std::fs::rename(tmp, self.dir.join(name))
    }
}
