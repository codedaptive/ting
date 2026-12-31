// codechi:test rit
use super::builder_test_support::idle_shared;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::queue_owed_catch_up::queue_owed_catch_up;
use crate::JobKind;
use super::builder_test_support::default_key;

#[test]
fn an_owed_catch_up_is_queued_once_only_for_an_open_owned_held_hold_of_a_running_service() {
    // (case, owed, closed, owner, stopping, catch-ups queued, still owed)
    let rows = [
        ("owed, held, owner", true, false, true, false, 1, false),
        ("not owed", false, false, true, false, 0, false),
        ("closed", true, true, true, false, 0, true),
        ("not owner", true, false, false, false, 0, true),
        ("stopping", true, false, true, true, 0, true),
    ];
    for (case, owed, closed, owner, stopping, queued, still_owed) in rows {
        let (shared, _) = idle_shared("queue-owed-catch-up");
        let mut state = shared.lock();
        let hold = Hold { phase: HoldPhase::Held, owner, closed, catch_up_owed: owed, ..Hold::opening(1) };
        state.holds.insert(default_key("/r"), hold);
        state.stopping = stopping;
        assert_eq!(queue_owed_catch_up(&mut state, &default_key("/r")), None, "{case}");
        let waiting = state.queue.state().waiting;
        let catch_ups = waiting.iter().filter(|job| job.kind == JobKind::CatchUp && job.root == "/r").count();
        assert_eq!((catch_ups, waiting.len()), (queued, queued), "{case}");
        assert_eq!(state.holds[&default_key("/r")].catch_up_owed, still_owed, "{case}");
        assert_eq!(queue_owed_catch_up(&mut state, &default_key("/r")), None, "{case}: second call");
        assert_eq!(state.queue.state().waiting.len(), queued, "{case}: a cleared debt queues nothing more");
    }
}
