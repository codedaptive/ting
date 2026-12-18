// codechi:test zut
use super::maintenance_blocked::maintenance_blocked;
use super::queue_test_support::job;
use super::{JobKind::*, QueuedJob, MAINTENANCE_ROOT};

#[test]
fn maintenance_respects_ready_steps_across_builders_and_windows() {
    let cleanup = job("cleanup", MaintainCleanUp, MAINTENANCE_ROOT);
    let wal = job("wal", MaintainTruncateWal, "/a");
    let pins = job("pins", MaintainPins, MAINTENANCE_ROOT);
    let retry = QueuedJob { not_before_ms: 10, ..cleanup.clone() };
    for (case, waiting, running, now, blocked) in [
        ("earlier window running", vec![&wal], vec![&pins], 0, true),
        ("cleanup waiting", vec![&cleanup, &wal], vec![], 0, true),
        ("cleanup in backoff", vec![&retry, &wal], vec![], 9, false),
        ("cleanup ready", vec![&retry, &wal], vec![], 10, true),
    ] {
        let waiting: Vec<_> = waiting.into_iter().cloned().collect();
        let running: Vec<_> = running.into_iter().cloned().collect();
        assert_eq!(maintenance_blocked(waiting.len() - 1, &waiting, &running, now), blocked, "{case}");
    }
}
