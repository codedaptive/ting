// codechi:test zit
use super::test_shared::test_shared;
use super::HttpSessions;
use crate::daemon::session_for_peers;
use std::time::{Duration, Instant};

mod integration {
    use super::*;

    #[test]
    fn open_issues_an_id_drops_idle_sessions_and_keeps_at_most_1024() {
        let shared = test_shared();
        let session = || session_for_peers(None, shared.engine.clone(), None);
        let t0 = Instant::now();
        let sessions = HttpSessions::default();
        let idle = sessions.open(session(), t0).unwrap();
        assert_eq!(idle.len(), 32);
        // 24 hours later the session opened at t0 (`idle`) has gone idle and is dropped by the next open.
        let day = t0 + Duration::from_secs(24 * 60 * 60);
        let first = sessions.open(session(), day).unwrap();
        assert_ne!(first, idle);
        assert_eq!(sessions.live.lock().unwrap().len(), 1);
        let ids: Vec<String> = (1..1024u64)
            .map(|n| sessions.open(session(), day + Duration::from_millis(n)).unwrap())
            .collect();
        assert_eq!(sessions.live.lock().unwrap().len(), 1024);
        // Using the first makes the second the least recently used, so the 1025th open drops the second.
        assert!(sessions.find(&first, day + Duration::from_secs(10)).is_some());
        let last = sessions.open(session(), day + Duration::from_secs(11)).unwrap();
        let live = sessions.live.lock().unwrap();
        assert_eq!(live.len(), 1024);
        for (id, expected) in [(&first, true), (&ids[0], false), (&ids[1], true), (&last, true)] {
            assert_eq!(live.contains_key(id), expected, "{id}");
        }
    }
}
