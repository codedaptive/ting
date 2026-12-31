// codechi:test rit
use super::super::builder_test_support::{default_key, idle_shared, repo, LIMIT};
use super::super::hold::Hold;
use super::super::hold_phase::HoldPhase;
use super::super::root_key::root_key;
use super::remove_gone_step::remove_gone_step;
use super::StepOutcome;
use ::repo_state::git::temp_dir;

#[test]
fn remove_gone_waits_for_a_release_already_in_progress() {
    let (shared, _) = idle_shared("remove-gone-closing");
    let parent = temp_dir("remove-gone-closing-parent");
    let mut state = shared.lock();
    for name in ["one", "two"] {
        let key = default_key(root_key(&parent.join(name)));
        state.holds.insert(key, Hold { phase: HoldPhase::Held, ..Hold::opening(1) });
    }
    let closing = state.holds.keys().nth(1).unwrap().clone();
    state.holds.get_mut(&closing).unwrap().closed = true;
    drop(state);

    std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut state = shared.lock();
            let timeout = state.with_unlocked(|guard| {
                shared.changed.wait_timeout_while(guard, LIMIT, |state| state.holds.len() == 2).unwrap()
            });
            state.holds.remove(&closing);
            shared.notify();
            assert!(!timeout.timed_out());
        });
        assert_eq!(
            remove_gone_step(&shared),
            StepOutcome::Done("tore down 0 gone roots, released 2 vanished held roots".into())
        );
        assert!(shared.lock().holds.is_empty());
    });
}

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
