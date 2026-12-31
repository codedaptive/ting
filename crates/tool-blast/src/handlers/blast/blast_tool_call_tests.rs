// codechi:test rit
use super::{blast_definition, handle_blast, BlastTool};
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{SessionCall, Tool, ToolCall};
use ::shared::test_repo::init_repo;
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::Store;
use ::tool_support::project::open_indexed_project;
use ::tool_support::registry::ProjectTool;
use serde_json::json;
use std::sync::{Arc, Mutex};

#[test]
fn blast_tool_name_is_blast() {
    let tool = BlastTool {
        project: ProjectTool {
            name: "blast",
            definition: blast_definition,
            answer: handle_blast,
            worktree_notice: true,
        },
    };
    assert_eq!(tool.name(), "blast");
}

#[test]
fn blast_definition_includes_answer_checkpoint_properties() {
    let tool = BlastTool {
        project: ProjectTool {
            name: "blast",
            definition: blast_definition,
            answer: handle_blast,
            worktree_notice: true,
        },
    };
    let mut expected = blast_definition();
    let properties = expected["inputSchema"]["properties"].as_object_mut().unwrap();
    properties.insert("fresh".into(), json!({"type":"boolean", "description":"Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line."}));
    properties.insert("checkpoint".into(), json!({"type":"boolean", "description":"End the answer with a Checkpoint line (git HEAD, hash of uncommitted changes, files the index has not caught up with) without waiting."}));
    assert_eq!(tool.definition(), expected);
}

// Real git repositories and a real store: integration.
mod integration {
    use super::*;
    use ::server_core::protocol::{FreshSync, FreshSyncError};
    use ::shared::test_repo::git;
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

    fn fresh_fixture() -> (TempDir, PathBuf, ToolCall, BlastTool) {
        let tmp = TempDir::new("blast-fresh-route");
        let root = tmp.path.clone();
        git(&root, &["init", "-q"]);
        git(&root, &["commit", "--allow-empty", "-q", "-m", "init"]);
        let writer = Store::open_writer(&database_path(&root)).unwrap();
        writer.finish_index_job(&StoreBatch::default(), &[], 1_000).unwrap();
        writer.close().unwrap();
        std::fs::write(root.join("pending.rs"), "fn pending() {}\n").unwrap();
        let opener: ProjectOpener = Arc::new(open_indexed_project);
        let call = ToolCall {
            project_path: root.clone(),
            focus: vec![],
            args: json!({"base": "HEAD", "fresh": true}).as_object().unwrap().clone(),
            anchor: RepoAnchor { launch_dir: root.clone(), root: root.clone(), common_dir: None },
            projects: Arc::new(OpenProjects::new(opener, None)),
        };
        let tool = BlastTool { project: ProjectTool {
            name: "blast", definition: blast_definition, answer: handle_blast, worktree_notice: true,
        }};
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
        assert!(last.starts_with("Checkpoint:") && last.contains("fresh=yes"), "{last}");
    }

    #[test]
    fn rit_tool_fresh_route_bare_call_reports_read_only() {
        let (_tmp, _root, call, tool) = fresh_fixture();

        let result = tool.call(&call).unwrap();

        assert!(!result.is_error, "{}", result.content[0].text);
        assert!(result.content[0].text.ends_with("Note: the index could not be synced (this session holds the index read-only); 1 file is pending, and this answer may not reflect them."), "{}", result.content[0].text);
    }

    #[test]
    fn rit_blast_bare_call_and_builder_session_use_their_own_index_selection() {
        let tmp = TempDir::new("blast-builder-selection");
        let outer = init_repo(&tmp.join("outer"));
        Store::open_writer(&database_path(&outer))
            .unwrap()
            .close()
            .unwrap();
        let inner = init_repo(&outer.join("inner"));
        let path = inner.join("src/missing");
        let tool = BlastTool {
            project: ProjectTool {
                name: "blast",
                definition: blast_definition,
                answer: handle_blast,
                worktree_notice: true,
            },
        };
        for builder in [None, Some(false), Some(true)] {
            let opener: ProjectOpener = Arc::new(open_indexed_project);
            let projects = Arc::new(OpenProjects::new(opener, None));
            let call = ToolCall {
                project_path: path.clone(),
                focus: vec![],
                args: json!({}).as_object().unwrap().clone(),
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
                Some(has_builder) => tool.call_in_session(
                    &call,
                    &SessionCall::new(&slot, has_builder, &allowlist),
                ),
            }
            .unwrap();
            if builder == Some(true) {
                assert!(result.content[0]
                    .text
                    .starts_with(&format!("The project at {} isn't indexed", path.display())));
                assert!(projects.roots().is_empty());
            } else {
                assert_eq!(projects.roots(), [outer.clone()]);
            }
        }
    }
}
