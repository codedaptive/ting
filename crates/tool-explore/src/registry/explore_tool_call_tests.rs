// codechi:test rit
use serde_json::json;

use ::server_core::protocol::Tool;
use ::shared::test_repo::init_repo;
use ::shared::test_support::TempDir;
use crate::handlers::explore::explore_definition;
use crate::handlers::explore::handle_explore;
use ::tool_support::registry::index_root_fixture_tests::answer;
use ::tool_support::registry::index_root_fixture_tests::index_at;
use ::tool_support::registry::index_root_fixture_tests::open_table;
use ::tool_support::registry::index_root_fixture_tests::sentinel_kept;
use ::tool_support::registry::index_root_fixture_tests::sentinel_slot;
use ::tool_support::registry::index_root_fixture_tests::wire_call;
use ::tool_support::registry::index_root_fixture_tests::Form;
use ::tool_support::registry::index_root_fixture_tests::FORMS;
use super::explore_tool::ExploreTool;
use ::tool_support::registry::project_tool::ProjectTool;
fn explore() -> ExploreTool {
    ExploreTool { project: ProjectTool { name: "explore", definition: explore_definition, answer: handle_explore, worktree_notice: true } }
}

mod integration {
    use super::*;
    use ::server_core::allowlist::ToolAllowlist;
    use ::server_core::protocol::{FreshSync, FreshSyncError, SessionCall, ToolCall};
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;

    #[derive(Default)]
    struct RecordingSync(Mutex<Vec<PathBuf>>);

    impl FreshSync for RecordingSync {
        fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
            self.0.lock().unwrap().push(root.to_path_buf());
            std::fs::remove_file(root.join("pending.rs")).unwrap();
            Ok(1)
        }
    }

    fn fresh_fixture() -> (TempDir, PathBuf, ToolCall, ExploreTool) {
        let tmp = TempDir::new("explore-fresh-route");
        let root = tmp.path.clone();
        index_at(&root, &[]);
        std::fs::write(root.join("pending.rs"), "fn pending() {}\n").unwrap();
        let call = wire_call(&root, &root, json!({"query": "needle", "fresh": true}), &open_table());
        (tmp, root, call, explore())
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
}

#[test]
fn the_adapter_keeps_the_registered_name_and_definition() {
    let tool = explore();
    assert_eq!(tool.name(), "explore");
    let mut expected = explore_definition();
    let properties = expected["inputSchema"]["properties"].as_object_mut().unwrap();
    properties.insert("fresh".into(), json!({"type":"boolean", "description":"Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line."}));
    properties.insert("checkpoint".into(), json!({"type":"boolean", "description":"End the answer with a Checkpoint line (git HEAD, hash of uncommitted changes, files the index has not caught up with) without waiting."}));
    assert_eq!(tool.definition(), expected);
}

#[test]
fn rit_tools_index_root_explore_answers_from_the_worktrees_own_index_in_every_form() {
    let tmp = TempDir::new("index-root-explore-own");
    let repo = init_repo(&tmp.join("repo"));
    index_at(&repo, &["root.rs"]);
    index_at(&repo.join("src"), &["inner.rs"]);
    let path = repo.join("src/deep/missing");
    for form in FORMS {
        let projects = open_table();
        let slot = sentinel_slot();
        let request = wire_call(&path, &repo, json!({"query": "root"}), &projects);
        let result = answer(&explore(), form, &request, &slot);
        assert!(!result.content[0].text.starts_with("The project at"), "{form:?}");
        assert_eq!(projects.roots(), [repo.clone()], "{form:?}");
        assert!(sentinel_kept(&slot), "{form:?}");
    }
}

#[test]
fn rit_tools_index_root_explore_refuses_an_ancestor_above_a_nested_repository_only_for_a_trusted_builder() {
    let tmp = TempDir::new("index-root-explore-nested");
    let outer = init_repo(&tmp.join("outer"));
    index_at(&outer, &["outer.rs"]);
    let inner = init_repo(&outer.join("inner"));
    let path = inner.join("src/missing");
    for form in [Form::Bare, Form::Session { has_builder: false }] {
        let projects = open_table();
        let request = wire_call(&path, &outer, json!({"query": "outer"}), &projects);
        answer(&explore(), form, &request, &sentinel_slot());
        assert_eq!(projects.roots(), [outer.clone()], "{form:?}");
    }
    let projects = open_table();
    let request = wire_call(&path, &outer, json!({"query": "outer"}), &projects);
    let result = answer(&explore(), Form::Session { has_builder: true }, &request, &sentinel_slot());
    assert!(
        result.content[0]
            .text
            .starts_with(&format!("The project at {} isn't indexed", path.display())),
        "{}",
        result.content[0].text
    );
    assert!(projects.roots().is_empty());
}

#[test]
fn rit_tools_index_root_explore_wire_keys_named_like_the_trusted_flag_choose_nothing() {
    let tmp = TempDir::new("index-root-explore-forged");
    let outer = init_repo(&tmp.join("outer"));
    index_at(&outer, &["outer.rs"]);
    let inner = init_repo(&outer.join("inner"));
    let path = inner.join("src/missing");
    let projects = open_table();
    let forged_true = json!({"query": "outer", "has_builder": true, "builder": true});
    let request = wire_call(&path, &outer, forged_true, &projects);
    answer(&explore(), Form::Session { has_builder: false }, &request, &sentinel_slot());
    assert_eq!(projects.roots(), [outer.clone()]);
    let projects = open_table();
    let forged_false = json!({"query": "outer", "has_builder": false, "builder": false});
    let request = wire_call(&path, &outer, forged_false, &projects);
    let slot = sentinel_slot();
    let result = answer(&explore(), Form::Session { has_builder: true }, &request, &slot);
    assert!(
        result.content[0]
            .text
            .starts_with(&format!("The project at {} isn't indexed", path.display())),
        "{}",
        result.content[0].text
    );
    assert!(projects.roots().is_empty());
    assert!(sentinel_kept(&slot));
}
