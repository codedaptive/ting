// codechi:test zit
use std::path::PathBuf;
use std::sync::atomic::Ordering;

use super::builder_test_support::idle_shared;
use super::current_watch_paths_tests::WatchVcs;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::note_lineage_event::note_lineage_event;
use ::repo_state::VcsError;

#[test]
fn note_lineage_event_marks_a_live_hold_and_tracks_stale_paths() {
    for (case, generation, lineage, started, expected, moved, stale) in [
        ("same paths", 1, Ok(1), vec![PathBuf::from("repo/HEAD")], true, true, false),
        ("different paths", 1, Ok(2), vec![PathBuf::from("repo/HEAD")], true, true, true),
        ("paths error", 1, Err(VcsError::Unavailable), vec![PathBuf::from("repo/HEAD")], true, true, true),
        ("other generation", 2, Ok(2), vec![PathBuf::from("repo/HEAD")], false, false, false),
    ] {
        let (shared, _) = idle_shared(case);
        let key = HoldKey { root: "repo".into(), folder: None };
        let mut hold = Hold::opening(1);
        hold.owner = true;
        hold.head_moved.store(false, Ordering::SeqCst);
        hold.watch_stale = false;
        shared.lock().holds.insert(key.clone(), hold);

        assert_eq!(note_lineage_event(&shared, &key, generation, &started, &WatchVcs(lineage)), expected, "{case}");
        let state = shared.lock();
        let hold = state.holds.get(&key).unwrap();
        assert_eq!(hold.head_moved.load(Ordering::SeqCst), moved, "{case}");
        assert_eq!(hold.watch_stale, stale, "{case}");
    }
}
