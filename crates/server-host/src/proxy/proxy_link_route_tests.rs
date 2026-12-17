// codechi:test zit
use super::test_out::{local_session, SharedOut};
use super::{LinkStatus, ProxyLink};
use serde_json::json;

#[test]
fn keeps_lines_while_connecting_and_answers_them_offline_once_failed() {
    let out = SharedOut::default();
    let link = ProxyLink::new(local_session(), Box::new(out.clone()));
    let call = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call"}).to_string();
    link.route(call.clone());
    assert_eq!(link.state.lock().unwrap().pending, [call.clone()]);
    assert!(out.lines().is_empty());
    let mut state = link.state.lock().unwrap();
    state.status = LinkStatus::Failed;
    state.why = "no server: test.".to_string();
    drop(state);
    link.route(call);
    assert_eq!(
        out.wait_lines(1),
        ["{\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{\"code\":-32603,\"message\":\"no server: test.\"}}"]
    );
}
