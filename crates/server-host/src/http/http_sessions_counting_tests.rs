use super::test_shared::test_shared;
use super::HttpSessions;
use crate::daemon::session_for_peers;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

mod integration {
    use super::*;

    #[test]
    fn opening_and_ending_a_session_each_count_as_activity() {
        let activity = Arc::new(AtomicU64::new(0));
        let sessions = HttpSessions::counting(activity.clone());
        let session = session_for_peers(None, test_shared().engine.clone(), None);
        let now = Instant::now();
        let id = sessions.open(session, now).unwrap();
        assert_eq!(activity.load(Ordering::SeqCst), 1);
        assert!(sessions.end(&id, now));
        assert_eq!(activity.load(Ordering::SeqCst), 2);
    }
}
