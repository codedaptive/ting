//! Registered tools honor a CLI-chosen index rather than selecting another root. The worktree notice is skipped on it,
//! but `status` still prints its own worktree warning.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use ::cli_registry::tool_registry;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::search_writer::SearchWriter;
use ::server_core_allowlist::allowlist::ToolAllowlist;
use ::root_api::RepoAnchor;
use ::server_core_projects::projects::{OpenProjects, ProjectOpener};
use ::tool_protocol::{SessionCall, ToolCall};
use ::shared::test_support::TempDir;
use ::store_location::database_path;
use ::store_handle::Store;
use ::tool_support_project::open_indexed_project;
use serde_json::{json, Value};

fn git(dir: &Path, args: &[&str]) {
    assert!(Command::new("git")
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .status()
        .unwrap()
        .success());
}

fn index(dir: &Path) {
    let db = database_path(dir);
    let store = Store::open_writer(&db).unwrap();
    let mut sidecar = SearchWriter::open(&db).unwrap();
    assert!(
        index_repo(
            dir,
            &store,
            &IndexOptions {
                threads: 1,
                ..IndexOptions::default()
            },
            &mut sidecar,
            &mut |_| {},
            None,
        )
        .unwrap()
        .success
    );
    store.close().unwrap();
}

#[derive(Clone, Copy, Debug)]
enum Form {
    Bare,
    Session,
    CliRoot,
}

fn answer(
    tool: &str,
    form: Form,
    path: &Path,
    anchor: &Path,
    cli_root: &Path,
    args: Value,
) -> String {
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: path.to_path_buf(),
        focus: vec![],
        args: args.as_object().unwrap().clone(),
        anchor: RepoAnchor {
            launch_dir: anchor.to_path_buf(),
            root: anchor.to_path_buf(),
            common_dir: None,
        },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let registry = tool_registry();
    let tool = registry.get(tool).unwrap();
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, false, &allowlist);
    let result = match form {
        Form::Bare => tool.call(&call),
        Form::Session => tool.call_in_session(&call, &session),
        Form::CliRoot => tool.call_in_session(&call, &session.with_cli_index_root(cli_root)),
    }
    .unwrap();
    assert!(!result.is_error, "{form:?}: {}", result.content[0].text);
    result.content[0].text.clone()
}

fn linked_worktree(main: &Path) -> PathBuf {
    fs::create_dir_all(main).unwrap();
    git(main, &["init", "-q"]);
    fs::write(main.join("main.ts"), "export const main = 1;\n").unwrap();
    git(main, &["add", "main.ts"]);
    git(
        main,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
    );
    index(main);
    let linked = main.join("linked");
    git(
        main,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "linked",
            linked.to_str().unwrap(),
        ],
    );
    linked
}

mod answers;
use answers::*;

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        zit_answer_call_answers_from_the_cli_root_with_no_worktree_notice,
        zit_status_keeps_its_worktree_warning_on_a_cli_root,
        zit_grep_answers_from_the_cli_root,
    );
}
