// codechi:test zit
use super::builder_test_support::idle_shared;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::hold_key::HoldKey;
use super::init_from_sibling::{check_catch_up, init_from_sibling};
use ::watch_sync::WatchSyncError;
use super::sibling_init::SiblingInit;

#[test]
fn copied_index_requires_a_live_completed_catch_up() {
    assert!(check_catch_up(None, "/copy").is_err());
    for (caught, closed, owed, ready) in [
        (false, false, false, false),
        (true, true, false, false),
        (true, false, true, false),
        (true, false, false, true),
    ] {
        let mut hold = Hold::opening(1);
        hold.phase = HoldPhase::Held;
        hold.caught_up = caught;
        hold.closed = closed;
        hold.catch_up_owed = owed;
        assert_eq!(check_catch_up(Some(&hold), "/copy").is_ok(), ready, "{caught} {closed} {owed}");
    }
    let mut failed = Hold::opening(2);
    failed.phase = HoldPhase::Failed("open refused".into());
    assert_eq!(check_catch_up(Some(&failed), "/copy"), Err(WatchSyncError::Failed("open refused".into())));
}

mod integration {
    use super::*;

    #[test]
    fn zit_no_source_keeps_the_claim_for_the_cold_build() {
        let (shared, recorded) = idle_shared("init-from-sibling-no-source");
        let root = &recorded.options.state_dir;
        let key = HoldKey::of(root, None);
        shared.lock().building.insert(key.clone());
        assert!(matches!(init_from_sibling(&shared, root, &key, 12), SiblingInit::NoSource));
        let state = shared.lock();
        assert!(state.building.contains(&key));
        assert!(state.progress_requests.is_empty());
        assert!(state.queue.state().waiting.is_empty());
    }
}
