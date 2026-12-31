// codechi:test zit
use std::path::PathBuf;
use std::sync::atomic::Ordering;

use super::builder_test_support::idle_shared;
use super::current_watch_paths_tests::WatchVcs;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::lineage_event::LineageEvent;
use super::note_lineage_event::note_lineage_event;
use ::repo_state::VcsError;

#[test]
fn note_lineage_event_marks_a_live_hold_and_reports_paths() {
    for (case, generation, hold_arm, lineage, expected, moved) in [
        ("same paths", 1, 0, Ok(1), Some(LineageEvent::Same), true),
        ("different paths", 1, 0, Ok(2), Some(LineageEvent::Moved(vec![PathBuf::from("repo/HEAD"), PathBuf::from("repo/main")])), true),
        ("paths error", 1, 0, Err(VcsError::Unavailable), Some(LineageEvent::Unreadable), true),
        ("other generation", 2, 0, Ok(2), None, false),
        ("other arm", 1, 1, Ok(2), None, false),
    ] {
        let (shared, _) = idle_shared(case);
        let key = HoldKey { root: "repo".into(), folder: None };
        let mut hold = Hold::opening(1);
        hold.owner = true;
        hold.lineage_arm = hold_arm;
        hold.head_moved.store(false, Ordering::SeqCst);
        shared.lock().holds.insert(key.clone(), hold);

        assert_eq!(note_lineage_event(&shared, &key, generation, 0, &[PathBuf::from("repo/HEAD")], &WatchVcs(lineage)), expected, "{case}");
        let state = shared.lock();
        let hold = state.holds.get(&key).unwrap();
        assert_eq!(hold.head_moved.load(Ordering::SeqCst), moved, "{case}");
    }
}
