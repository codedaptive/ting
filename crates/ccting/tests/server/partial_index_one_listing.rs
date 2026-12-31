// codechi:test rit
//! Two CLI answers, files and grep, at one index state share one read of the folder.
//! After the first answer the folder stops being sparse without a Ting index write, yet the second
//! still carries the partial-index sign. `partial_folder_index_answer_follows_state` in
//! `tests/tools/partial_folder.rs` proves `is_partial_index` itself; this proves the server's CLI
//! callers share it. This is its own binary so no other test in the process touches the cache.

use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use cli_host::tool_forms::grep::GrepCliCommand;
use cli_nav::nav_commands::NavCliCommand;
use cli_support::{GlyphChoice, ASCII_GLYPHS};
use server_core::projects::OpenProjects;
use server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest};
use shared::{Language, NodeKind};
use tool_support::folder::PARTIAL_INDEX_SIGN;
use tool_support::handlers::test_graph::symbol;
use tool_support::project::open_indexed_project;
use tool_support::project::test_project::{file_record, TestProject};

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn zit_partial_index_two_answers_share_one_read() {
    let source = "pub fn alpha() {}\n";
    let mut file = file_record("inside/a.rs", Language::Rust, 1);
    file.content_hash = source_files::hash_content(source);
    file.size = source.len() as u64;
    let fixture = TestProject::with_rows(
        "partial-listing",
        &[symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1)],
        &[],
        &[file],
        true,
    );
    let root = fixture.root();
    git(root, &["init", "-q"]);
    for (path, text) in [("inside/a.rs", source), ("outside/b.rs", "pub fn beta() {}\n")] {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    git(root, &["add", "inside/a.rs", "outside/b.rs"]);
    git(root, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture"]);
    git(root, &["sparse-checkout", "set", "inside"]);

    let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None));
    for (command, args, handler, expected) in [
        ("files", vec![], &NavCliCommand as &dyn CliCommand, "a.rs"),
        ("grep", vec!["alpha"], &GrepCliCommand as &dyn CliCommand, "alpha"),
    ] {
        let request = CliCommandRequest {
            command: command.into(),
            args: args.into_iter().map(String::from).collect(),
            launch_dir: root.to_path_buf(),
            start: root.to_path_buf(),
            start_is_root: false,
            folder: None,
            glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)),
            env: Default::default(),
            stdin: None,
        };
        let answer = handler.answer(&CliCommandCall {
            status_registry: None,
            deadline: server_core::deadline::Deadline::unbounded(),
            not_read_in_time: Vec::new(),
            request: &request,
            index_root: root.to_path_buf(),
            projects: Arc::clone(&projects),
            layer_state: None,
            queue_place: None,
            index_built: None,
            rebuild_in_progress: false,
            fresh_sync: None,
            savings: None,
        });
        assert_eq!(answer.exit_code, 0, "{command}: {} {}", answer.stdout, answer.stderr);
        assert!(answer.stdout.contains(expected), "{command}: {}", answer.stdout);
        assert!(
            answer.stdout.contains(PARTIAL_INDEX_SIGN),
            "{command}: {}: the second answer at the same index state must reuse the first answer's read",
            answer.stdout
        );
        if command == "files" {
            git(root, &["sparse-checkout", "disable"]);
            assert!(
                !tool_support::folder::is_partial_folder(root),
                "a fresh read of the folder now says it is not partial"
            );
        }
    }
}
