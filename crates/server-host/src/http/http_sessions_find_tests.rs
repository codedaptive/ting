// codechi:test zit
use super::test_shared::test_shared;
use super::HttpSessions;
use crate::daemon::session_for_peers;
use std::time::{Duration, Instant};

mod integration {
    use super::*;

    #[test]
    fn find_refreshes_a_live_session_and_drops_one_idle_for_24_hours() {
        let shared = test_shared();
        let sessions = HttpSessions::default();
        let t0 = Instant::now();
        let id = sessions.open(session_for_peers(None, shared.engine.clone(), None), t0).unwrap();
        let hour = Duration::from_secs(60 * 60);
        // Each row is found or not at its time; a find refreshes the last use the next row is measured from.
        for (name, at, found) in [
            (id.as_str(), t0 + 23 * hour, true),
            (id.as_str(), t0 + 46 * hour, true),
            ("unknown", t0 + 46 * hour, false),
            (id.as_str(), t0 + 70 * hour, false),
            (id.as_str(), t0 + 70 * hour, false),
        ] {
            assert_eq!(sessions.find(name, at).is_some(), found, "{name} {at:?}");
        }
        assert!(sessions.live.lock().unwrap().is_empty());
    }
}
