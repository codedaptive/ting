// codechi:test zit
use super::initialize_http_session::initialize_http_session;
use super::test_shared::test_shared;
use std::time::Duration;

#[test]
fn live_count_excludes_sessions_idle_for_a_day_without_removing_them() {
    let shared = test_shared();
    initialize_http_session(&shared);
    let stamp = shared.transport().app.activity.lock().unwrap()[0].clone();
    let start = *stamp.upgrade().unwrap().lock().unwrap();
    for (seconds, expected) in [(0, 1), (86_399, 1), (86_400, 0), (0, 1)] {
        let now = start + Duration::from_secs(seconds);
        assert_eq!(shared.sessions.live_count(now), expected, "{seconds}s");
    }
}
