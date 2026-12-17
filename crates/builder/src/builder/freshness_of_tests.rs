// codechi:test zit
use super::freshness_of::freshness_of;
use super::hold::Hold;
use super::BuilderFreshness;

#[test]
fn a_hold_with_no_watcher_is_not_watching_and_has_nothing_pending() {
    assert_eq!(
        freshness_of("/r", &Hold::opening(1)),
        BuilderFreshness {
            root: "/r".into(),
            watching: false,
            degraded_reason: None,
            recovering: false,
            pending_files: vec![],
        }
    );
}
