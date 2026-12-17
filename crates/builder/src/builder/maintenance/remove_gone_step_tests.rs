// codechi:test rit
//! Tests of `remove_gone_step` on an idle service: its state folder is a temp folder with an empty registry, and
//! holds are put in its state by hand.

use super::super::builder_test_support::{idle_shared, repo};
use super::super::hold::Hold;
use super::super::hold_phase::HoldPhase;
use super::super::root_key::root_key;
use super::remove_gone_step::remove_gone_step;
use super::StepOutcome;
use ::repo_state::git::temp_dir;
use super::super::builder_test_support::default_key;

#[test]
fn a_held_root_whose_folder_is_gone_is_released_and_an_opening_hold_is_kept() {
    let (shared, _) = idle_shared("remove-gone-holds");
    // A cold build queued for a root with no index yet: its hold is still opening.
    let unbuilt = repo("remove-gone-unbuilt");
    let opening = root_key(&unbuilt);
    let parent = temp_dir("remove-gone-parent");
    let gone = root_key(&parent.join("removed-worktree"));
    {
        let mut state = shared.lock();
        state.holds.insert(default_key(&opening), Hold::opening(1));
        state.holds.insert(default_key(&gone), Hold { phase: HoldPhase::Held, ..Hold::opening(2) });
    }
    assert_eq!(
        remove_gone_step(&shared),
        StepOutcome::Done("tore down 0 gone roots, released 1 vanished held roots".into())
    );
    assert_eq!(shared.lock().holds.keys().cloned().collect::<Vec<_>>(), vec![default_key(&opening)]);
}
