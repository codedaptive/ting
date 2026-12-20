// codechi:test rit
use super::{BuilderReply, BuilderToServer, EnsureOutcome};

#[test]
fn replies_have_the_forks_two_shapes() {
    let ok = BuilderToServer::Reply(BuilderReply {
        id: 7,
        ok: true,
        result: Some(serde_json::to_value(EnsureOutcome::Ready { root: "/p".into() }).unwrap()),
        error: None,
        error_name: None,
    });
    assert_eq!(ok.to_line(), "{\"id\":7,\"ok\":true,\"result\":{\"kind\":\"ready\",\"root\":\"/p\"}}\n");
    let failed = BuilderToServer::Reply(BuilderReply {
        id: 8,
        ok: false,
        result: None,
        error: Some("held\nby another".into()),
        error_name: Some("LockUnavailableError".into()),
    });
    let line = failed.to_line();
    assert_eq!(line, "{\"id\":8,\"ok\":false,\"error\":\"held\\nby another\",\"errorName\":\"LockUnavailableError\"}\n");
    assert_eq!(line.matches('\n').count(), 1, "one line");
}
