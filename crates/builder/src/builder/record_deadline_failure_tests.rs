// codechi:test zit
use super::builder_test_support::{default_key, idle_shared};
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::record_deadline_failure::record_deadline_failure;
use crate::{JobKind, QueuedJob};

const STOP: &str = "open job stopped at its deadline of 100 ms (CCTING_CATCH_UP_DEADLINE_MS); the next sync finishes its work";
const NOTE: &str =
    "Could not hold /r: open job stopped at its deadline of 100 ms (CCTING_CATCH_UP_DEADLINE_MS); the next sync finishes its work";

#[test]
fn a_deadline_stop_records_the_layer_failure_and_fails_a_lone_open() {
    for (case, kind, reopen, failure, owed, phase, note) in [
        ("lone open", JobKind::Open, false, Some(STOP), false, HoldPhase::Failed(STOP.into()), Some(NOTE)),
        ("re-open waits", JobKind::Open, true, Some(STOP), true, HoldPhase::Opening, None),
        ("seed", JobKind::Seed, false, Some(STOP), false, HoldPhase::Opening, None),
        ("cold build", JobKind::ColdBuild, false, Some(STOP), false, HoldPhase::Opening, None),
        ("catch-up", JobKind::CatchUp, false, None, true, HoldPhase::Opening, None),
    ] {
        let (shared, _) = idle_shared("record-deadline-failure");
        let mut state = shared.lock();
        let key = default_key("/r");
        state.holds.insert(key.clone(), Hold::opening(1));
        state.layer_builds_owed.insert(key.clone());
        if reopen {
            state.queue.enqueue(JobKind::Open, "/r", None, &[]).unwrap();
        }
        let job = QueuedJob {
            id: "stopped".into(),
            kind,
            root: "/r".into(),
            folder: None,
            paths: vec![],
            also_roots: vec![],
            attempt: 0,
            not_before_ms: 0,
        };
        assert_eq!(record_deadline_failure(&mut state, &job, STOP).as_deref(), note, "{case}");
        assert_eq!(state.layer_failures.get(&key).map(String::as_str), failure, "{case}");
        assert_eq!(state.layer_builds_owed.contains(&key), owed, "{case}");
        assert_eq!(state.holds[&key].phase, phase, "{case}");
    }
}
