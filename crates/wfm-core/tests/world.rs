use chrono::{DateTime, TimeZone, Utc};
use wfm_core::search::Lang;
use wfm_core::world::*;

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 20, 6, 10, 0).unwrap()
}

fn ws() -> RawWorld {
    serde_json::from_str(include_str!("fixtures/worldstate.json")).unwrap()
}

const ARBYS: &str = "1797746400,SolNode211\n1797750000,SolNode1\n1797753600,SolNode2\nbad line\n1797757200,SolNode99999\n";

fn nodes() -> SolNodes {
    serde_json::from_str(r#"{
      "SolNode211":{"value":"Ose (Europa)","enemy":"Corpus","type":"Interception"},
      "SolNode1":{"value":"Galatea (Neptune)","enemy":"Corpus","type":"Capture"},
      "SolNode2":{"value":"Aphrodite (Venus)","enemy":"Grineer","type":"Mobile Defense"}
    }"#).unwrap()
}

#[test]
fn cycles_in_order_with_spanish_states() {
    let r = build(&ws(), &parse_arbys(ARBYS), &nodes(), now(), Lang::Es);
    let keys: Vec<&str> = r.cycles.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(keys, ["cetus", "vallis", "cambion", "duviri", "zariman"]);
    assert_eq!(r.cycles[0].state, "Día");
    assert!(["Cálido", "Frío"].contains(&r.cycles[1].state.as_str()), "Orb Vallis se calcula en la app");
    assert_eq!(r.cycles[2].state, "Fass");
    assert!(["Pena", "Miedo", "Alegría", "Ira", "Envidia"].contains(&r.cycles[3].state.as_str()), "Duviri se calcula en la app");
    assert_eq!(r.cycles[4].state, "Corpus");
    assert_eq!(r.cycles[0].expiry, Utc.with_ymd_and_hms(2026, 12, 20, 6, 39, 55).unwrap().timestamp_millis());
}

#[test]
fn resets_are_next_midnight_and_next_monday_utc() {
    let r = build(&ws(), &[], &nodes(), now(), Lang::Es);
    // 2026-12-20 es domingo
    assert_eq!(r.daily_reset, Utc.with_ymd_and_hms(2026, 12, 21, 0, 0, 0).unwrap().timestamp_millis());
    assert_eq!(r.weekly_reset, Utc.with_ymd_and_hms(2026, 12, 21, 0, 0, 0).unwrap().timestamp_millis());
    let monday = Utc.with_ymd_and_hms(2026, 12, 21, 3, 0, 0).unwrap();
    let r = build(&ws(), &[], &nodes(), monday, Lang::Es);
    assert_eq!(r.weekly_reset, Utc.with_ymd_and_hms(2026, 12, 28, 0, 0, 0).unwrap().timestamp_millis());
}

#[test]
fn baro_arrival() {
    let b = build(&ws(), &[], &nodes(), now(), Lang::Es).baro.unwrap();
    assert!(!b.active);
    assert_eq!(b.location, "Relé Kronia (Saturno)");
    assert_eq!(b.activation, Utc.with_ymd_and_hms(2026, 12, 25, 14, 0, 0).unwrap().timestamp_millis());
}

#[test]
fn steel_path_fissures_by_tier_without_storms() {
    let mut w = ws();
    w.fissures.push(serde_json::from_str(r#"{"expiry":"2026-12-20T07:10:00.000Z","node":"Ose (Europa)","missionType":"Survival","tier":"Lith","isHard":true}"#).unwrap());
    w.fissures.push(serde_json::from_str(r#"{"expiry":"2026-12-20T07:10:00.000Z","node":"Storm","missionType":"Skirmish","tier":"Lith","isHard":true,"isStorm":true}"#).unwrap());
    let f: Vec<_> = build(&w, &[], &nodes(), now(), Lang::Es).fissures.into_iter().filter(|f| f.steel).collect();
    assert_eq!(f.len(), 2);
    assert_eq!(f[0].tier, "Lith");
    assert_eq!(f[0].mission, "Supervivencia");
    assert_eq!(f[0].node, "Ose (Europa)");
    assert_eq!(f[1].tier, "Omnia");
    assert_eq!(f[1].mission, "Cascada del Vacío");
}

#[test]
fn arbitration_current_and_next_with_names() {
    let r = build(&ws(), &parse_arbys(ARBYS), &nodes(), now(), Lang::Es);
    let cur = r.arbitration.unwrap();
    assert_eq!(cur.node, "Ose (Europa)");
    assert_eq!(cur.mission, "Intercepción");
    assert_eq!(cur.faction, "Corpus");
    assert_eq!(cur.start, 1797746400 * 1000);
    assert_eq!(cur.end, 1797750000 * 1000);
    assert_eq!(r.next_arbitrations.len(), 3);
    assert_eq!(r.next_arbitrations[0].node, "Galatea (Neptuno)");
    assert_eq!(r.next_arbitrations[0].mission, "Captura");
    // nodo desconocido: se muestra la clave
    assert_eq!(r.next_arbitrations[2].node, "SolNode99999");
}

#[test]
fn missing_sections_do_not_break() {
    let empty: RawWorld = serde_json::from_str("{}").unwrap();
    let r = build(&empty, &[], &SolNodes::default(), now(), Lang::Es);
    let keys: Vec<&str> = r.cycles.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(keys, ["vallis", "duviri"], "los de horario fijo salen igual");
    assert!(r.baro.is_none());
    assert!(r.arbitration.is_none());
}

#[test]
fn names_are_translated_and_node_keys_resolved() {
    let mut w = ws();
    w.fissures[1].node = "TauNode104".into();
    w.void_trader.as_mut().unwrap().location = "Kronia Relay (Saturn)".into();
    let mut n = nodes();
    n.insert("TauNode104".into(), SolNode { value: "Void Cascade (Fornax)".into(), enemy: "Fornax Drowners".into(), mission: "Void Cascade".into() });
    n.insert("SolNode1".into(), SolNode { value: "Galatea (Neptune)".into(), enemy: "Corpus".into(), mission: "Mirror Defense".into() });
    let r = build(&w, &parse_arbys(ARBYS), &n, now(), Lang::Es);
    assert_eq!(r.fissures.iter().find(|f| f.steel).unwrap().node, "Fornax");
    assert_eq!(r.baro.unwrap().location, "Relé Kronia (Saturno)");
    assert_eq!(r.arbitration.unwrap().node, "Ose (Europa)");
    assert_eq!(r.next_arbitrations[0].node, "Galatea (Neptuno)");
    assert_eq!(r.next_arbitrations[0].mission, "Defensa espejo");
}

#[test]
fn english_keeps_original_names() {
    let r = build(&ws(), &parse_arbys(ARBYS), &nodes(), now(), Lang::En);
    assert_eq!(r.cycles[0].place, "Plains of Eidolon");
    assert_eq!(r.cycles[0].state, "Day");
    assert_eq!(r.cycles[3].state, "Joy");
    assert_eq!(r.baro.unwrap().location, "Kronia Relay (Saturn)");
    let cur = r.arbitration.unwrap();
    assert_eq!((cur.node.as_str(), cur.mission.as_str()), ("Ose (Europa)", "Interception"));
    assert_eq!(r.next_arbitrations[0].node, "Galatea (Neptune)");
}

#[test]
fn official_worldstate_fissures_are_parsed() {
    let json = r#"{"Time":1797786000,"ActiveMissions":[
        {"Node":"SolNode66","MissionType":"MT_INTEL","Modifier":"VoidT1","Hard":true,
         "Activation":{"$date":{"$numberLong":"1797780000000"}},"Expiry":{"$date":{"$numberLong":"1797790000000"}}},
        {"Node":"SolNode1","MissionType":"MT_SURVIVAL","Modifier":"VoidT5",
         "Activation":{"$date":{"$numberLong":"1797780000000"}},"Expiry":{"$date":{"$numberLong":"1797791000000"}}},
        {"Node":"SolNode2","MissionType":"MT_WEIRD_NEW","Modifier":"NotAFissure",
         "Expiry":{"$date":{"$numberLong":"1797791000000"}}}
    ],"VoidStorms":[{"Node":"CrewBattleNode1","ActiveMissionTier":"VoidT1"}]}"#;
    let f = wfm_core::world::parse_official_fissures(json).unwrap();
    assert_eq!(f.len(), 2);
    assert_eq!(f[0].node, "SolNode66");
    assert_eq!(f[0].mission_type, "Spy");
    assert_eq!(f[0].tier, "Lith");
    assert!(f[0].is_hard);
    assert_eq!(f[0].expiry.unwrap().timestamp_millis(), 1797790000000);
    assert_eq!(f[1].tier, "Requiem");
    assert_eq!(f[1].mission_type, "Survival");
    assert!(!f[1].is_hard);
    assert!(wfm_core::world::parse_official_fissures("not json").is_none());
}

#[test]
fn fissures_include_normal_and_steel_path_with_flag() {
    let mut w = ws();
    w.fissures.clear();
    w.fissures.push(serde_json::from_str(r#"{"expiry":"2026-12-20T07:10:00.000Z","node":"Ose (Europa)","missionType":"Survival","tier":"Lith","isHard":false}"#).unwrap());
    w.fissures.push(serde_json::from_str(r#"{"expiry":"2026-12-20T07:10:00.000Z","node":"Ose (Europa)","missionType":"Survival","tier":"Meso","isHard":true}"#).unwrap());
    let f = build(&w, &[], &nodes(), now(), Lang::En).fissures;
    assert_eq!(f.len(), 2);
    assert!(!f[0].steel);
    assert!(f[1].steel);
}

mod local_cycles {
    use chrono::{DateTime, Duration, Utc};
    use wfm_core::world::local_cycles;

    fn at(ms: i64) -> DateTime<Utc> {
        DateTime::<Utc>::from_timestamp_millis(ms).unwrap()
    }
    fn get<'a>(c: &'a [(&'static str, wfm_core::world::RawCycle)], k: &str) -> &'a wfm_core::world::RawCycle {
        &c.iter().find(|(key, _)| *key == k).unwrap().1
    }

    #[test]
    fn vallis_is_warm_for_400s_of_every_1600s() {
        let start = DateTime::parse_from_rfc3339("2026-02-04T19:46:48Z").unwrap().with_timezone(&Utc);
        let c = local_cycles(None, start + Duration::seconds(10));
        assert_eq!(get(&c, "vallis").state, "warm");
        assert_eq!(get(&c, "vallis").expiry.unwrap(), start + Duration::seconds(400));
        let c = local_cycles(None, start + Duration::seconds(500));
        assert_eq!(get(&c, "vallis").state, "cold");
        assert_eq!(get(&c, "vallis").expiry.unwrap(), start + Duration::seconds(1600));
    }

    #[test]
    fn duviri_moods_rotate_every_two_hours() {
        let base = 52_000 + 36_000_000 * 49_000; // inicio de un ciclo de 5 ánimos
        let c = local_cycles(None, at(base + 60_000));
        assert_eq!(get(&c, "duviri").state, "sorrow");
        assert_eq!(get(&c, "duviri").expiry.unwrap(), at(base + 7_200_000 - 52_000), "redondeado al minuto");
        let c = local_cycles(None, at(base + 7_300_000));
        assert_eq!(get(&c, "duviri").state, "fear");
    }

    #[test]
    fn cetus_and_cambion_follow_the_bounty_end() {
        let now = at(1_797_786_000_000);
        let c = local_cycles(Some(now + Duration::minutes(60)), now);
        assert_eq!(get(&c, "cetus").state, "day");
        assert_eq!(get(&c, "cetus").expiry.unwrap(), now + Duration::minutes(10));
        assert_eq!(get(&c, "cambion").state, "fass");
        let c = local_cycles(Some(now + Duration::minutes(30)), now);
        assert_eq!(get(&c, "cetus").state, "night");
        assert_eq!(get(&c, "cetus").expiry.unwrap(), now + Duration::minutes(30));
        assert_eq!(get(&c, "cambion").state, "vome");
    }

    #[test]
    fn zariman_alternates_corpus_and_grineer() {
        let epoch = 1_655_182_800_000i64;
        let end = at(epoch + 18_000_000 * 8000 + 5_000);
        let c = local_cycles(Some(end), end - Duration::minutes(20));
        assert_eq!(get(&c, "zariman").state, "corpus");
        let end2 = at(epoch + 18_000_000 * 8000 + 9_000_000 + 5_000);
        let c = local_cycles(Some(end2), end2 - Duration::minutes(20));
        assert_eq!(get(&c, "zariman").state, "grineer");
        assert!(local_cycles(None, end).iter().all(|(k, _)| *k != "zariman" && *k != "cetus"));
    }
}

#[test]
fn official_worldstate_gives_cetus_bounty_end() {
    let json = r#"{"ActiveMissions":[],"SyndicateMissions":[{"Tag":"ArbitersSyndicate","Expiry":{"$date":{"$numberLong":"1"}}},{"Tag":"CetusSyndicate","Expiry":{"$date":{"$numberLong":"1797790000000"}}}]}"#;
    assert_eq!(wfm_core::world::parse_cetus_bounty_end(json).unwrap().timestamp_millis(), 1797790000000);
    assert!(wfm_core::world::parse_cetus_bounty_end("{}").is_none());
}
