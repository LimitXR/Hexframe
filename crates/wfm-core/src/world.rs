//! Rotaciones del juego: ciclos de mundos abiertos, Baro, cascadas del vacío y arbitrajes.
//! Ciclos, Baro y fisuras salen de api.warframestat.us; los arbitrajes del calendario
//! de browse.wf (warframestat los da rotos) con nombres de nodo de WFCD.
use chrono::{DateTime, Datelike, Duration as ChronoDuration, TimeZone, Utc};
use crate::search::Lang;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

pub const WORLDSTATE_URL: &str = "https://api.warframestat.us/pc/?language=en";
pub const ARBYS_URL: &str = "https://browse.wf/arbys.txt";
pub const SOLNODES_URL: &str = "https://raw.githubusercontent.com/WFCD/warframe-worldstate-data/master/data/solNodes.json";
/// Próximos arbitrajes que se muestran después del actual.
const NEXT_ARBYS: usize = 3;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawCycle {
    pub expiry: Option<DateTime<Utc>>,
    #[serde(default)]
    pub state: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawTrader {
    pub activation: Option<DateTime<Utc>>,
    pub expiry: Option<DateTime<Utc>>,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub active: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawFissure {
    pub expiry: Option<DateTime<Utc>>,
    #[serde(default)]
    pub node: String,
    #[serde(default)]
    pub mission_type: String,
    #[serde(default)]
    pub tier: String,
    #[serde(default)]
    pub is_hard: bool,
    #[serde(default)]
    pub is_storm: bool,
}

/// Lo que se usa del estado del mundo de warframestat; lo que falte queda vacío.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawWorld {
    pub cetus_cycle: Option<RawCycle>,
    pub vallis_cycle: Option<RawCycle>,
    pub cambion_cycle: Option<RawCycle>,
    pub duviri_cycle: Option<RawCycle>,
    pub zariman_cycle: Option<RawCycle>,
    pub void_trader: Option<RawTrader>,
    #[serde(default)]
    pub fissures: Vec<RawFissure>,
    /// Fin de las misiones de Cetus en el estado oficial: de ahí salen Cetus, Cambion y Zariman.
    #[serde(skip)]
    pub cetus_bounty_end: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SolNode {
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub enemy: String,
    #[serde(default, rename = "type")]
    pub mission: String,
}

pub type SolNodes = HashMap<String, SolNode>;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CycleView {
    pub key: String,
    pub place: String,
    pub state: String,
    /// Fin del estado actual, en milisegundos Unix.
    pub expiry: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BaroView {
    pub active: bool,
    pub location: String,
    pub activation: i64,
    pub expiry: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FissureView {
    pub node: String,
    /// Camino de Acero (true) o normal (false).
    pub steel: bool,
    /// Lith, Meso, Neo, Axi, Requiem u Omnia.
    pub tier: String,
    pub mission: String,
    pub expiry: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ArbiView {
    pub node: String,
    pub mission: String,
    pub faction: String,
    pub start: i64,
    pub end: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Rotations {
    pub cycles: Vec<CycleView>,
    pub baro: Option<BaroView>,
    /// Fisuras del Vacío activas (normales y del Camino de Acero), por era y luego por fin.
    pub fissures: Vec<FissureView>,
    pub arbitration: Option<ArbiView>,
    pub next_arbitrations: Vec<ArbiView>,
    pub daily_reset: i64,
    pub weekly_reset: i64,
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

fn state_name(state: &str, lang: Lang) -> String {
    if lang == Lang::En {
        return capitalize(state);
    }
    match state.to_ascii_lowercase().as_str() {
        "day" => "Día".into(),
        "night" => "Noche".into(),
        "warm" => "Cálido".into(),
        "cold" => "Frío".into(),
        "fass" => "Fass".into(),
        "vome" => "Vome".into(),
        "joy" => "Alegría".into(),
        "anger" => "Ira".into(),
        "envy" => "Envidia".into(),
        "sorrow" => "Pena".into(),
        "fear" => "Miedo".into(),
        "corpus" => "Corpus".into(),
        "grineer" => "Grineer".into(),
        other => capitalize(other),
    }
}

fn mission_name(m: &str, lang: Lang) -> String {
    if lang == Lang::En {
        return m.to_string();
    }
    match m {
        "Interception" => "Intercepción",
        "Capture" => "Captura",
        "Mobile Defense" => "Defensa móvil",
        "Defense" => "Defensa",
        "Survival" => "Supervivencia",
        "Excavation" => "Excavación",
        "Disruption" => "Disrupción",
        "Extermination" => "Exterminio",
        "Sabotage" => "Sabotaje",
        "Spy" => "Espionaje",
        "Rescue" => "Rescate",
        "Assassination" => "Asesinato",
        "Mobile Defence" => "Defensa móvil",
        "Infested Salvage" => "Recuperación Infestada",
        "Dark Sector Survival" => "Supervivencia (Sector Oscuro)",
        "Dark Sector Defense" => "Defensa (Sector Oscuro)",
        "Dark Sector Excavation" => "Excavación (Sector Oscuro)",
        "Dark Sector Disruption" => "Disrupción (Sector Oscuro)",
        "Dark Sector Interception" => "Intercepción (Sector Oscuro)",
        "Dark Sector Defection" => "Deserción (Sector Oscuro)",
        "Mirror Defense" => "Defensa espejo",
        "Alchemy" => "Alquimia",
        "Defection" => "Deserción",
        "Hijack" => "Secuestro",
        "Assault" => "Asalto",
        "Skirmish" => "Escaramuza",
        "Volatile" => "Volátil",
        "Void Cascade" => "Cascada del Vacío",
        "Void Flood" => "Inundación del Vacío",
        "Void Armageddon" => "Armagedón del Vacío",
        "Hive" | "Hive Sabotage" => "Sabotaje de colmena",
        other => other,
    }
    .to_string()
}

fn planet_name(p: &str, lang: Lang) -> &str {
    if lang == Lang::En {
        return p;
    }
    match p {
        "Earth" => "Tierra",
        "Mercury" => "Mercurio",
        "Mars" => "Marte",
        "Jupiter" => "Júpiter",
        "Saturn" => "Saturno",
        "Uranus" => "Urano",
        "Neptune" => "Neptuno",
        "Pluto" => "Plutón",
        "Phobos" => "Fobos",
        "Void" => "Vacío",
        "Kuva Fortress" => "Fortaleza Kuva",
        "Veil" => "Velo",
        other => other,
    }
}

/// Nombre de nodo en español: resuelve claves ("TauNode104"), traduce el planeta
/// ("Galatea (Neptune)" → "Galatea (Neptuno)"), los relés ("Kronia Relay" → "Relé Kronia")
/// y deja solo la región cuando el nombre es "Misión (Región)".
fn node_name(raw: &str, nodes: &SolNodes, lang: Lang) -> String {
    let n = nodes.get(raw);
    let value = n.map(|n| n.value.as_str()).filter(|v| !v.is_empty()).unwrap_or(raw);
    let (name, planet) = match value.rsplit_once(" (") {
        Some((a, b)) if b.ends_with(')') => (a, Some(&b[..b.len() - 1])),
        _ => (value, None),
    };
    if let (Some(n), Some(p)) = (n, planet) {
        if !n.mission.is_empty() && name == n.mission {
            return planet_name(p, lang).to_string();
        }
    }
    let name = match name.strip_suffix(" Relay") {
        Some(r) if lang == Lang::Es => format!("Relé {r}"),
        _ => name.to_string(),
    };
    match planet {
        Some(p) => format!("{name} ({})", planet_name(p, lang)),
        None => name,
    }
}

/// Líneas `epoch,NodoClave` del calendario de browse.wf; las mal formadas se ignoran.
pub fn parse_arbys(text: &str) -> Vec<(i64, String)> {
    let mut rows: Vec<(i64, String)> = text
        .lines()
        .filter_map(|l| {
            let (ts, node) = l.trim().split_once(',')?;
            let ts: i64 = ts.trim().parse().ok()?;
            let node = node.trim();
            (ts > 0 && !node.is_empty()).then(|| (ts, node.to_string()))
        })
        .collect();
    rows.sort_by_key(|r| r.0);
    rows
}

fn ms(d: Option<DateTime<Utc>>) -> Option<i64> {
    d.map(|d| d.timestamp_millis())
}

fn next_midnight(now: DateTime<Utc>) -> DateTime<Utc> {
    let today = Utc.with_ymd_and_hms(now.year(), now.month(), now.day(), 0, 0, 0).unwrap();
    today + ChronoDuration::days(1)
}

fn next_monday(now: DateTime<Utc>) -> DateTime<Utc> {
    let days = 7 - now.weekday().num_days_from_monday() as i64;
    let today = Utc.with_ymd_and_hms(now.year(), now.month(), now.day(), 0, 0, 0).unwrap();
    today + ChronoDuration::days(days)
}

pub fn build(world: &RawWorld, arbys: &[(i64, String)], nodes: &SolNodes, now: DateTime<Utc>, lang: Lang) -> Rotations {
    let es = lang == Lang::Es;
    let places = [
        ("cetus", if es { "Llanuras de Eidolon" } else { "Plains of Eidolon" }, &world.cetus_cycle),
        ("vallis", "Orb Vallis", &world.vallis_cycle),
        ("cambion", if es { "Deriva Cambion" } else { "Cambion Drift" }, &world.cambion_cycle),
        ("duviri", "Duviri", &world.duviri_cycle),
        ("zariman", "Zariman Ten Zero", &world.zariman_cycle),
    ];
    // Los ciclos se calculan acá (horarios fijos y el estado oficial); warframestat es solo respaldo.
    let local = local_cycles(world.cetus_bounty_end, now);
    let cycles = places
        .iter()
        .filter_map(|(key, place, c)| {
            let c = local.iter().find(|(k, _)| k == key).map(|(_, c)| c).or(c.as_ref())?;
            Some(CycleView { key: key.to_string(), place: place.to_string(), state: state_name(&c.state, lang), expiry: ms(c.expiry)? })
        })
        .collect();

    let baro = world.void_trader.as_ref().and_then(|t| {
        Some(BaroView { active: t.active, location: node_name(&t.location, nodes, lang), activation: ms(t.activation)?, expiry: ms(t.expiry)? })
    });

    let now_ms = now.timestamp_millis();
    let tier_order = |t: &str| ["Lith", "Meso", "Neo", "Axi", "Requiem", "Omnia"].iter().position(|x| *x == t).unwrap_or(9);
    let mut fissures: Vec<FissureView> = world
        .fissures
        .iter()
        .filter(|f| !f.is_storm)
        .filter_map(|f| {
            let expiry = ms(f.expiry)?;
            (expiry > now_ms).then(|| FissureView {
                node: node_name(&f.node, nodes, lang),
                steel: f.is_hard,
                tier: f.tier.clone(),
                mission: mission_name(&f.mission_type, lang),
                expiry,
            })
        })
        .collect();
    fissures.sort_by_key(|f| (tier_order(&f.tier), f.expiry));

    let to_view = |i: usize| -> ArbiView {
        let (ts, key) = &arbys[i];
        let end = arbys.get(i + 1).map(|n| n.0).unwrap_or(ts + 3600);
        let n = nodes.get(key);
        ArbiView {
            node: node_name(key, nodes, lang),
            mission: n.map(|n| mission_name(&n.mission, lang)).unwrap_or_default(),
            faction: n.map(|n| n.enemy.clone()).unwrap_or_default(),
            start: ts * 1000,
            end: end * 1000,
        }
    };
    let now_s = now.timestamp();
    let current = arbys.iter().rposition(|(ts, _)| *ts <= now_s);
    let arbitration = current.filter(|&i| arbys.get(i + 1).map_or(now_s < arbys[i].0 + 3600, |n| now_s < n.0)).map(to_view);
    let first_next = current.map_or(0, |i| i + 1);
    let next_arbitrations = (first_next..arbys.len()).take(NEXT_ARBYS).map(to_view).collect();

    Rotations {
        cycles,
        baro,
        fissures,
        arbitration,
        next_arbitrations,
        daily_reset: next_midnight(now).timestamp_millis(),
        weekly_reset: next_monday(now).timestamp_millis(),
    }
}

/// Estado del mundo oficial de Warframe: es el que usan los sitios al día. Solo se toman
/// las fisuras, porque warframestat a veces queda trabado horas.
pub const OFFICIAL_WORLDSTATE_URL: &str = "https://api.warframe.com/cdn/worldState.php";

fn official_mission(mt: &str) -> String {
    let known = match mt {
        "MT_EXTERMINATION" => "Extermination",
        "MT_SURVIVAL" => "Survival",
        "MT_RESCUE" => "Rescue",
        "MT_SABOTAGE" => "Sabotage",
        "MT_INTEL" => "Spy",
        "MT_DEFENSE" => "Defense",
        "MT_MOBILE_DEFENSE" => "Mobile Defense",
        "MT_TERRITORY" => "Interception",
        "MT_CAPTURE" => "Capture",
        "MT_EXCAVATE" => "Excavation",
        "MT_HIVE" => "Hive",
        "MT_ASSASSINATION" => "Assassination",
        "MT_ARTIFACT" => "Disruption",
        "MT_ALCHEMY" => "Alchemy",
        "MT_VOID_CASCADE" => "Void Cascade",
        "MT_CORRUPTION" => "Void Flood",
        "MT_ARMAGEDDON" => "Void Armageddon",
        "MT_EVACUATION" => "Defection",
        "MT_ASSAULT" => "Assault",
        "MT_RETRIEVAL" => "Hijack",
        "MT_LANDSCAPE" => "Free Roam",
        "MT_ARENA" => "Rathuum",
        "MT_PURSUIT" => "Pursuit",
        "MT_RACE" => "Rush",
        "MT_JUNCTION" => "Junction",
        _ => "",
    };
    if !known.is_empty() {
        return known.to_string();
    }
    // Tipo nuevo: "MT_FOO_BAR" se muestra como "Foo Bar".
    mt.trim_start_matches("MT_")
        .split('_')
        .map(|w| capitalize(&w.to_lowercase()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Fisuras activas del estado del mundo oficial. `None` si la respuesta no se entiende.
pub fn parse_official_fissures(json: &str) -> Option<Vec<RawFissure>> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let missions = v.get("ActiveMissions")?.as_array()?;
    let date = |m: &serde_json::Value, k: &str| -> Option<DateTime<Utc>> {
        let d = &m.get(k)?["$date"]["$numberLong"];
        let ms = d.as_str().and_then(|s| s.parse::<i64>().ok()).or_else(|| d.as_i64())?;
        DateTime::<Utc>::from_timestamp_millis(ms)
    };
    let tiers = ["Lith", "Meso", "Neo", "Axi", "Requiem", "Omnia"];
    Some(
        missions
            .iter()
            .filter_map(|m| {
                let modifier = m.get("Modifier")?.as_str()?;
                let n: usize = modifier.strip_prefix("VoidT")?.parse().ok()?;
                let tier = tiers.get(n.checked_sub(1)?)?;
                Some(RawFissure {
                    expiry: date(m, "Expiry"),
                    node: m.get("Node").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
                    mission_type: official_mission(m.get("MissionType").and_then(|x| x.as_str()).unwrap_or_default()),
                    tier: tier.to_string(),
                    is_hard: m.get("Hard").and_then(|x| x.as_bool()).unwrap_or(false),
                    is_storm: false,
                })
            })
            .collect(),
    )
}

/// Fin de las misiones de Cetus (`SyndicateMissions`, `CetusSyndicate`) del estado oficial.
pub fn parse_cetus_bounty_end(json: &str) -> Option<DateTime<Utc>> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let m = v.get("SyndicateMissions")?.as_array()?.iter().find(|m| m.get("Tag").and_then(|t| t.as_str()) == Some("CetusSyndicate"))?;
    let d = &m["Expiry"]["$date"]["$numberLong"];
    let ms = d.as_str().and_then(|s| s.parse::<i64>().ok()).or_else(|| d.as_i64())?;
    DateTime::<Utc>::from_timestamp_millis(ms)
}

/// Estado oficial: fisuras y fin de las misiones de Cetus. `None` si no se pudo leer.
pub async fn fetch_official(http: &reqwest::Client) -> Option<(Vec<RawFissure>, Option<DateTime<Utc>>)> {
    let r = http.get(OFFICIAL_WORLDSTATE_URL).send().await.ok()?;
    if !r.status().is_success() {
        return None;
    }
    let text = r.text().await.ok()?;
    Some((parse_official_fissures(&text)?, parse_cetus_bounty_end(&text)))
}

fn round_to_minute(ms: i64) -> i64 {
    ((ms as f64 / 60_000.0).round() as i64) * 60_000
}

fn cycle(state: &str, expiry_ms: i64) -> RawCycle {
    RawCycle { expiry: DateTime::<Utc>::from_timestamp_millis(expiry_ms), state: state.to_string() }
}

/// Ciclos de los mundos abiertos calculados en la app, con las mismas reglas que
/// warframe-worldstate-parser (WFCD). Orb Vallis y Duviri siguen un horario fijo;
/// Cetus, Cambion y Zariman necesitan el fin de las misiones de Cetus.
pub fn local_cycles(cetus_bounty_end: Option<DateTime<Utc>>, now: DateTime<Utc>) -> Vec<(&'static str, RawCycle)> {
    let now_ms = now.timestamp_millis();
    let mut out = Vec::new();

    // Orb Vallis: 1600 s por vuelta, los primeros 400 s cálido.
    const VALLIS_START: i64 = 1_770_234_408_000; // 2026-02-04T19:46:48Z
    let since = (now_ms - VALLIS_START).rem_euclid(1_600_000);
    let (state, expiry) = if since < 400_000 { ("warm", now_ms - since + 400_000) } else { ("cold", now_ms - since + 1_600_000) };
    out.push(("vallis", cycle(state, expiry)));

    // Duviri: 5 ánimos de 2 h cada uno.
    const MOODS: [&str; 5] = ["sorrow", "fear", "joy", "anger", "envy"];
    let secs = now_ms.div_euclid(1000) - 52;
    let delta = secs.rem_euclid(36_000);
    let expiry = (now_ms + (7_200 - delta % 7_200) * 1000).div_euclid(60_000) * 60_000;
    out.push(("duviri", cycle(MOODS[(delta / 7_200) as usize], expiry)));

    if let Some(end) = cetus_bounty_end {
        // Cetus: la noche son los últimos 50 min antes del fin de las misiones.
        let end_ms = end.timestamp_millis().div_euclid(60_000) * 60_000;
        let left_s = ((end_ms - now_ms) as f64 / 1000.0).round() as i64;
        let day = left_s > 3_000;
        let left_ms = if day { left_s - 3_000 } else { left_s } * 1000;
        let expiry = round_to_minute(now_ms + left_ms);
        out.push(("cetus", cycle(if day { "day" } else { "night" }, expiry)));
        out.push(("cambion", cycle(if day { "fass" } else { "vome" }, expiry)));

        // Zariman: Corpus y Grineer se alternan cada 2,5 h.
        let clone = end.timestamp_millis() - 5_000;
        let elapsed = (clone - 1_655_182_800_000).rem_euclid(18_000_000);
        let corpus = 18_000_000 - elapsed > 9_000_000;
        out.push(("zariman", cycle(if corpus { "corpus" } else { "grineer" }, round_to_minute(clone))));
    }
    out
}

/// Descarga todo lo necesario. Si una fuente falla, esa parte queda vacía.
pub async fn fetch_raw(http: &reqwest::Client) -> Result<RawWorld, String> {
    let resp = http.get(WORLDSTATE_URL).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("warframestat respondió {}", resp.status()));
    }
    resp.json::<RawWorld>().await.map_err(|e| e.to_string())
}

pub async fn fetch_arbys(http: &reqwest::Client) -> Vec<(i64, String)> {
    match http.get(ARBYS_URL).send().await {
        Ok(r) if r.status().is_success() => parse_arbys(&r.text().await.unwrap_or_default()),
        _ => Vec::new(),
    }
}

pub async fn fetch_nodes(http: &reqwest::Client) -> SolNodes {
    match http.get(SOLNODES_URL).send().await {
        Ok(r) if r.status().is_success() => r.json().await.unwrap_or_default(),
        _ => SolNodes::default(),
    }
}

pub fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("hexframe")
        .build()
        .unwrap_or_default()
}
