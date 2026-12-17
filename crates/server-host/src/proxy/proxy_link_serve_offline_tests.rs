// codechi:test zit
use super::test_out::{local_session, SharedOut};
use super::ProxyLink;
use serde_json::{json, Value};

const WHY: &str = "cannot reach or start the Ting server: test.";

#[test]
fn gives_every_request_but_initialize_the_reason_and_ignores_the_rest() {
    // (line sent, reply expected: None for no reply)
    let rows: [(String, Option<Value>); 6] = [
        (
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "explore"}})
                .to_string(),
            Some(json!({"jsonrpc": "2.0", "id": 1, "error": {"code": -32603, "message": WHY}})),
        ),
        (
            json!({"jsonrpc": "2.0", "id": 2, "method": "ccting/releaseProject"}).to_string(),
            Some(json!({"jsonrpc": "2.0", "id": 2, "error": {"code": -32603, "message": WHY}})),
        ),
        (
            json!({"jsonrpc": "2.0", "id": 4, "method": "initialize"}).to_string(),
            None,
        ),
        (
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
            None,
        ),
        (json!({"jsonrpc": "2.0", "id": 5}).to_string(), None),
        ("{oops".to_string(), None),
    ];
    for (line, expected) in rows {
        let out = SharedOut::default();
        let link = ProxyLink::new(local_session(), Box::new(out.clone()));
        link.state.lock().unwrap().why = WHY.to_string();
        link.serve_offline(&line);
        let got: Vec<Value> = out
            .lines()
            .iter()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(got, expected.into_iter().collect::<Vec<_>>(), "{line}");
    }
}
