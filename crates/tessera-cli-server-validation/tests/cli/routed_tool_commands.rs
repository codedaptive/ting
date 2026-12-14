//! Tool-backed CLI commands through the machine server. Every fixture's index is settled against disk
//! (`settle_index`) once its sources are written, and the guidance cases' again where they move it, so the catch-up
//! the server's builder runs when it first holds the root re-extracts nothing. Each compared flow starts its
//! server with a tool-form call (`suspects -p <root>`,
//! or the `explore`, `node` text or `suspects` call a case proves starts the server) and waits for the builder's
//! catch-up-end line (`cli_server::started`, `wait_for_catch_up`) before the answer, and the in-process answer it is compared
//! with, are read. The explore, guidance and `suspects` text comparisons mask the index state
//! (`index_state_masked`), which is not their point; the `suspects` JSON comparisons mask only the write count
//! (`count_masked`); the `node -f` answers are compared exactly.
mod startup;
use startup::*;
mod guidance;
use guidance::*;
mod symbols;
use symbols::*;
mod suspects;
use suspects::*;

use crate::cli_server::{started, Server};
use crate::index_state_masked::masked;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use crate::settle_index::settle_index;
use crate::catch_up_ends::catch_up_ends;
use crate::wait_for_catch_up::wait_for_catch_up;
use ::shared::{Edge, EdgeKind, FileRecord, Language, NodeKind};
use graph_data::DEFAULT_INDEX_DIR;
use ::store::location::{DATABASE_FILENAME};
use ::project_fake::test_graph::symbol;
use ::tool_support_project::test_project::node;
use ::tool_support_project::test_project::{file_record, TestProject};
use std::path::{Path, PathBuf};

fn indexed_file(path: &str, language: Language, source: &str) -> FileRecord {
    let mut file = file_record(path, language, 1);
    file.content_hash = ::source_model::hash_content(source);
    file.size = source.len() as u64;
    file
}

fn write_sources(project: &TestProject, sources: &[(&str, &str)]) {
    for (path, source) in sources {
        let path = project.root().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, source).unwrap();
    }
}

fn explore_answer(project: &TestProject, max_files: Option<u32>) -> String {
    let mut args = serde_json::json!({"query": "alpha"});
    if let Some(max) = max_files {
        args["maxFiles"] = max.into();
    }
    let result = ::tool_explore::handlers::explore::handle_explore(&project.open(), args.as_object().unwrap(), None);
    assert!(!result.is_error, "{result:?}");
    format!("{}\n", result.content[0].text)
}

fn fixture() -> TestProject {
    let source = "pub fn alpha() {}\n";
    let project = TestProject::with_rows(
        "routed-cli",
        &[symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1)],
        &[],
        &[indexed_file("inside/a.rs", Language::Rust, source)],
        true,
    );
    write_sources(&project, &[("inside/a.rs", source)]);
    settle_index(project.root());
    project
}

/// Asserts from `daemon`'s status that the machine server is running (`pid ` and `socket:`) or is not ("No Ting
/// server running"). Checked not running before a CLI call and running after it, it shows the call started the
/// machine server, which every CLI call reaches (server spec rule 39); an answer made in-process starts no server.
fn assert_server_running(server: &Server, cwd: &Path, running: bool) {
    let status = server.command(cwd).arg("daemon").output().unwrap();
    let status = String::from_utf8_lossy(&status.stdout).into_owned();
    if running {
        assert!(status.contains("pid ") && status.contains("socket:"), "server not running: {status}");
    } else {
        assert!(status.contains("No Ting server running"), "server already running: {status}");
    }
}

fn zit_no_daemon_is_ignored_for_explore() {
    let _slot = process_slot(false);
    let project = fixture();
    let server = Server::outside_root();
    let explore = || server.command(project.root()).env("CCTING_NO_DAEMON", "").args(["explore", "alpha"]).output().unwrap();
    let before = catch_up_ends(&server.state, project.root()).len();
    let start = explore();
    assert!(start.status.success(), "{}", String::from_utf8_lossy(&start.stderr));
    wait_for_catch_up(&server.state, project.root(), before);
    let output = explore();
    for answer in [&start, &output] {
        assert_eq!(answer.status.code(), Some(0), "{}", String::from_utf8_lossy(&answer.stderr));
        let err = String::from_utf8_lossy(&answer.stderr);
        assert_eq!(err.lines().count(), 1, "{err:?}");
        assert!(err.contains("CCTING_NO_DAEMON") && err.contains("ignored"), "{err:?}");
    }
    assert_eq!(masked(&String::from_utf8(output.stdout).unwrap()), masked(&explore_answer(&project, None)));
    let status = server.command(project.root()).arg("daemon").output().unwrap();
    assert!(String::from_utf8_lossy(&status.stdout).contains("socket:"));
}

fn zit_relative_state_dir_is_rejected() {
    let _slot = process_slot(false);
    let project = fixture();
    let server = Server::new(PathBuf::from("relative-state-for-cli"));
    let output = server.command(project.root()).args(["explore", "alpha"]).output().unwrap();
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("relative-state-for-cli"));
}

fn zit_uncreatable_state_dir_reports_failure() {
    let _slot = process_slot(false);
    let project = fixture();
    let file = project.root().join("afile");
    std::fs::write(&file, "not a directory").unwrap();
    let server = Server::new(file.join("state"));
    let output = server.command(project.root()).env("CCTING_UNICODE", "1").env("NO_COLOR", "1")
        .args(["explore", "alpha"]).output().unwrap();
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    assert!(output.stdout.is_empty());
    let err = String::from_utf8(output.stderr).unwrap();
    assert!(err.starts_with(&format!("✗ Explore failed: cannot reach or start the Ting server: the state directory {} cannot be created (", file.join("state").display())), "{err:?}");
    assert!(err.ends_with(").\n"), "{err:?}");
}

mod rows;
