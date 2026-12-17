// codechi:test zit
use super::test_out::{local_session, SharedOut};
use super::{LinkStatus, ProxyLink};
use serde_json::{json, Value};

fn call(id: u64) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": "x"}}).to_string()
}

fn error(id: u64, why: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32603, "message": why}})
}

#[test]
fn answers_what_waited_with_the_reason_and_a_second_failure_only_changes_the_reason() {
    let out = SharedOut::default();
    let link = ProxyLink::new(local_session(), Box::new(out.clone()));
    link.route(call(1));
    link.state.lock().unwrap().inflight.push((json!(2), call(2)));
    link.fail("first reason.");
    assert!(matches!(
        link.state.lock().unwrap().status,
        LinkStatus::Failed
    ));
    assert_eq!(out.wait_lines(2).len(), 2);
    link.fail("second reason.");
    link.route(call(3));
    link.close();
    let got: Vec<Value> = out
        .lines()
        .iter()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(
        got,
        [
            error(1, "first reason."),
            error(2, "first reason."),
            error(3, "second reason.")
        ]
    );
}
