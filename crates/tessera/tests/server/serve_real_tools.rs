// codechi:test rit
//! `serve --mcp` proxies real tool requests to an in-process machine server over a real index.
//! Status and files come from an indexed repository, and maintenance records stay private.

use super::fixture::{init_repo, TempDir};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::sync::Arc;
use ::cli_host::serve_command;
use ::cli_support::ServeMode;
use ::server_core::projects::OpenProjects;
use ::server_host::daemon::{Daemon, ServerPaths};
use ::server_host::engine::Engine;
use ::tool_support::project::open_indexed_project;
use ::cli_support::ServeEnv;
use ::store::location::database_path;
use ::store::Store;
use ::index::index_repo;
use ::index::IndexOptions;
use ::cli::registry::tool_registry;
use ::search::search::corpus::SearchWriter;

/// A committed repository at `dir` holding `src/app/main.ts` and `src/lib.rs`, indexed with its search sidecar.
fn indexed_repo(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("src/lib.rs"),
        "pub fn area(r: f64) -> f64 { r * r }\n",
    )
    .unwrap();
    let repo = init_repo(dir);
    let db = database_path(&repo);
    let store = Store::open_writer(&db).unwrap();
    let mut sidecar = SearchWriter::open(&db).unwrap();
    let options = IndexOptions {
        threads: 1,
        ..IndexOptions::default()
    };
    let result = index_repo(&repo, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap();
    assert!(result.success);
    store.close().unwrap();
    repo
}

/// One proxy session on a thread, connected to an in-process machine server.
struct Session {
    to_server: Option<std::io::PipeWriter>,
    from_server: BufReader<std::io::PipeReader>,
    server: Option<std::thread::JoinHandle<i32>>,
    daemon: Daemon,
}

impl Session {
    fn start(launch_dir: &Path, env: ServeEnv) -> Session {
        let state = PathBuf::from(env.state_dir.as_ref().unwrap());
        std::fs::create_dir_all(&state).unwrap();
        let engine = Engine::new(tool_registry(), OpenProjects::new(Arc::new(open_indexed_project), None));
        let paths = ServerPaths::for_state_dir(&state).unwrap();
        let daemon = Daemon::start(&paths, engine, env!("CARGO_PKG_VERSION"), None).unwrap();
        let (server_in, to_server) = std::io::pipe().unwrap();
        let (from_server, server_out) = std::io::pipe().unwrap();
        let launch_dir = launch_dir.to_path_buf();
        let env = ServeEnv { mode: ServeMode::Proxy, ppid_poll: Some("0".into()), ..env };
        let server = std::thread::spawn(move || {
            serve_command(::std::sync::Arc::new(::source_files::DiskFileSource), &["--mcp".into()], &launch_dir, tool_registry(), &env, false,
                BufReader::new(server_in), server_out, &mut Vec::new())
        });
        Session { to_server: Some(to_server), from_server: BufReader::new(from_server), server: Some(server), daemon }
    }

    fn call_text(&mut self, id: u64, tool: &str, arguments: Value) -> String {
        let params = json!({"name": tool, "arguments": arguments});
        let line = json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": params});
        writeln!(self.to_server.as_mut().unwrap(), "{line}").unwrap();
        let mut answer = String::new();
        self.from_server.read_line(&mut answer).unwrap();
        let reply: Value = serde_json::from_str(&answer).unwrap();
        assert_eq!(reply["id"], json!(id), "{reply}");
        assert_eq!(reply["result"]["isError"], Value::Null, "{reply}");
        reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .to_string()
    }

    /// Closes stdin and checks that the proxy exited successfully.
    fn close(mut self) {
        drop(self.to_server.take());
        assert_eq!(self.server.take().unwrap().join().unwrap(), 0);
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        drop(self.to_server.take());
        if let Some(server) = self.server.take() { let _ = server.join(); }
        self.daemon.stop();
    }
}

#[test]
fn rit_a_session_through_the_server_answers_status_and_files_from_the_index() {
    let tmp = TempDir::new("serve-real");
    let repo = indexed_repo(&tmp.path.join("repo"));
    let state = tmp.path.join("state");
    let env = ServeEnv {
        state_dir: Some(state.display().to_string()),
        no_watchdog: Some("1".into()),
        ..ServeEnv::default()
    };
    let mut session = Session::start(&repo, env);

    let status = session.call_text(1, "status", json!({"projectPath": repo}));
    assert!(status.starts_with("**Ting Status**\n"), "{status}");
    assert!(status.contains("\n**Files indexed:** 2\n"), "{status}");

    let files = session.call_text(
        2,
        "files",
        json!({"projectPath": repo, "format": "flat"}),
    );
    assert!(files.starts_with("**Files (2)**\n"), "{files}");
    assert!(files.contains("- src/app/main.ts ("), "{files}");
    assert!(files.contains("- src/lib.rs ("), "{files}");

    session.close();
}

#[test]
fn rit_maintenance_record_is_absent_from_real_tool_answers() {
    // A hang guard only: the session should answer without waiting for a timer.
    let (done, completed) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let tmp = TempDir::new("serve-real-maintenance-private");
        let repo = indexed_repo(&tmp.path.join("repo"));
        let state = tmp.path.join("state");
        std::fs::create_dir_all(&state).unwrap();
        let record = concat!(
            "{\"startedAt\":1,\"finishedAt\":2,\"steps\":[{\"step\":\"distinctive_maintenance_step\",",
            "\"root\":null,\"outcome\":{\"failed\":\"distinctive_step_failure\"}}],",
            "\"error\":\"distinctive_window_error\"}\n"
        );
        std::fs::write(state.join("maintenance.jsonl"), record).unwrap();
        std::fs::write(repo.join("maintenance.jsonl"), record).unwrap();
        let env = ServeEnv {
            state_dir: Some(state.display().to_string()),
            no_watchdog: Some("1".into()),
            ..ServeEnv::default()
        };
        let mut session = Session::start(&repo, env);
        let requests = [
            ("tools/list", json!({})),
            ("tools/call", json!({"name":"status", "arguments":{"projectPath":repo}})),
            ("tools/call", json!({"name":"files", "arguments":{"projectPath":repo, "format":"flat"}})),
        ];
        for (index, (method, params)) in requests.into_iter().enumerate() {
            let id = index + 1;
            let request = json!({"jsonrpc":"2.0", "id":id, "method":method, "params":params});
            writeln!(session.to_server.as_mut().unwrap(), "{request}").unwrap();
            let mut line = String::new();
            session.from_server.read_line(&mut line).unwrap();
            let answer: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(answer["id"], json!(id), "{answer}");
            assert!(answer["result"].is_object(), "{answer}");
            assert!(answer["error"].is_null(), "{answer}");
            assert_ne!(answer["result"]["isError"], json!(true), "{answer}");
            if method == "tools/list" {
                let tools = answer["result"]["tools"].as_array().unwrap();
                assert!(!tools.is_empty(), "{answer}");
            } else {
                assert!(answer["result"]["content"][0]["text"].is_string(), "{answer}");
            }
            for secret in ["distinctive_maintenance_step", "distinctive_step_failure", "distinctive_window_error"] {
                assert!(!line.contains(secret), "record leaked in {line}");
            }
        }
        session.close();
        done.send(()).unwrap();
    });
    completed.recv_timeout(Duration::from_secs(60)).expect("session did not finish");
    worker.join().unwrap();
}

