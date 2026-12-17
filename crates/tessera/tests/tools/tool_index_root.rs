// codechi:test rit
//! Index-root selection through registered tools over indexes written by sync's `index_repo`: repository and
//! subproject indexes are exercised through bare `Tool::call` and session `Tool::call_in_session` entries.
//! The selection matrix over hand-written indexes is in the registry's unit tests.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::OpenProjects;
use ::server_core::projects::ProjectOpener;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::Store;
use ::index::index_repo;
use ::index::IndexOptions;
use ::tool_support::project::open_indexed_project;
use ::cli::registry::tool_registry;
use ::search::search::corpus::SearchWriter;

#[derive(Clone, Copy, Debug)]
enum Form {
    Bare,
    Session { has_builder: bool },
}

const FORMS: [Form; 3] = [
    Form::Bare,
    Form::Session { has_builder: false },
    Form::Session { has_builder: true },
];

const TOOLS: [&str; 2] = ["files", "explore"];

/// A git repository at `dir` (created when missing), with no commit: only its `.git` marks it.
fn git_init(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    let status = Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .status()
        .unwrap();
    assert!(status.success());
}

/// Write `files` (path, text) under `dir`, then index `dir` with the sync's `index_repo`, one thread.
fn index_dir(dir: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let full = dir.join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, text).unwrap();
    }
    let db = database_path(dir);
    let store = Store::open_writer(&db).unwrap();
    let mut sidecar = SearchWriter::open(&db).unwrap();
    let options = IndexOptions {
        threads: 1,
        ..IndexOptions::default()
    };
    let result = index_repo(dir, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap();
    assert!(result.success);
    store.close().unwrap();
}

fn open_table() -> Arc<OpenProjects> {
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    Arc::new(OpenProjects::new(opener, None))
}

/// `tool`'s answer to a call on `path` from a session anchored at `anchor`, reached in `form`.
fn answer(
    tool: &str,
    form: Form,
    path: &Path,
    anchor: &Path,
    args: Value,
    projects: &Arc<OpenProjects>,
) -> ToolResult {
    let Value::Object(args) = args else {
        panic!("not an object")
    };
    let call = ToolCall {
        project_path: path.to_path_buf(),
        focus: Vec::new(),
        args,
        anchor: RepoAnchor {
            launch_dir: anchor.to_path_buf(),
            root: anchor.to_path_buf(),
            common_dir: None,
        },
        projects: projects.clone(),
    };
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let registry = tool_registry();
    let tool = registry.get(tool).expect("the tool is registered");
    let answered = match form {
        Form::Bare => tool.call(&call),
        Form::Session { has_builder } => tool.call_in_session(
            &call,
            &SessionCall::new(&slot, has_builder, &allowlist),
        ),
    };
    answered.expect("the call answers")
}

#[test]
fn rit_a_worktree_answers_from_its_own_index_not_a_subproject_index_in_every_form() {
    let tmp = TempDir::new("tool-index-root-own");
    let repo = tmp.join("repo");
    git_init(&repo);
    index_dir(&repo, &[("root.rs", "fn root() {}\n")]);
    index_dir(&repo.join("src"), &[("inner.rs", "fn inner() {}\n")]);
    let path = repo.join("src/deep/missing");
    for tool in TOOLS {
        for form in FORMS {
            let projects = open_table();
            let result = answer(tool, form, &path, &repo, json!({"query": "root"}), &projects);
            let text = &result.content[0].text;
            if tool == "files" {
                assert!(text.contains("root.rs") && !text.contains("inner.rs"), "{form:?}: {text}");
            }
            assert_eq!(projects.roots(), [repo.clone()], "{tool} {form:?}");
        }
    }
}

#[test]
fn rit_a_trusted_builder_session_refuses_an_index_above_a_nested_repository_and_opens_nothing() {
    let tmp = TempDir::new("tool-index-root-nested");
    let outer = tmp.join("outer");
    git_init(&outer);
    index_dir(&outer, &[("outer.rs", "fn outer() {}\n")]);
    let inner = outer.join("inner");
    git_init(&inner);
    let path = inner.join("src/missing");
    for tool in TOOLS {
        for form in FORMS {
            let projects = open_table();
            let result = answer(tool, form, &path, &outer, json!({"query": "outer"}), &projects);
            let text = &result.content[0].text;
            if matches!(form, Form::Session { has_builder: true }) {
                assert!(
                    text.starts_with(&format!("The project at {} isn't indexed", path.display())),
                    "{tool} {form:?}: {text}"
                );
                assert!(projects.roots().is_empty(), "{tool} {form:?}");
            } else {
                assert_eq!(projects.roots(), [outer.clone()], "{tool} {form:?}");
            }
        }
    }
}
