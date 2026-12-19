// codechi:test zut
use super::QueuePlace::*;

#[test]
fn queue_place_distinguishes_the_head_from_running_and_idle() {
    let head = Queued { jobs_ahead: 0, cold_builds_ahead: 0 };
    for other in [Running, NotQueued, Queued { jobs_ahead: 1, cold_builds_ahead: 0 }] {
        assert_ne!(head, other);
    }
}
