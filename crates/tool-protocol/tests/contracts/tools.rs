use project_fake::session::Listing;
use project_fake::Table;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use root_api::RepoAnchor;
use tool_protocol::{SessionCall, Tool, ToolCall, ToolResult};

struct Probe;

impl Tool for Probe {
    fn name(&self) -> &str {
        "probe"
    }

    fn definition(&self) -> Value {
        json!({"name": self.name(), "description": "Probe", "inputSchema":{"type":"object"}})
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        match call.args["mode"].as_str() {
            Some("ok") => Ok(ToolResult::text(call.project_path.display().to_string())),
            Some("error") => Ok(ToolResult {
                is_error: true,
                ..ToolResult::text("refused")
            }),
            _ => Err("fault".into()),
        }
    }
}

#[test]
fn calls() {
    let tool: &dyn Tool = &Probe;
    let slot = Mutex::new(None);
    let session = SessionCall::new(&slot, true, &Listing(&["node"]));
    let mut call = ToolCall {
        project_path: "/repo".into(),
        focus: vec![],
        args: Default::default(),
        anchor: RepoAnchor {
            launch_dir: "/repo".into(),
            root: "/repo".into(),
            common_dir: None,
        },
        projects: Arc::new(Table::default()),
    };
    tool_protocol::contracts::tool(tool);
    assert_eq!(tool.name(), "probe");
    assert_eq!(tool.definition()["name"], tool.name());
    assert_eq!(tool.definition()["inputSchema"]["type"], "object");
    for (mode, answer) in [
        ("ok", Ok(ToolResult::text("/repo"))),
        (
            "error",
            Ok(ToolResult {
                is_error: true,
                ..ToolResult::text("refused")
            }),
        ),
        ("fault", Err("fault".into())),
    ] {
        call.args.insert("mode".into(), json!(mode));
        assert_eq!(tool.call(&call), answer);
        assert_eq!(tool.call_in_session(&call, &session), answer);
    }
}
