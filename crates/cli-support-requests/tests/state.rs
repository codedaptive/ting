use cli_support_requests::{ask_server_command, ask_server_tool};
use tool_protocol::CliCommandRequest;
use server_host_exchange::ControlFailure;
use std::path::Path;

/// Both control paths must stop before server discovery when the state directory is relative.
#[test]
fn a_bad_state_directory_is_reported_to_the_caller() {
    let env = |key: &str| (key == "CCTING_STATE_DIR").then(|| "relative".to_string());
    let request = CliCommandRequest {
        command: "status".into(),
        args: Vec::new(),
        launch_dir: "/".into(),
        start: "/".into(),
        start_is_root: false,
        folder: None,
        glyphs: serde_json::Value::Null,
        env: Default::default(),
        stdin: None,
    };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let command = ask_server_command(&cli_request_fake::NO_CONTACT, &env, &request, &mut out, &mut err);
    let tool = ask_server_tool(&cli_request_fake::NO_CONTACT, &env, "explore", Default::default(), Path::new("/"), &mut err);
    for failure in [command.err(), tool.err()] {
        let Some(ControlFailure::Failed(message)) = failure else { panic!("expected a state directory refusal") };
        assert!(message.contains("CCTING_STATE_DIR") && message.contains("relative"));
    }
    assert!(out.is_empty() && err.is_empty());
}

fn env(key: &str) -> Option<String> {
    match key {
        "CCTING_STATE_DIR" => Some("/state".into()),
        "CCTING_DIR" => Some(".custom".into()),
        _ => None,
    }
}

fn request() -> CliCommandRequest {
    serde_json::from_value(serde_json::json!({
        "command": "status", "args": ["-j"], "folder": "old", "start": "/repo",
        "launchDir": "/repo", "glyphs": null
    })).unwrap()
}

#[test]
fn command_keeps_streams_and_exit_code_and_overrides_the_folder() {
    let server = cli_support_requests::Server {
        command: |state, input| {
            assert_eq!(state, Path::new("/state"));
            assert_eq!(input.folder.as_deref(), Some(".custom"));
            assert_eq!(input.args, ["-j"]);
            Ok(tool_protocol::CliCommandAnswer {
                stdout: input.command.clone(), stderr: "note\n".into(), exit_code: 3,
            })
        },
        ..cli_request_fake::NO_CONTACT
    };
    let (mut out, mut err) = (vec![], vec![]);
    let input = request();
    assert_eq!(ask_server_command(&server, &env, &input, &mut out, &mut err), Ok(3));
    assert_eq!(input.folder.as_deref(), Some("old"));
    assert_eq!(out, b"status");
    assert_eq!(err, b"note\n");
    for stdout in [true, false] {
        let mut broken = &mut [][..];
        let mut bytes = vec![];
        let answer = if stdout {
            ask_server_command(&server, &env, &input, &mut broken, &mut bytes)
        } else {
            ask_server_command(&server, &env, &input, &mut bytes, &mut broken)
        };
        assert!(matches!(answer, Err(ControlFailure::Failed(why)) if !why.is_empty()));
        assert_eq!(bytes, if stdout { &b""[..] } else { b"status" });
    }
}

#[test]
fn tool_preserves_arguments_and_root_and_strips_open_guidance() {
    use tool_support_arguments::{error_result, OPEN_FAILURE_GUIDANCE};
    let server = cli_support_requests::Server {
        tool: |state, name, args, start, folder| {
            assert_eq!(state, Path::new("/state"));
            assert_eq!(start, Path::new("/repo/src"));
            assert_eq!(folder, Some(".custom"));
            assert_eq!(args["query"], "abc");
            let answer = match name {
                "locked" => error_result(&format!("locked{OPEN_FAILURE_GUIDANCE}")),
                "invalid" => error_result("bad query"),
                _ => tool_protocol::ToolResult::text(name),
            };
            Ok((answer, "/repo".into()))
        },
        ..cli_request_fake::NO_CONTACT
    };
    let call = |name: &str| {
        let args = serde_json::Map::from_iter([("query".into(), "abc".into())]);
        ask_server_tool(&server, &env, name, args, Path::new("/repo/src"), &mut vec![])
    };
    assert_eq!(call("explore"), Ok((tool_protocol::ToolResult::text("explore"), "/repo".into())));
    assert_eq!(call("locked"), Err(ControlFailure::Failed("locked".into())));
    assert_eq!(call("invalid"), Ok((error_result("bad query"), "/repo".into())));
}

#[test]
fn missing_indexes_and_transport_failures_reach_the_caller() {
    let server = cli_support_requests::Server {
        command: |_, _| Err(ControlFailure::NotInitialized),
        tool: |_, _, _, _, _| Err(ControlFailure::Failed("offline".into())),
        ..cli_request_fake::NO_CONTACT
    };
    let (mut out, mut err) = (vec![], vec![]);
    let command = ask_server_command(&server, &env, &request(), &mut out, &mut err);
    assert_eq!(command, Err(ControlFailure::NotInitialized));
    let tool = ask_server_tool(&server, &env, "node", Default::default(), Path::new("/"), &mut err);
    assert_eq!(tool, Err(ControlFailure::Failed("offline".into())));
    assert!(out.is_empty() && err.is_empty());
}
