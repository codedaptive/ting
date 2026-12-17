// codechi:test rit
use super::grep_definition::grep_definition;
use super::grep_tool::GrepTool;
use super::grep_tool_call::answer_from_nearest;
use super::handle_grep::handle_grep;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::OpenProjects;
use ::server_core::projects::ProjectOpener;
use ::server_core::projects::ProjectOpenerIn;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::shared::test_repo::init_repo;
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::location::database_path_in;
use ::store::Store;
use ::tool_support::project::open_indexed_project;
use ::tool_support::project::open_indexed_project_in;
use ::tool_support::registry::ProjectTool;
use serde_json::json;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[test]
fn grep_definition_includes_answer_checkpoint_properties() {
    let tool = GrepTool {
        project: ProjectTool {
            name: "grep",
            definition: grep_definition,
            answer: handle_grep,
            worktree_notice: true,
        },
    };
    let mut expected = grep_definition();
    let properties = expected["inputSchema"]["properties"]
        .as_object_mut()
        .unwrap();
    properties.insert("fresh".into(), json!({"type":"boolean", "description":"Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line."}));
    properties.insert("checkpoint".into(), json!({"type":"boolean", "description":"End the answer with a Checkpoint line (git HEAD, hash of uncommitted changes, files the index has not caught up with) without waiting."}));
    assert_eq!(tool.definition(), expected);
}

#[test]
fn rit_nearest_sensitive_root_returns_unprefixed_error() {
    let tmp = TempDir::new("grep-sensitive-nearest");
    let outer = tmp.join("outer");
    let nearest = outer.join("nested");
    std::fs::create_dir_all(&nearest).unwrap();
    for root in [&outer, &nearest] {
        Store::open_writer(&database_path(root))
            .unwrap()
            .close()
            .unwrap();
    }
    let project = ::tool_support::project::IndexedProject::open(&outer).unwrap();
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: nearest.join("missing"),
        focus: vec![],
        args: json!({"pattern": "needle"}).as_object().unwrap().clone(),
        anchor: RepoAnchor {
            launch_dir: outer.clone(),
            root: outer,
            common_dir: None,
        },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let result = answer_from_nearest(&call, &project, &call.args, None, None, None, |path| {
        (path == nearest).then(|| "chosen nearest root is sensitive".to_string())
    });
    assert!(result.is_error, "{}", result.content[0].text);
    assert_eq!(result.content[0].text, "chosen nearest root is sensitive");
}

#[test]
fn answer_from_nearest_picks_and_opens_in_the_calls_data_folder() {
    assert!(
        std::env::var_os("CCTING_DIR").is_none(),
        "run with CCTING_DIR unset: the server's own data folder is read from it"
    );
    let tmp = TempDir::new("grep-call-folder");
    // `outer` holds an index in the default folder, `outer/nested` one only in the folder named `cli-data`, and
    // the passed project is a third root, so each row's open of the nearest root is recorded.
    let outer = tmp.join("outer");
    let nested = outer.join("nested");
    let passed = tmp.join("passed");
    for dir in [&nested, &passed] {
        std::fs::create_dir_all(dir).unwrap();
    }
    for db in [database_path_in(&outer, None), database_path_in(&passed, None), database_path_in(&nested, Some("cli-data"))] {
        Store::open_writer(&db).unwrap().close().unwrap();
    }
    let project = ::tool_support::project::IndexedProject::open_in(&passed, None).unwrap();
    // (row, cli_index_root, cli_folder, the opens recorded as "opener root[ folder]").
    let rows: [(&str, Option<&Path>, Option<&str>, &[&str]); 2] = [
        ("folder without a cli root", None, Some("cli-data"), &["default outer"]),
        ("cli root with a named folder", Some(&nested), Some("cli-data"), &["in outer/nested cli-data"]),
    ];
    let mut failures = Vec::new();
    for (row, cli_root, cli_folder, expected) in rows {
        let opens = Arc::new(Mutex::new(Vec::<String>::new()));
        let (log, log_in, base, base_in) = (opens.clone(), opens.clone(), tmp.path.clone(), tmp.path.clone());
        let opener: ProjectOpener = Arc::new(move |root| {
            log.lock().unwrap().push(format!("default {}", root.strip_prefix(&base).unwrap().display()));
            open_indexed_project(root)
        });
        let opener_in: ProjectOpenerIn = Arc::new(move |root, name| {
            log_in.lock().unwrap().push(format!("in {} {name}", root.strip_prefix(&base_in).unwrap().display()));
            open_indexed_project_in(root, Some(name))
        });
        let call = ToolCall {
            project_path: nested.join("missing"),
            focus: vec![],
            args: json!({"pattern": "needle"}).as_object().unwrap().clone(),
            anchor: RepoAnchor { launch_dir: outer.clone(), root: outer.clone(), common_dir: None },
            projects: Arc::new(OpenProjects::new(opener, None).with_opener_in(opener_in)),
        };
        let result = answer_from_nearest(&call, &project, &call.args, None, cli_root, cli_folder, |_| None);
        let recorded = opens.lock().unwrap().clone();
        if result.is_error || recorded != expected {
            failures.push(format!("{row}: expected opens {expected:?}, got {recorded:?} answering {:?}", result.content[0].text));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

mod integration {
    use super::*;
    use ::server_core::protocol::{FreshSync, FreshSyncError};
    use ::store::StoreBatch;
    use std::path::{Path, PathBuf};

    #[derive(Default)]
    struct RecordingSync(Mutex<Vec<PathBuf>>);

    impl FreshSync for RecordingSync {
        fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
            self.0.lock().unwrap().push(root.to_path_buf());
            std::fs::remove_file(root.join("pending.rs")).unwrap();
            Ok(1)
        }
    }

    fn fresh_fixture() -> (TempDir, PathBuf, ToolCall, GrepTool) {
        let tmp = TempDir::new("grep-fresh-route");
        let root = tmp.path.clone();
        let writer = Store::open_writer(&database_path(&root)).unwrap();
        writer.finish_index_job(&StoreBatch::default(), &[], 1_000).unwrap();
        writer.close().unwrap();
        std::fs::write(root.join("pending.rs"), "fn pending() {}\n").unwrap();
        let opener: ProjectOpener = Arc::new(open_indexed_project);
        let call = ToolCall {
            project_path: root.clone(),
            focus: vec![],
            args: json!({"pattern": "needle", "fresh": true})
                .as_object()
                .unwrap()
                .clone(),
            anchor: RepoAnchor {
                launch_dir: root.clone(),
                root: root.clone(),
                common_dir: None,
            },
            projects: Arc::new(OpenProjects::new(opener, None)),
        };
        let tool = GrepTool {
            project: ProjectTool {
                name: "grep",
                definition: grep_definition,
                answer: handle_grep,
                worktree_notice: true,
            },
        };
        (tmp, root, call, tool)
    }

    #[test]
    fn rit_tool_fresh_route_session_syncs_index_root() {
        let (_tmp, root, call, tool) = fresh_fixture();
        let sync = RecordingSync::default();
        let slot = Mutex::new(None);
        let allowlist = ToolAllowlist::default();
        let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);

        let result = tool.call_in_session(&call, &session).unwrap();

        assert!(!result.is_error, "{}", result.content[0].text);
        assert_eq!(*sync.0.lock().unwrap(), vec![root]);
        let last = result.content[0].text.lines().last().unwrap();
        assert!(
            last.starts_with("Checkpoint:") && last.contains("fresh=yes"),
            "{last}"
        );
    }

    #[test]
    fn rit_tool_fresh_route_bare_call_reports_read_only() {
        let (_tmp, _root, call, tool) = fresh_fixture();

        let result = tool.call(&call).unwrap();

        assert!(!result.is_error, "{}", result.content[0].text);
        assert!(result.content[0].text.ends_with("Note: the index could not be synced (this session holds the index read-only); 1 file is pending, and this answer may not reflect them."), "{}", result.content[0].text);
    }
}

#[test]
fn rit_bare_call_and_builder_session_use_their_own_index_selection() {
    let tmp = TempDir::new("grep-builder-selection");
    let outer = init_repo(&tmp.join("outer"));
    Store::open_writer(&database_path(&outer))
        .unwrap()
        .close()
        .unwrap();
    let inner = init_repo(&outer.join("inner"));
    let path = inner.join("src/missing");
    let tool = GrepTool {
        project: ProjectTool {
            name: "grep",
            definition: grep_definition,
            answer: handle_grep,
            worktree_notice: true,
        },
    };
    for builder in [None, Some(false), Some(true)] {
        let opener: ProjectOpener = Arc::new(open_indexed_project);
        let projects = Arc::new(OpenProjects::new(opener, None));
        let call = ToolCall {
            project_path: path.clone(),
            focus: vec![],
            args: json!({"pattern":"("}).as_object().unwrap().clone(),
            anchor: RepoAnchor {
                launch_dir: outer.clone(),
                root: outer.clone(),
                common_dir: None,
            },
            projects: projects.clone(),
        };
        let slot = Mutex::new(None);
        let allowlist = ToolAllowlist::default();
        let result = match builder {
            None => tool.call(&call),
            Some(has_builder) => {
                tool.call_in_session(&call, &SessionCall::new(&slot, has_builder, &allowlist))
            }
        }
        .unwrap();
        if builder == Some(true) {
            assert!(result.content[0]
                .text
                .starts_with(&format!("The project at {} isn't indexed", path.display())));
            assert!(projects.roots().is_empty());
        } else {
            assert_eq!(projects.roots(), [outer.clone()]);
            assert!(result.content[0].text.contains("invalid pattern"));
        }
    }
}
