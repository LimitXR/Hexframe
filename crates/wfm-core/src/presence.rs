//! Estado en warframe.market (En línea / En el juego / Invisible).
//!
//! Automático: En el juego mientras Warframe está abierto, si no En línea. Si el usuario
//! elige uno a mano, se respeta hasta reabrir la app; con "mantener por" se guarda y
//! sobrevive a reinicios hasta que vence (∞ no vence).
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Online,
    Ingame,
    Invisible,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Online => "online",
            Status::Ingame => "ingame",
            Status::Invisible => "invisible",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", content = "minutes")]
pub enum Keep {
    /// Solo hasta cerrar la app.
    Session,
    Minutes(u32),
    Forever,
}

/// Elección manual guardada en disco. `until` en ms desde epoch; `None` = ∞.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SavedStatus {
    pub status: Status,
    pub until: Option<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct Presence {
    manual: Option<Status>,
    saved: Option<SavedStatus>,
}

impl Presence {
    /// Al abrir la app: solo se recupera lo guardado que no venció.
    pub fn from_saved(saved: Option<SavedStatus>, now: i64) -> Self {
        let saved = saved.filter(|s| s.until.map_or(true, |u| u > now));
        Presence { manual: saved.as_ref().map(|s| s.status), saved }
    }

    pub fn set_manual(&mut self, status: Status, keep: Keep, now: i64) {
        self.manual = Some(status);
        self.saved = match keep {
            Keep::Session => None,
            Keep::Minutes(m) => Some(SavedStatus { status, until: Some(now + m as i64 * 60_000) }),
            Keep::Forever => Some(SavedStatus { status, until: None }),
        };
    }

    pub fn set_auto(&mut self) {
        self.manual = None;
        self.saved = None;
    }

    /// Lo que hay que guardar en disco (nada si no se eligió "mantener").
    pub fn saved(&self) -> Option<&SavedStatus> {
        self.saved.as_ref()
    }

    pub fn is_manual(&self) -> bool {
        self.manual.is_some()
    }

    /// Si lo guardado venció, vuelve a automático. Devuelve true si cambió algo.
    pub fn expire(&mut self, now: i64) -> bool {
        if let Some(SavedStatus { until: Some(u), .. }) = self.saved {
            if u <= now {
                self.set_auto();
                return true;
            }
        }
        false
    }

    pub fn effective(&self, now: i64, game_running: bool) -> Status {
        let mut p = self.clone();
        p.expire(now);
        match p.manual {
            Some(s) => s,
            None if game_running => Status::Ingame,
            None => Status::Online,
        }
    }
}

/// ¿Es el ejecutable del juego? (solo se mira la lista de procesos, nada más).
pub fn is_game_process(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n == "warframe.x64.exe" || n == "warframe.exe"
}
