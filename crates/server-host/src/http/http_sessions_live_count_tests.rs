// codechi:test zit
use super::test_shared::test_shared;
use crate::daemon::session_for_peers;
use std::time::{Duration, Instant};

#[test]
fn live_count_excludes_sessions_idle_for_a_day_without_removing_them() {
    let shared = test_shared();
    let session = session_for_peers(None, shared.engine.clone(), None);
    let start = Instant::now();
    shared.sessions.open(session, start).unwrap();
    for (seconds, expected) in [(0, 1), (86_399, 1), (86_400, 0)] {
        let now = start + Duration::from_secs(seconds);
        assert_eq!(shared.sessions.live_count(now), expected, "{seconds}s");
    }
    assert_eq!(shared.sessions.live.lock().unwrap().len(), 1);
}
