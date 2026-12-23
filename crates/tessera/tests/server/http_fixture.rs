use super::fake_tool::EchoTool;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{Tool, ToolCall, ToolRegistry, ToolResult};
use ::server_host::daemon::{Daemon, ServerPaths};
use ::server_host::engine::Engine;

pub(super) const HTTP_TEST_PORTS: std::ops::Range<u32> = 20000..32768;

struct StatusTool;

impl Tool for StatusTool {
    fn name(&self) -> &str { "status" }
    fn definition(&self) -> Value {
        json!({"name":"status", "description":"Status probe", "inputSchema":{"type":"object", "properties":{"projectPath":{"type":"string"}}}})
    }
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        Ok(ToolResult::text(json!({"projectPath":call.project_path, "focus":call.focus}).to_string()))
    }
}

pub(super) struct Server(pub(super) Daemon);

impl Server {
    pub(super) fn try_start(state: &Path) -> Result<Self, ::server_host::daemon::DaemonStartError> {
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(EchoTool { calls: Arc::new(AtomicUsize::new(0)) }));
        registry.register(Box::new(StatusTool));
        let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
        let paths = ServerPaths::for_state_dir(state).unwrap();
        Daemon::start(&paths, engine, "test", None).map(Self)
    }

    pub(super) fn port(&self, state: &Path) -> u16 {
        let path = state.join("http-port");
        assert!(path.is_file(), "server must create {}", path.display());
        let port: u16 = std::fs::read_to_string(path).unwrap().trim().parse().unwrap();
        assert_ne!(port, 0);
        port
    }
}

impl Drop for Server {
    fn drop(&mut self) { self.0.stop(); }
}
