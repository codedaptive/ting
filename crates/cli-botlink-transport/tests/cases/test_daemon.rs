//! Test-only: a machine server of this release in the test process, serving two fake tools.

use ::server_host_daemon::daemon::Daemon;
use ::server_host_proxy::daemon::ServerPaths;
use ::server_host_session::engine::Engine;
use project_fake::open_fake_project;
use ::server_core_projects::projects::OpenProjects;
use ::tool_protocol::Tool;
use ::tool_protocol::ToolCall;
use ::server_core_tools::protocol::ToolRegistry;
use ::tool_protocol::ToolResult;
use serde_json::{json, Value};
use std::path::Path;

/// `explore`: echoes the call's `projectPath` and arguments as text.
struct Echo;

impl Tool for Echo {
    fn name(&self) -> &str {
        "explore"
    }
    fn definition(&self) -> Value {
        json!({"name": "explore", "description": "Echo.", "inputSchema": {"type": "object", "properties": {"projectPath": {"type": "string"}}}})
    }
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        let echo = json!({"projectPath": call.project_path, "args": call.args});
        Ok(ToolResult::text(echo.to_string()))
    }
}

/// `node`: answers every call with `isError: true`.
struct Refuses;

impl Tool for Refuses {
    fn name(&self) -> &str {
        "node"
    }
    fn definition(&self) -> Value {
        json!({"name": "node", "description": "Refuses.", "inputSchema": {"type": "object", "properties": {}}})
    }
    fn call(&self, _call: &ToolCall) -> Result<ToolResult, String> {
        Ok(ToolResult {
            is_error: true,
            ..ToolResult::text("refused".to_string())
        })
    }
}

/// A server of `version` for the state dir `state` (created when missing), serving `explore` and
/// `node`.
pub fn start(state: &Path, version: &str) -> Daemon {
    std::fs::create_dir_all(state).unwrap();
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(Echo));
    tool_protocol::contracts::tool(registry.get("explore").unwrap());
    registry.register(Box::new(Refuses));
    tool_protocol::contracts::tool(registry.get("node").unwrap());
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
    let paths = ServerPaths::for_state_dir(&::server_host_proxy::daemon::TING, state).unwrap();
    Daemon::start(&paths, engine, version, None).unwrap()
}
