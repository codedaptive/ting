//! The machine server over its real Unix socket, with a fake tool that opens the call's project through the
//! server's open-project table: clients join and leave, projects close when idle or on release, and the
//! server stops cleanly.
#![cfg(unix)]

mod sessions;
pub(crate) use sessions::*;

use super::fixture::{init_repo, TempDir};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};
use ::server_host_daemon::daemon::Daemon;
use ::server_host_daemon::daemon::ServerPaths;
use ::server_host_session::engine::Engine;
use project_fake::open_fake_project;
use ::server_core_projects::projects::OpenProjects;
use tool_protocol::Tool;
use tool_protocol::ToolCall;
use ::server_core_tools::protocol::ToolRegistry;
use tool_protocol::ToolResult;

/// Opens the call's project through the server's table and answers its root and the session's focus.
struct OpensProject;

impl Tool for OpensProject {
    fn name(&self) -> &str {
        "explore"
    }
    fn definition(&self) -> Value {
        json!({"name": "explore", "description": "Opens.", "inputSchema": {"type": "object", "properties": {"projectPath": {"type": "string"}}}})
    }
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        let project = call.projects.open(&call.project_path)?;
        Ok(ToolResult::text(
            json!({"root": project.root(), "focus": call.focus}).to_string(),
        ))
    }
}

fn start(state: &Path, idle: Option<Duration>) -> Daemon {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(OpensProject));
    tool_protocol::contracts::tool(registry.get("explore").unwrap());
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), idle));
    let paths = ServerPaths::for_state_dir(&::server_host_daemon::daemon::TING, state).unwrap();
    Daemon::start(&paths, engine, "test", None).unwrap()
}

/// One client on the server's socket: the hello read, its own hello sent.
struct Client {
    writer: UnixStream,
    reader: BufReader<UnixStream>,
}

impl Client {
    fn connect(daemon: &Daemon, launch_dir: &Path, focus: &[&str]) -> Client {
        let writer = UnixStream::connect(&daemon.socket_path).unwrap();
        let mut reader = BufReader::new(writer.try_clone().unwrap());
        let mut hello = String::new();
        reader.read_line(&mut hello).unwrap();
        let hello: Value = serde_json::from_str(&hello).unwrap();
        assert_eq!(hello["ccting"], json!("test"));
        let mut client = Client { writer, reader };
        let mine = json!({"ccting_client": 1, "pid": std::process::id(), "hostPid": null, "launchDir": launch_dir, "focus": focus, "tools": ""});
        writeln!(client.writer, "{mine}").unwrap();
        client
    }

    fn request(&mut self, id: u64, method: &str, params: Value) -> Value {
        let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.writer, "{line}").unwrap();
        let mut reply = String::new();
        self.reader.read_line(&mut reply).unwrap();
        serde_json::from_str(&reply).unwrap()
    }

    fn explore(&mut self, id: u64, project: &Path) -> Value {
        let params = json!({"name": "explore", "arguments": {"projectPath": project}});
        let reply = self.request(id, "tools/call", params);
        super::json_text(reply["result"]["content"][0]["text"].as_str().unwrap())
    }
}

/// Polls `done` until it holds. It returns as soon as it does, so the deadline only ends a wait for something
/// that never happens: it is long because a starved run (reniced under a full load) can take tens of seconds
/// for the server's threads to see a client leave.
fn wait_until(mut done: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}
