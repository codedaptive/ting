//! The grep adapter reopens the nearest index after ordinary worktree admission.
use serde_json::json;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};
use ::server_core_allowlist::allowlist::ToolAllowlist;
use ::root_api::RepoAnchor;
use ::server_core_projects::projects::OpenProjects;
use ::server_core_projects::projects::ProjectOpener;
use ::tool_protocol::SessionCall;
use ::tool_protocol::ToolCall;
use ::shared::test_support::TempDir;
use ::store_location::database_path;
use ::store_handle::Store;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::tool_support_project::open_indexed_project;
use ::cli_registry::tool_registry;
use ::search_writer::SearchWriter;

fn index(root: &Path) {
    let db = database_path(root);
    let store = Store::open_writer(&db).unwrap();
    let mut sidecar = SearchWriter::open(&db).unwrap();
    assert!(
        index_repo(
            root,
            &store,
            &IndexOptions {
                threads: 1,
                ..IndexOptions::default()
            },
            &mut sidecar,
            &mut |_| {},
            None
        )
        .unwrap()
        .success
    );
    store.close().unwrap();
}

fn rit_nested_subproject_uses_nearest_index_in_bare_and_session_calls() {
    let tmp = TempDir::new("grep-nearest-index");
    let root = tmp.join("repo");
    fs::create_dir_all(root.join("sub")).unwrap();
    assert!(Command::new("git")
        .args(["init", "-q"])
        .current_dir(&root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .status()
        .unwrap()
        .success());
    fs::write(
        root.join("root.ts"),
        "export const root = 'sharedneedle';\n",
    )
    .unwrap();
    fs::write(
        root.join("sub/inner.ts"),
        "export const inner = 'sharedneedle';\n",
    )
    .unwrap();
    index(&root);
    index(&root.join("sub"));
    for builder in [None, Some(false), Some(true)] {
        let opener: ProjectOpener = Arc::new(open_indexed_project);
        let projects = Arc::new(OpenProjects::new(opener, None));
        let call = ToolCall {
            project_path: root.join("sub/deep/missing"),
            focus: vec![],
            args: json!({"pattern":"sharedneedle"})
                .as_object()
                .unwrap()
                .clone(),
            anchor: RepoAnchor {
                launch_dir: root.clone(),
                root: root.clone(),
                common_dir: None,
            },
            projects,
        };
        let registry = tool_registry();
        let tool = registry.get("grep").expect("grep registered");
        let slot = Mutex::new(None);
        let allowlist = ToolAllowlist::default();
        let result = match builder {
            None => tool.call(&call),
            Some(has_builder) => tool.call_in_session(
                &call,
                &SessionCall::new(&slot, has_builder, &allowlist),
            ),
        }
        .unwrap();
        assert!(!result.is_error, "{}", result.content[0].text);
        let answer = &result.content[0].text;
        assert!(
            answer.contains("inner.ts") && !answer.contains("root.ts"),
            "{builder:?}: {answer}"
        );
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_nested_subproject_uses_nearest_index_in_bare_and_session_calls,
    );
}

#[cfg(unix)]
#[test]
fn pre_epoch_source_and_index_agree() {
    use std::time::{Duration, UNIX_EPOCH};

    let tmp = TempDir::new("grep-early-mtime");
    let path = tmp.join("early.rs");
    fs::write(&path, "fn early() {}\n").unwrap();
    let early = UNIX_EPOCH - Duration::from_secs(1);
    fs::OpenOptions::new().write(true).open(&path).unwrap().set_modified(early).unwrap();
    assert!(fs::metadata(&path).unwrap().modified().unwrap() < UNIX_EPOCH);
    index(&tmp.path);
    let project = open_indexed_project(&tmp.path).unwrap();
    let row = project.graph().file_by_path("early.rs").unwrap().unwrap();
    assert_eq!(row.modified_at, 0);
    assert_eq!(project.sources().stat(&path).unwrap().modified_at, row.modified_at);
}
