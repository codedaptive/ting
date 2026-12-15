#[test]
fn blocked_state_directory() {
    let file = std::env::current_exe().unwrap();
    let request: tool_protocol::CliCommandRequest = serde_json::from_value(serde_json::json!({
        "command": "status", "args": [], "start": "/repo", "launchDir": "/repo", "glyphs": null
    })).unwrap();
    let server = cli_request_api::Server {
        command: server_host_control::control::ask_cli_command,
        quiet: server_host_control::control::ask_cli_command_quietly,
        tool: server_host_control::control::call_tool,
        rebuilding: cli_registry::rebuilding,
    };
    cli_request_api::contract(&server, &request, &file);
}
