//! The prompt hook writes only injected context, never launcher notices or warnings.

use crate::cli_server::{started, Server};
use crate::process_slot::process_slot;
use crate::settle_index::settle_index;
use ::server_core_projects::projects::OpenProjects;
use ::server_host_daemon::daemon::{Daemon, ServerPaths};
use ::server_host_session::engine::Engine;
use ::shared::{Language, NodeKind};
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::test_project::{file_record, TestProject};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn hook(mut command: Command, root: &Path) -> Output {
    let mut child = command.arg("prompt-hook")
        .env_remove("CCTING_NO_PROMPT_HOOK")
        .env_remove("CCTING_PROMPT_HOOK")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().unwrap();
    if let Err(e) = write!(child.stdin.take().unwrap(), "{}", serde_json::json!({
        "prompt": "how does alpha work?", "cwd": root
    })) {
        // If the hook has already exited when this write runs, it fails with BrokenPipe; its output is checked.
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "stdin write: {e}");
    }
    child.wait_with_output().unwrap()
}

/// An indexed project holding `alpha`, and a server that has already answered a command for it.
fn indexed_fixture() -> (TestProject, Server) {
    let source = "pub fn alpha() {}\n";
    let mut file = file_record("inside/a.rs", Language::Rust, 1);
    file.content_hash = ::source_files::hash_content(source);
    file.size = source.len() as u64;
    let project = TestProject::with_rows(
        "prompt-hook-quiet",
        &[symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1)],
        &[], &[file], true,
    );
    std::fs::create_dir_all(project.root().join("inside")).unwrap();
    std::fs::write(project.root().join("inside/a.rs"), source).unwrap();
    settle_index(project.root());
    let server = Server::outside_root();
    started(&server, project.root(), project.root(), &["suspects", "-p", project.root().to_str().unwrap()]);
    (project, server)
}

fn indexed_hook(no_daemon: bool) {
    let _slot = process_slot(false);
    let (project, server) = indexed_fixture();
    let mut command = server.command(project.root());
    if no_daemon {
        command.env("CCTING_NO_DAEMON", "1");
    }
    let output = hook(command, project.root());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(0), "{stdout:?} {stderr:?}");
    assert_eq!(stderr, "", "stdout: {stdout:?}");
    assert!(stdout.starts_with("<ccting_context"), "{stdout:?}");
    assert!(stdout.trim_end().ends_with("</ccting_context>"), "{stdout:?}");
}

pub(crate) fn zit_prompt_hook_normal_is_quiet() {
    indexed_hook(false);
}

pub(crate) fn zit_prompt_hook_no_daemon_is_quiet() {
    indexed_hook(true);
}

pub(crate) fn zit_prompt_hook_relative_state_dir_is_quiet() {
    let _slot = process_slot(false);
    let (project, server) = indexed_fixture();
    let output = hook(server.command(project.root()), project.root());
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("<ccting_context"), "{output:?}");
    let mut command = server.command(project.root());
    command.env("CCTING_STATE_DIR", "relative/state");
    let output = hook(command, project.root());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(output.stdout, b"", "{output:?}");
    assert_eq!(output.stderr, b"", "{output:?}");
}

pub(crate) fn zit_prompt_hook_unverified_older_server_is_quiet() {
    let _slot = process_slot(false);
    // The project injects context through a server it can use. The older server below serves the same tools from
    // real indexes, so it would inject too if the hook used it: its silence comes from the version gate.
    let (project, own) = indexed_fixture();
    let output = hook(own.command(project.root()), project.root());
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("<ccting_context"), "{output:?}");
    let state = ::shared::test_support::TempDir::new("quiet-older-state");
    let paths = ServerPaths::for_state_dir(&::server_host_daemon::daemon::TING, &state.path).unwrap();
    let opener = std::sync::Arc::new(::tool_support::project::open_indexed_project);
    let engine = Engine::new(::cli::registry::tool_registry(), OpenProjects::new(opener, None));
    let daemon = crate::RunningDaemon(Daemon::start(&paths, engine, "0.0.1", None).unwrap());
    // The real older server answers, but its lock has a different version, so it cannot be signalled.
    let mut lock = daemon.0.lock.clone();
    lock.version = "0.0.2".into();
    std::fs::write(&paths.pid_file, lock.encode()).unwrap();
    let server = Server::new(state.path.clone());
    let output = hook(server.command(project.root()), project.root());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(output.stdout, b"", "{output:?}");
    assert_eq!(output.stderr, b"", "{output:?}");
}
