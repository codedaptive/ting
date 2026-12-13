use cli_support_requests::{ask_server_command, ask_server_tool};
use server_core::protocol::CliCommandRequest;
use server_host::control::ControlFailure;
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
    let command = ask_server_command(&env, &request, &mut out, &mut err);
    let tool = ask_server_tool(&env, "explore", Default::default(), Path::new("/"), &mut err);
    for failure in [command.err(), tool.err()] {
        let Some(ControlFailure::Failed(message)) = failure else { panic!("expected a state directory refusal") };
        assert!(message.contains("CCTING_STATE_DIR") && message.contains("relative"));
    }
    assert!(out.is_empty() && err.is_empty());
}
