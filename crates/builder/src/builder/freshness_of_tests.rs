// codechi:test zut
use super::freshness_of::freshness_of;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::BuilderFreshness;

#[test]
fn a_foreign_hold_can_be_caught_up_without_a_watcher() {
    let mut hold = Hold::opening(1);
    hold.phase = HoldPhase::Foreign { next_try: std::time::Instant::now() };
    hold.caught_up = true;
    let freshness = freshness_of("/r", &hold);
    assert!(!freshness.watching);
    assert!(freshness.pending_files.is_empty());
    assert!(freshness.caught_up);
}

#[test]
fn a_hold_with_no_watcher_is_not_watching_and_has_nothing_pending() {
    assert_eq!(
        freshness_of("/r", &Hold::opening(1)),
        BuilderFreshness {
            root: "/r".into(),
            watching: false,
            caught_up: false,
            degraded_reason: None,
            recovering: false,
            pending_files: vec![],
        }
    );
}

#[test]
fn freshness_requires_a_completed_catch_up_with_none_owed() {
    for (case, caught_up, owed, expected) in [
        ("queued", false, false, false),
        ("owed", false, true, false),
        ("completed but owed", true, true, false),
        ("ok", true, false, true),
    ] {
        let mut hold = Hold::opening(1);
        hold.caught_up = caught_up;
        hold.catch_up_owed = owed;
        assert_eq!(freshness_of("/r", &hold).caught_up, expected, "{case}");
    }
}
