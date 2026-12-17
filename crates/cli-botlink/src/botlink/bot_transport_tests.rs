// codechi:test zut
use super::BotTransport;
use serde_json::json;

#[test]
fn a_transport_sends_through_its_closure() {
    let mut transport = BotTransport {
        kind: "socket".into(),
        endpoint: None,
        build: Some("1.0.0".into()),
        send: Box::new(|frame, last| Ok(Some(json!({"frame": frame, "last": last})))),
    };
    assert_eq!(
        (transport.send)("x", true),
        Ok(Some(json!({"frame": "x", "last": true})))
    );
    assert_eq!(transport.kind, "socket");
}
