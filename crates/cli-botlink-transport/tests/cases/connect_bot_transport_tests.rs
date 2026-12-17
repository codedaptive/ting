use cli_botlink_transport::connect_bot_transport;
use crate::test_daemon::start;
use ::cli_support_server::ServeEnv;
use ::shared::test_support::TempDir;
use serde_json::{json, Value};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn list_frame() -> String {
    json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}).to_string()
}

fn names(reply: &Value) -> Vec<&str> {
    reply["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect()
}

#[test]
fn the_state_dirs_server_is_found_and_its_session_takes_this_processs_allowlist() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let tmp = TempDir::new("bot-connect-state");
    let daemon = start(&tmp.path, VERSION);
    let env = ServeEnv {
        state_dir: Some(tmp.path.display().to_string()),
        tools: Some("node".into()),
        ..ServeEnv::default()
    };
    let mut transport = connect_bot_transport(None, &env, &tmp.path).unwrap();
    assert_eq!(transport.kind, "socket");
    assert_eq!(transport.build.as_deref(), Some(VERSION));
    let socket = daemon.socket_path.display().to_string();
    assert_eq!(transport.endpoint.as_deref(), Some(socket.as_str()));
    let reply = (transport.send)(&list_frame(), true).unwrap().unwrap();
    assert_eq!(names(&reply), vec!["node"]);
    daemon.stop();
}

#[test]
fn a_named_socket_is_used_without_the_state_dir() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let tmp = TempDir::new("bot-connect-socket");
    let daemon = start(&tmp.path, VERSION);
    let env = ServeEnv {
        state_dir: Some("relative/never/used".into()),
        ..ServeEnv::default()
    };
    let mut transport = connect_bot_transport(Some(&daemon.socket_path), &env, &tmp.path).unwrap();
    let reply = (transport.send)(&list_frame(), true).unwrap().unwrap();
    assert_eq!(names(&reply), vec!["explore"]);
    daemon.stop();
}

#[test]
fn a_silent_socket_another_version_or_a_bad_state_dir_is_a_failure() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let tmp = TempDir::new("bot-connect-fail");
    let env = ServeEnv::default();
    let nothing = tmp.path.join("nothing.sock");
    let err = connect_bot_transport(Some(&nothing), &env, &tmp.path)
        .err()
        .unwrap();
    assert!(err.starts_with("no Ting server answered on"), "{err}");

    let daemon = start(&tmp.path, "0.0.0-other");
    let err = connect_bot_transport(Some(&daemon.socket_path), &env, &tmp.path)
        .err()
        .unwrap();
    assert!(err.contains("runs version 0.0.0-other"), "{err}");
    daemon.stop();

    let relative = ServeEnv {
        state_dir: Some("relative/state".into()),
        ..ServeEnv::default()
    };
    let err = connect_bot_transport(None, &relative, &tmp.path)
        .err()
        .unwrap();
    assert!(
        err.starts_with("CCTING_STATE_DIR must be an absolute path"),
        "{err}"
    );
}
