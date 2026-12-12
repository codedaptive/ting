// codechi:test zit
use super::{parse_client_hello_line, ClientHello};
use serde_json::json;
use std::path::PathBuf;

#[test]
fn serialises_with_the_forks_keys_and_parses_back_as_peers() {
    let hello = ClientHello {
        ccting_client: 1,
        pid: 11,
        host_pid: Some(10),
        launch_dir: Some("/r".into()),
        focus: vec!["src".into()],
        session: "team".into(),
        tokens_saved: "0".into(),
        tools: "".into(),
    };
    let line = serde_json::to_string(&hello).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&line).unwrap(),
        json!({"ccting_client": 1, "pid": 11, "hostPid": 10, "launchDir": "/r", "focus": ["src"], "tools": "", "session": "team", "tokensSaved": "0"})
    );
    let peers = parse_client_hello_line(&line).unwrap();
    assert_eq!((peers.pid, peers.host_pid), (11, Some(10)));
    assert_eq!(peers.launch_dir, Some(PathBuf::from("/r")));
    assert_eq!(peers.tools.as_deref(), Some(""));
    let none = ClientHello {
        launch_dir: None,
        host_pid: None,
        ..hello
    };
    let value = serde_json::to_value(&none).unwrap();
    assert!(value.get("launchDir").is_none());
    assert_eq!(value["hostPid"], json!(null));
}
