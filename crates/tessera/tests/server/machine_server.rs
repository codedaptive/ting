//! The machine server over its real Unix socket, with a fake tool that opens the call's project through the
//! server's open-project table: clients join and leave, projects close when idle or on release, and the
//! server stops cleanly.
#![cfg(unix)]

use super::fixture::{init_repo, TempDir};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};
use ::server_host::daemon::Daemon;
use ::server_host::daemon::ServerPaths;
use ::server_host::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolRegistry;
use ::server_core::protocol::ToolResult;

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
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), idle));
    let paths = ServerPaths::for_state_dir(&::server_host::daemon::TING, state).unwrap();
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

#[test]
fn maintenance_record_is_absent_from_machine_server_answers() {
    let tmp = TempDir::new("ms-maintenance-private");
    let repo = init_repo(&tmp.path.join("repo"));
    std::fs::write(tmp.path.join("maintenance.jsonl"), concat!(
        "{\"startedAt\":1,\"finishedAt\":2,\"steps\":[{\"step\":\"distinctive_maintenance_step\",",
        "\"root\":null,\"outcome\":{\"failed\":\"distinctive_step_failure\"}}],",
        "\"error\":\"distinctive_window_error\"}\n"
    )).unwrap();
    let daemon = start(&tmp.path, None);
    let mut client = Client::connect(&daemon, &repo, &[]);
    // A hang guard only, as `wait_until`'s: nothing here is timed, and a starved run can take tens of seconds to reply.
    client.writer.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    let init = client.request(1, "initialize", json!({"protocolVersion":"2025-11-25", "capabilities":{}, "clientInfo":{"name":"test","version":"0"}}));
    let list = client.request(2, "tools/list", json!({}));
    let call = client.request(3, "tools/call", json!({"name":"explore", "arguments":{"projectPath":repo}}));
    assert_eq!(init["result"]["serverInfo"]["name"], json!("ccting"));
    assert_eq!(list["result"]["tools"][0]["name"], json!("explore"));
    assert_eq!(call["result"]["isError"], Value::Null);
    assert!(call["result"]["content"][0]["text"].is_string());
    for answer in [init, list, call] {
        let text = answer.to_string();
        for secret in ["distinctive_maintenance_step", "distinctive_step_failure", "distinctive_window_error"] {
            assert!(!text.contains(secret), "record leaked in {text}");
        }
    }
    daemon.stop();
}

#[test]
fn a_second_client_joins_and_the_server_survives_the_first_leaving() {
    let tmp = TempDir::new("ms-join");
    let repo = init_repo(&tmp.path.join("repo"));
    let daemon = start(&tmp.path, None);
    let mut first = Client::connect(&daemon, &repo, &["src/app"]);
    assert_eq!(
        first.explore(1, &repo),
        json!({"root": repo, "focus": ["src/app"]})
    );
    let mut second = Client::connect(&daemon, &repo, &[]);
    assert_eq!(second.explore(2, &repo), json!({"root": repo, "focus": []}));
    assert!(wait_until(|| daemon.client_count() == 2));
    // Both sessions share the server's one open project.
    assert_eq!(daemon.engine.projects.roots(), vec![repo.clone()]);
    drop(first);
    assert!(wait_until(|| daemon.client_count() == 1));
    assert_eq!(second.request(3, "ping", json!({}))["result"], json!({}));
    assert_eq!(second.explore(4, &repo)["root"], json!(repo));
    daemon.stop();
}

#[test]
fn an_idle_project_closes_and_a_released_one_closes_at_once() {
    let tmp = TempDir::new("ms-idle");
    let repo = init_repo(&tmp.path.join("repo"));
    let daemon = start(&tmp.path, Some(Duration::from_millis(150)));
    let mut client = Client::connect(&daemon, &repo, &[]);
    client.explore(1, &repo);
    assert_eq!(daemon.engine.projects.roots(), vec![repo.clone()]);
    assert!(
        wait_until(|| daemon.engine.projects.roots().is_empty()),
        "idle close"
    );
    client.explore(2, &repo);
    assert_eq!(daemon.engine.projects.roots().len(), 1);
    let released = client.request(3, "ccting/releaseProject", json!({"root": repo}));
    assert_eq!(released["result"], json!({"released": true}));
    assert!(daemon.engine.projects.roots().is_empty());
    daemon.stop();
}

#[test]
fn stop_closes_every_client_and_removes_the_lock_and_socket() {
    let tmp = TempDir::new("ms-stop");
    let repo = init_repo(&tmp.path.join("repo"));
    let daemon = start(&tmp.path, None);
    let mut client = Client::connect(&daemon, &repo, &[]);
    client.explore(1, &repo);
    daemon.stop();
    let mut rest = String::new();
    assert_eq!(client.reader.read_line(&mut rest).unwrap(), 0);
    assert!(!tmp.path.join("server.pid").exists());
    assert!(!daemon.socket_path.exists());
    assert!(daemon.engine.projects.roots().is_empty());
}
