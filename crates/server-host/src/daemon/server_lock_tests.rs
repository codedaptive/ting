// codechi:test zut
use super::ServerLock;
use serde_json::json;

pub fn sample() -> ServerLock {
    ServerLock {
        pid: 42,
        version: "0.1.0".into(),
        socket_path: "/s/server.sock".into(),
        started_at: 1_700_000_000_000,
        state_dir: "/s".into(),
        state_id: "1:2".into(),
    }
}

#[test]
fn serialises_with_the_forks_keys_in_the_forks_order() {
    assert_eq!(
        serde_json::to_value(sample()).unwrap(),
        json!({"pid": 42, "version": "0.1.0", "socketPath": "/s/server.sock", "startedAt": 1_700_000_000_000u64, "stateDir": "/s", "stateId": "1:2"})
    );
    let keys: Vec<String> = serde_json::to_value(sample())
        .unwrap()
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    assert_eq!(
        keys,
        [
            "pid",
            "version",
            "socketPath",
            "startedAt",
            "stateDir",
            "stateId"
        ]
    );
}
