// codechi:test rit
use std::time::{Duration, Instant};

use super::builder_test_support::{idle_shared, repo, OtherProcess};
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::poll_tick::poll_tick;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::host_lock::writer::WRITER_LOCK_FILE;
use crate::JobKind;
use super::builder_test_support::default_key;

#[test]
fn a_state_is_pushed_once_until_it_changes_with_its_holds_folder_and_an_opening_hold_not_at_all() {
    let (shared, _) = idle_shared("poll-tick-push");
    let alt = HoldKey { root: "/held".into(), folder: Some("cg-alt".into()) };
    for (generation, key) in [(1, default_key("/held")), (3, alt)] {
        shared.lock().holds.insert(key, Hold { phase: HoldPhase::Held, ..Hold::opening(generation) });
    }
    shared.lock().holds.insert(default_key("/opening"), Hold::opening(2));
    let first = poll_tick(&shared, Instant::now());
    let mut pushed: Vec<_> = first.iter().map(|(s, folder)| (s.root.as_str(), folder.as_deref())).collect();
    pushed.sort();
    assert_eq!(pushed, [("/held", None), ("/held", Some("cg-alt"))]);
    assert!(poll_tick(&shared, Instant::now()).is_empty(), "no duplicate push");
    assert!(poll_tick(&shared, Instant::now()).is_empty());
    shared.lock().holds.get_mut(&default_key("/held")).unwrap().last_pushed.as_mut().unwrap().watching = true;
    let default = first.into_iter().filter(|(_, folder)| folder.is_none()).collect::<Vec<_>>();
    assert_eq!(poll_tick(&shared, Instant::now()), default, "a changed state goes out again, for its hold alone");
}

mod integration {
    use super::*;

    // Fork holder.ts:395-409.
    #[test]
    fn rit_a_foreign_retry_of_a_root_another_process_rebuilds_is_postponed_without_an_open_job() {
        let root = repo("rebuilt-poll-repo");
        let other = OtherProcess::start();
        let (shared, _) = idle_shared("rebuilt-poll");
        other.holds(&root, REBUILD_LOCK_FILE);
        let key = root.to_string_lossy().into_owned();
        let start = Instant::now();
        let mut hold = Hold::opening(1);
        hold.phase = HoldPhase::Foreign { next_try: start };
        hold.caught_up = true;
        shared.lock().holds.insert(default_key(&key), hold);
        let later = start + Duration::from_secs(5);
        poll_tick(&shared, later);
        let state = shared.lock();
        assert_eq!(state.holds[&default_key(&key)].phase, HoldPhase::Foreign { next_try: later + shared.options.timing.own_retry });
        assert!(state.holds[&default_key(&key)].caught_up);
        assert!(state.queue.state().waiting.is_empty(), "no open is queued");
    }

    #[test]
    fn rit_a_foreign_hold_is_retried_after_own_retry_and_reopened_once_its_owner_is_gone() {
        let root = repo("poll-tick-foreign-repo");
        let (shared, _) = idle_shared("poll-tick-foreign");
        let key = root.to_string_lossy().into_owned();
        let mut other = OtherProcess::start();
        other.holds(&root, WRITER_LOCK_FILE);
        let start = Instant::now();
        let mut hold = Hold::opening(1);
        hold.phase = HoldPhase::Foreign { next_try: start + Duration::from_secs(5) };
        shared.lock().holds.insert(default_key(&key), hold);

        poll_tick(&shared, start);
        assert_eq!(shared.lock().holds[&default_key(&key)].phase, HoldPhase::Foreign { next_try: start + Duration::from_secs(5) }, "not yet");
        let later = start + Duration::from_secs(5);
        poll_tick(&shared, later);
        assert_eq!(
            shared.lock().holds[&default_key(&key)].phase,
            HoldPhase::Foreign { next_try: later + shared.options.timing.own_retry },
            "the owner lives: tried again later, and no job queued"
        );
        assert!(shared.lock().queue.state().waiting.is_empty());

        other.0.kill().unwrap();
        other.0.wait().unwrap();
        poll_tick(&shared, later + Duration::from_secs(1));
        let state = shared.lock();
        assert_eq!(state.holds[&default_key(&key)].phase, HoldPhase::Opening);
        assert_eq!(state.queue.state().waiting.iter().map(|job| job.kind).collect::<Vec<_>>(), [JobKind::Open]);
    }
}
