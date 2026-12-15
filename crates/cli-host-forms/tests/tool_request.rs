use cli_host_forms::ask_tool_form;
use cli_support_requests::Server;
use serde_json::json;
use server_host_exchange::ControlFailure;
use std::path::Path;
use tool_protocol::ToolResult;

#[test]
fn tool_form_replaces_the_project_path_and_keeps_other_arguments() {
    let server = Server {
        tool: |_, name, args, root, _| {
            assert_eq!(root, Path::new("/repo/src"));
            assert_eq!(args["projectPath"], "/repo/src");
            assert_eq!(args["symbol"], "run");
            match name {
                "symbol" => Ok((ToolResult::text("found"), "/repo".into())),
                "blast" => Err(ControlFailure::NotInitialized),
                "orphans" => Err(ControlFailure::Failed("disconnected".into())),
                _ => unreachable!(),
            }
        },
        ..cli_request_fake::NO_CONTACT
    };
    let call = |tool| {
        let args = json!({"projectPath": "/stale", "symbol": "run"});
        ask_tool_form(&server, tool, args.as_object().unwrap().clone(), Path::new("/repo/src"), &mut Vec::new())
    };
    assert_eq!(call("symbol"), Ok(ToolResult::text("found")));
    assert_eq!(call("blast"), Err(format!("✗ no Ting index at /repo/src — run `{} init` first", shared::PROGRAM_NAME)));
    assert_eq!(call("orphans"), Err("✗ disconnected".into()));
}
