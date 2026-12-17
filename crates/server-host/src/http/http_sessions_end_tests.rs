// codechi:test zit
use super::test_shared::test_shared;
use super::HttpSessions;
use crate::daemon::session_for_peers;
use std::time::{Duration, Instant};

mod integration {
    use super::*;

    #[test]
    fn end_answers_true_once_for_a_live_session_and_false_for_unknown_or_idle() {
        let shared = test_shared();
        let session = || session_for_peers(None, shared.engine.clone(), None);
        let t0 = Instant::now();
        let sessions = HttpSessions::default();
        let live = sessions.open(session(), t0).unwrap();
        // A session ends once; an unknown id was never live.
        assert!(sessions.end(&live, t0 + Duration::from_secs(1)));
        assert!(!sessions.end(&live, t0 + Duration::from_secs(2)));
        assert!(!sessions.end("unknown", t0));
        // 24 hours unused, a session opened at t0 is no longer live: false, and it is gone.
        assert!(!sessions.end(
            &sessions.open(session(), t0).unwrap(),
            t0 + Duration::from_secs(24 * 60 * 60)
        ));
        assert!(sessions.live.lock().unwrap().is_empty());
    }
}
