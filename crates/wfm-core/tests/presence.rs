use wfm_core::presence::*;

const MIN: i64 = 60_000;

#[test]
fn auto_follows_the_game() {
    let p = Presence::default();
    assert_eq!(p.effective(0, false), Status::Online);
    assert_eq!(p.effective(0, true), Status::Ingame);
}

#[test]
fn manual_choice_wins_until_restart() {
    let mut p = Presence::default();
    p.set_manual(Status::Invisible, Keep::Session, 0);
    assert_eq!(p.effective(10 * MIN, true), Status::Invisible);
    assert!(p.saved().is_none(), "sin 'mantener' no se guarda");
}

#[test]
fn keep_for_minutes_persists_and_expires_back_to_auto() {
    let mut p = Presence::default();
    p.set_manual(Status::Invisible, Keep::Minutes(30), 0);
    let saved = p.saved().cloned().unwrap();
    // Se reabre la app: arranca con lo guardado.
    let reopened = Presence::from_saved(Some(saved), 10 * MIN);
    assert_eq!(reopened.effective(10 * MIN, false), Status::Invisible);
    // Al vencer vuelve a lo automático.
    assert_eq!(reopened.effective(31 * MIN, true), Status::Ingame);
    assert!(Presence::from_saved(reopened.saved().cloned(), 31 * MIN).saved().is_none());
}

#[test]
fn keep_forever_never_expires() {
    let mut p = Presence::default();
    p.set_manual(Status::Online, Keep::Forever, 0);
    let reopened = Presence::from_saved(p.saved().cloned(), 9_999 * MIN);
    assert_eq!(reopened.effective(9_999 * MIN, true), Status::Online);
}

#[test]
fn back_to_auto_clears_everything() {
    let mut p = Presence::default();
    p.set_manual(Status::Invisible, Keep::Forever, 0);
    p.set_auto();
    assert_eq!(p.effective(0, true), Status::Ingame);
    assert!(p.saved().is_none());
}

#[test]
fn game_process_names_match_case_insensitively() {
    assert!(is_game_process("Warframe.x64.exe"));
    assert!(is_game_process("warframe.exe"));
    assert!(!is_game_process("WarframeLauncher.exe"));
    assert!(!is_game_process("Hexframe.exe"));
}
