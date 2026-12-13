//! Symbol text identifies the checked-out folder revision before its index catches up.

use std::process::Command;
use std::sync::Arc;

use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::repo_state::GitVcs;
use ::search_writer::SearchWriter;
use ::server_core_projects::projects::OpenProjects;
use ::server_host_daemon::daemon::{Daemon, ServerPaths};
use ::server_host_session::engine::Engine;
use ::shared::test_repo::git;
use ::shared::test_support::TempDir;
use ::store::{location::database_path, Store};

pub(crate) fn zit_symbol_folder_line() {
    let _slot = crate::process_slot::process_slot(false);
    let fixture = TempDir::new("symbol-folder-line");
    let root = fixture.path.as_path();
    git(root, &["init", "-q"]);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src/x.rs"), "pub fn x() {}\n").unwrap();
    std::fs::write(root.join("src/y.rs"), "pub fn y() {}\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "old"]);
    let head = || {
        let output = Command::new("git").current_dir(root).args(["rev-parse", "HEAD"]).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    };
    let old = head();
    std::fs::write(root.join("src/x.rs"), "pub fn x() {}\npub fn only_pin() {}\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "pin"]);
    let pin = head();
    let db = database_path(root);
    let store = Store::open_writer(&db).unwrap();
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
    let mut search = SearchWriter::open(&db).unwrap();
    assert!(index_repo(root, &store, &options, &mut search, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    drop(search);
    git(root, &["checkout", "-q", "--detach", &old]);

    let state = TempDir::new("symbol-folder-server");
    let paths = ServerPaths::for_state_dir(&::server_host_daemon::daemon::TING, &state.path).unwrap();
    let opener = Arc::new(::tool_support::project::open_indexed_project);
    let engine = Engine::new(::cli::registry::tool_registry(), OpenProjects::new(opener, None));
    let _daemon = crate::RunningDaemon(Daemon::start(&paths, engine, env!("CARGO_PKG_VERSION"), None).unwrap());
    // The binary is run with `cli_server::Server::command`'s settings, not through a `Server`: its drop runs
    // `daemon --stop`, which signals the lock's process, and this daemon's process is the test's own.
    let command = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ccting-accept"));
        command
            .current_dir(root)
            .env("CCTING_STATE_DIR", &state.path)
            .env("CCTING_NO_WATCHDOG", "1")
            .env("CCTING_PPID_POLL_MS", "0")
            .env_remove("CCTING_NO_DAEMON")
            .env_remove("CCTING_MCP_TOOLS");
        command
    };
    let mut answers = Vec::new();
    for (operand, body) in [("src/y.rs::y", "pub fn y()"), ("missing_symbol_xyz", "No symbol named \"missing_symbol_xyz\"")] {
        let output = command().args(["symbol", operand, "-p", root.to_str().unwrap()]).output().unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(output.status.success(), "{operand}: {}", String::from_utf8_lossy(&output.stderr));
        assert!(text.contains(body), "{operand}: {text}");
        answers.push((operand, text));
    }
    let failures: Vec<_> = answers.iter().filter(|(_, text)| {
        let folder = format!("Folder: {old}\nIndex: {pin} write ");
        text.lines().filter(|line| line.starts_with("Folder:")).count() != 1
            || text.find(&folder).map(|at| at + format!("Folder: {old}\n").len()) != text.find("Index: ")
    }).collect();
    assert!(failures.is_empty(), "expected Folder: {old} immediately before Index: {pin} write: {failures:#?}");
}
