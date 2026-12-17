// codechi:test zit
use super::answer_mcp_delete;
use super::test_shared::{request, test_shared};
use crate::daemon::session_for_peers;
use std::time::Instant;

mod integration {
    use super::*;

    #[test]
    fn delete_ends_a_live_session_once() {
        let shared = test_shared();
        let id = shared
            .sessions
            .open(session_for_peers(None, shared.engine.clone(), None), Instant::now())
            .unwrap();
        for (session, status) in [(None, 400), (Some("unknown"), 404), (Some(id.as_str()), 200), (Some(id.as_str()), 404)] {
            let headers: Vec<_> = session.map(|s| ("Mcp-Session-Id", s)).into_iter().collect();
            let response = answer_mcp_delete(&request("DELETE", "/mcp", &headers, ""), &shared);
            assert_eq!(response.status, status, "{session:?}");
            assert!(response.body.is_empty());
        }
    }
}
