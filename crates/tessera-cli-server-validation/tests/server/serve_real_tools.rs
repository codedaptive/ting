//! `serve --mcp` proxies real tool requests to an in-process machine server over a real index.
//! Status and files come from an indexed repository, and maintenance records stay private.

mod answers;
pub(crate) use answers::*;

use super::fixture::{init_repo, TempDir};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::sync::Arc;
use ::cli_host_server::serve_command;
use ::cli_support_server::ServeMode;
use ::server_core_projects::projects::OpenProjects;
use ::server_host_daemon::daemon::Daemon;
use ::ccsrv_daemon::ServerPaths;
use ::server_host_session::engine::Engine;
use ::tool_support_project::open_indexed_project;
use ::cli_support_server::ServeEnv;
use ::store_location::database_path;
use ::store_handle::Store;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::cli_registry::tool_registry;
use ::search_writer::SearchWriter;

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
    _daemon: crate::process::RunningDaemon,
}

impl Session {
    fn start(launch_dir: &Path, env: ServeEnv) -> Session {
        let state = PathBuf::from(env.state_dir.as_ref().unwrap());
        std::fs::create_dir_all(&state).unwrap();
        let engine = Engine::new(tool_registry(), OpenProjects::new(Arc::new(open_indexed_project), None));
        let paths = ServerPaths::for_state_dir(&::server_host_proxy::daemon::TING, &state).unwrap();
        let daemon = crate::process::RunningDaemon(Daemon::start(&paths, engine, env!("CARGO_PKG_VERSION"), None).unwrap());
        let (server_in, to_server) = std::io::pipe().unwrap();
        let (from_server, server_out) = std::io::pipe().unwrap();
        let launch_dir = launch_dir.to_path_buf();
        let env = ServeEnv { mode: ServeMode::Proxy, ppid_poll: Some("0".into()), ..env };
        let server = std::thread::spawn(move || {
            serve_command(&["--mcp".into()], &launch_dir, tool_registry(), &env, false,
                BufReader::new(server_in), server_out, &mut Vec::new())
        });
        Session { to_server: Some(to_server), from_server: BufReader::new(from_server), server: Some(server), _daemon: daemon }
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
    }
}
