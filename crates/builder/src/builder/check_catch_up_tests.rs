// codechi:test zut
use super::check_catch_up::check_catch_up;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use ::watch_sync::WatchSyncError;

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
