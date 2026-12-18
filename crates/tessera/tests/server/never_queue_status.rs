// codechi:test rit
#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::Duration;

use ::server_core::projects::OpenProjects;
use ::server_host::builder::{BuilderOnDemand, ProjectBuilder};
use ::server_host::daemon::{Daemon, ServerPaths};
use ::server_host::engine::Engine;
use ::store::{location::database_path, Store};
use serde_json::{json, Value};

use super::fixture::{init_repo, TempDir};

struct ServerGuard {
    builder: Arc<BuilderOnDemand>,
    daemon: Daemon,
}

impl Drop for ServerGuard {
    fn drop(&mut self) {
        self.builder.stop();
        self.daemon.stop();
    }
}

#[test]
fn zit_status_answers_while_the_builder_never_replies() {
    let temp = TempDir::new("never-queue-status");
    let repo = init_repo(&temp.path.join("repo"));
    let state = temp.path.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let store = Store::open_writer(&database_path(&repo)).unwrap();
    store.finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
    store.close().unwrap();

    let script = temp.path.join("builder");
    std::fs::write(&script, "#!/bin/sh\nwhile IFS= read -r line; do :; done\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let builder = Arc::new(BuilderOnDemand::new(&script, &state));
    let projects = OpenProjects::new(Arc::new(::tool_support::project::open_indexed_project), None);
    let engine = Engine::new(::cli::registry::tool_registry(), projects).with_builder(builder.clone());
    let daemon = Daemon::start(&ServerPaths::for_state_dir(&state).unwrap(), engine, "test", None).unwrap();
    let server = ServerGuard { builder, daemon };
    let mut writer = UnixStream::connect(&server.daemon.socket_path).unwrap();
    writer.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut reader = BufReader::new(writer.try_clone().unwrap());
    let mut hello = String::new();
    reader.read_line(&mut hello).unwrap();
    writeln!(writer, "{}", json!({"ccting_client": 1, "pid": std::process::id(), "control": 1})).unwrap();
    writeln!(writer, "{}", json!({
        "jsonrpc": "2.0", "id": 1, "method": "ccting/cliCommand",
        "params": {"command": "status", "args": ["--json"], "launchDir": repo, "start": repo,
            "glyphs": {"unicode": false, "colors": false, "clackUnicode": false}}
    })).unwrap();
    let mut line = String::new();
    let answer = reader.read_line(&mut line);
    drop(reader);
    drop(writer);
    drop(server);
    assert!(answer.is_ok(), "status waited on the builder: {answer:?}");
    let reply: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(reply["id"], 1, "{reply}");
    assert_eq!(reply["result"]["exitCode"], 0, "{reply}");
    let status: Value = serde_json::from_str(reply["result"]["stdout"].as_str().unwrap()).unwrap();
    assert_eq!(status["initialized"], true, "{status}");
    assert_eq!(status["projectPath"], json!(repo), "{status}");
}
