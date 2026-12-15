use cli_hook_api::HookIndex;
use cli_host_hook_index::IndexedHookIndex;
use project_fake::FakeProject;
use search_api::SegmentMatch;
use shared_model::NodeKind;
use shared::PROGRAM_NAME;
use std::path::Path;
use std::sync::Arc;

fn opened() -> IndexedHookIndex {
    let nodes = [project_fake::node("id", "OrderStateMachine", "class", "typescript", "orders.ts", 2)];
    let rows = graph_data::StoreBatch { nodes: &nodes, ..Default::default() };
    let project = Arc::new(FakeProject::with_rows("/main", &rows).unwrap());
    IndexedHookIndex {
        project,
        mismatch: |project, cwd| (cwd != project.root()).then(|| graph_data::WorktreeIndexMismatch {
            worktree_root: cwd.into(), index_root: project.root().into(),
        }),
        explore: |project, args, mismatch| {
            assert!(project.take_error().is_none());
            if let Some(m) = mismatch { assert_eq!(m.index_root, project.root()); }
            project.record_error(graph_data::GraphError::ReadOnly);
            tool_protocol::ToolResult::text(format!("**Exploration: {}**", args["query"].as_str().unwrap()))
        },
    }
}

#[test]
fn rit_segment_vocab_usable_is_false_on_an_empty_vocab_and_true_on_a_built_one() {
    let populated = opened();
    let empty = IndexedHookIndex { project: Arc::new(FakeProject::new("/empty")), ..opened() };
    for (index, expected) in [(empty, false), (populated, true)] {
        assert_eq!(index.segment_vocab_usable(), expected);
        assert_eq!(index.project.search().is_name_segment_vocab_empty().unwrap(), !expected);
        Box::new(index).close();
    }
}

#[test]
fn zit_has_symbol_leaves_the_graph_error_slot_empty() {
    let index = Box::new(opened());
    index.project.record_error(graph_data::GraphError::ReadOnly);
    assert!(index.has_symbol("OrderStateMachine"));
    assert!(index.project.take_error().is_none());
    index.close();
}

#[test]
fn rit_segment_matches_name_the_class_for_its_words_and_nothing_for_unrelated_words() {
    let index = Box::new(opened());
    let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let matches = index.segment_matches(&words(&["state", "machine"]));
    let expected =
        SegmentMatch { name: "OrderStateMachine".into(), kind: NodeKind::Class, file_path: "orders.ts".into(), start_line: 2 };
    assert!(matches.contains(&expected), "{matches:?}");
    assert_eq!(index.segment_matches(&words(&["inventory", "warehouse"])), vec![]);
    index.close();
}

/// An error left on the shared project before the call does not turn this explore into an error, and none is
/// left after it.
#[test]
fn zit_qwmqmrxu_an_earlier_graph_error_is_cleared_before_explore() {
    let index = Box::new(opened());
    index.project.record_error(graph_data::GraphError::ReadOnly);
    let answer = index.explore("how does submitOrder reach transition?", Path::new("/main"));
    assert!(!answer.is_error, "{}", answer.text);
    assert!(answer.text.contains("**Exploration: how does submitOrder reach transition?**"), "{}", answer.text);
    assert!(index.project.take_error().is_none());
    index.close();
}

#[test]
fn rit_explore_from_another_worktree_starts_with_the_worktree_notice() {
    let main = Path::new("/main");
    let worktree = Path::new("/linked");
    let index = Box::new(opened());
    let answer = index.explore("how does submitOrder reach transition?", &worktree);
    let notice = format!(
        "⚠ Ting results below come from a different git worktree ({}), not where you're working ({}) — they \
         may reflect another branch, and symbols changed only here are missing. Run \"{PROGRAM_NAME} init -i\" here for a \
         worktree-local index.\n\n",
        main.display(),
        worktree.display()
    );
    assert!(!answer.is_error, "{}", answer.text);
    assert!(answer.text.starts_with(&notice), "{}", answer.text);
    assert!(answer.text[notice.len()..].contains("**Exploration: how does submitOrder reach transition?**"), "{}", answer.text);
    index.close();
}
