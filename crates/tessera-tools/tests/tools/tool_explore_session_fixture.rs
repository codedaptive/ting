//! Real sessions for the explore-session tests: indexed fixture repositories, one engine serving the production
//! `explore` beside the probe, and the `tools/call` lines a client sends through `Session::handle_line`.
use std::path::Path;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

use serde_json::{json, Value};
use ::root_api::RepoAnchor;
use ::server_host_session::engine::Engine;
use ::server_core_projects::projects::OpenProjects;
use ::server_core_projects::projects::ProjectOpener;
use ::server_host_session::protocol::Session;
use ::store_location::database_path;
use ::store_handle::Store;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::tool_support_project::open_indexed_project;
use ::cli_registry::tool_registry;
use ::search_writer::SearchWriter;

use super::tool_explore_session_probe::{SlotProbe, PROBE};

/// Ten-line functions whose bodies carry a marker the answers can be searched for.
pub const ALPHA: &str = "export function alphaFlow(input: number): number {\n  const label = 'alpha-body';\n  const first = input + 1;\n  const second = first * 2;\n  const third = second - 3;\n  const fourth = third + 4;\n  const fifth = fourth * 5;\n  const sixth = fifth - 6;\n  return sixth;\n}\n";
pub const BETA: &str = "export function betaFlow(input: number): number {\n  const label = 'beta-body';\n  const first = input + 2;\n  const second = first * 3;\n  const third = second - 4;\n  const fourth = third + 5;\n  const fifth = fourth * 6;\n  const sixth = fifth - 7;\n  return sixth;\n}\n";

/// Both functions in one query: a call that answers two source files.
pub const BOTH: &str = "alphaFlow betaFlow";

/// One answer from `tools/call`: its text, whether it is an error, and the whole `result`.
pub struct Answer {
    pub text: String,
    pub is_error: bool,
    pub result: Value,
}

/// Writes `files` under `root` and indexes `root` with one thread, as the server's own tests index a repository.
pub fn index_at(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    }
    let db = database_path(root);
    let store = Store::open_writer(&db).unwrap();
    let mut sidecar = SearchWriter::open(&db).unwrap();
    let options = IndexOptions {
        threads: 1,
        ..IndexOptions::default()
    };
    let result = index_repo(root, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap();
    assert!(result.success);
    store.close().unwrap();
}

/// One engine for the test: the registered explore tools plus the probe, over its own open-project table.
pub fn engine() -> Arc<Engine> {
    engine_with_drops(Arc::new(AtomicUsize::new(0)))
}

/// `engine`, with a probe whose stored `DropWatch` values count their drops in `drops`.
pub fn engine_with_drops(drops: Arc<AtomicUsize>) -> Arc<Engine> {
    let mut registry = tool_registry();
    registry.register(Box::new(SlotProbe { drops }));
    tool_protocol::contracts::tool(registry.get(PROBE).unwrap());
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    Arc::new(Engine::new(registry, OpenProjects::new(opener, None)))
}

/// A session of `engine` anchored at `anchor` (a non-git folder: the anchor is that folder and what is below it).
pub fn session(engine: &Arc<Engine>, anchor: &Path) -> Session {
    let anchor = RepoAnchor {
        launch_dir: anchor.to_path_buf(),
        root: anchor.to_path_buf(),
        common_dir: None,
    };
    Session::shared(Some(anchor), &[], engine.clone())
}

/// Sends `tools/call` of `tool` (the name the registry holds it under) with `args` through the session's wire entry,
/// and reads the reply back.
pub fn ask(session: &Session, tool: &str, args: Value) -> Answer {
    let line = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": args}});
    let reply = session.handle_line(&line.to_string()).expect("a tools/call gets a reply");
    let reply: Value = serde_json::from_str(&reply).unwrap();
    assert!(reply.get("error").is_none(), "{reply}");
    let result = reply["result"].clone();
    let text = result["content"][0]["text"].as_str().unwrap_or_default().to_string();
    let is_error = result["isError"] == json!(true);
    Answer { text, is_error, result }
}

/// `explore` for `query`, from a session whose call names `root`.
pub fn explore(session: &Session, root: &Path, query: &str) -> Answer {
    ask(session, "explore", json!({"projectPath": root, "query": query}))
}

/// The probe's report for `args` (its `op` and any `emission`), with `projectPath` set to `root`.
pub fn probe(session: &Session, root: &Path, mut args: Value) -> Value {
    args["projectPath"] = json!(root);
    let answer = ask(session, PROBE, args);
    serde_json::from_str(&answer.text).unwrap()
}

/// The slot's whole status: the probe's `snapshot` op.
pub fn snapshot(session: &Session, root: &Path) -> Value {
    probe(session, root, json!({"op": "snapshot"}))
}
