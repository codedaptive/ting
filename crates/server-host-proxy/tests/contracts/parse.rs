use serde_json::json;
use server_host_proxy::daemon::{parse_client_hello_line, ClientPeers};

#[test]
fn a_line_without_the_marker_or_a_pid_is_not_a_hello() {
    for line in [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"}).to_string(),
        json!({"ccting_client": 2, "pid": 1}).to_string(),
        json!({"ccting_client": "1", "pid": 1}).to_string(),
        json!({"ccting_client": 1}).to_string(),
        json!({"ccting_client": 1, "pid": "1"}).to_string(),
        "{oops".to_string(),
        "[]".to_string(),
    ] {
        assert_eq!(parse_client_hello_line(&line), None, "{line}");
    }
}

#[test]
fn keeps_well_shaped_fields_and_drops_the_rest() {
    let line =
        json!({"ccting_client": 1, "pid": 5, "hostPid": "x", "launchDir": "rel", "focus": ["a", 3], "tools": 7});
    assert_eq!(
        parse_client_hello_line(&line.to_string()),
        Some(ClientPeers { pid: 5, host_pid: None, launch_dir: None, focus: None, tools: None, session: None, savings_line: false, control: false })
    );
    let many: Vec<String> = (0..65).map(|i| format!("d{i}")).collect();
    let line = json!({"ccting_client": 1, "pid": 5, "focus": many});
    assert_eq!(parse_client_hello_line(&line.to_string()).unwrap().focus, None);
    let line =
        json!({"ccting_client": 1, "pid": 5, "hostPid": 4, "launchDir": "/r", "focus": ["src"], "tools": "node"});
    assert_eq!(
        parse_client_hello_line(&line.to_string()),
        Some(ClientPeers {
            pid: 5,
            host_pid: Some(4),
            launch_dir: Some("/r".into()),
            focus: Some(vec!["src".into()]),
            tools: Some("node".into()),
            session: None,
            savings_line: false,
            control: false,
        })
    );
}

#[test]
fn only_numeric_control_one_without_a_launch_directory_marks_a_control_client() {
    for (extra, expected) in [
        (json!({"control": 1}), true),
        (json!({"control": 1, "launchDir": "/abs"}), false),
        (json!({"control": 1, "launchDir": "rel"}), false),
        (json!({"control": 1, "launchDir": null}), false),
        (json!({"control": 0}), false),
        (json!({"control": "1"}), false),
        (json!({}), false),
    ] {
        let mut line = json!({"ccting_client": 1, "pid": 5});
        line.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        assert_eq!(parse_client_hello_line(&line.to_string()).unwrap().control, expected, "{line}");
    }
}

#[test]
fn savings() {
    let parse = |session: serde_json::Value, switch: serde_json::Value| {
        let line = json!({"ccting_client":1, "pid":4, "session":session, "savingsLine":switch});
        let peers = parse_client_hello_line(&line.to_string()).unwrap();
        (peers.session, peers.savings_line)
    };
    assert_eq!(parse(json!("a"), json!(true)), (Some("a".into()), true));
    assert_eq!(parse(json!(2), json!(1)), (None, false));
}
