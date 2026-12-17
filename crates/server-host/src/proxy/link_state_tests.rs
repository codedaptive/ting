// codechi:test zut
use super::{LinkState, LinkStatus};
use serde_json::json;

#[test]
fn the_state_holds_what_waits_for_the_server() {
    let state = LinkState {
        init_line: None,
        offline: std::sync::mpsc::channel().0,
        why: String::new(),
        closed: false,
        status: LinkStatus::Failed,
        pending: vec!["a".into()],
        init_id: Some(json!(0)),
        inflight: vec![(json!(1), "b".into())],
    };
    assert!(matches!(state.status, LinkStatus::Failed));
    assert_eq!((state.pending.len(), state.inflight.len()), (1, 1));
}
