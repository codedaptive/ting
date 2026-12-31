// codechi:test zit
use super::{parse_client_hello_line, ClientPeers};
use serde_json::json;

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
fn zut_keeps_well_shaped_fields_and_drops_the_rest() {
    let line = json!({"ccting_client": 1, "pid": 5, "hostPid": "x", "launchDir": "rel", "focus": ["a", 3], "tools": 7, "session": false, "tokensSaved": 1});
    assert_eq!(
        parse_client_hello_line(&line.to_string()),
        Some(ClientPeers {
            pid: 5,
            host_pid: None,
            launch_dir: None,
            focus: None,
            tools: None,
            session: None,
            tokens_saved: None,
            control: false,
        })
    );
    let many: Vec<String> = (0..65).map(|i| format!("d{i}")).collect();
    let line = json!({"ccting_client": 1, "pid": 5, "focus": many});
    assert_eq!(
        parse_client_hello_line(&line.to_string()).unwrap().focus,
        None
    );
    let line = json!({"ccting_client": 1, "pid": 5, "hostPid": 4, "launchDir": "/r", "focus": ["src"], "tools": "node", "session": "abc", "tokensSaved": "1"});
    assert_eq!(
        parse_client_hello_line(&line.to_string()),
        Some(ClientPeers {
            pid: 5,
            host_pid: Some(4),
            launch_dir: Some("/r".into()),
            focus: Some(vec!["src".into()]),
            tools: Some("node".into()),
            session: Some("abc".into()),
            tokens_saved: Some("1".into()),
            control: false,
        })
    );
}

#[test]
fn zut_control_one_without_launch_dir_is_control() {
    let line = json!({"ccting_client": 1, "pid": 5, "control": 1});
    assert!(parse_client_hello_line(&line.to_string()).unwrap().control);
}

#[test]
fn zut_control_one_with_any_launch_dir_key_is_not_control() {
    for launch_dir in ["/abs", "rel"] {
        let line = json!({"ccting_client": 1, "pid": 5, "control": 1, "launchDir": launch_dir});
        assert!(!parse_client_hello_line(&line.to_string()).unwrap().control, "{line}");
    }
}

#[test]
fn zut_control_absent_or_not_number_one_is_not_control() {
    for line in [
        json!({"ccting_client": 1, "pid": 5, "control": 0}),
        json!({"ccting_client": 1, "pid": 5, "control": "1"}),
        json!({"ccting_client": 1, "pid": 5}),
    ] {
        assert!(!parse_client_hello_line(&line.to_string()).unwrap().control, "{line}");
    }
}

#[test]
fn the_marker_may_be_written_as_a_float() {
    let line = json!({"ccting_client": 1.0, "pid": 5});
    assert_eq!(parse_client_hello_line(&line.to_string()).unwrap().pid, 5);
}
