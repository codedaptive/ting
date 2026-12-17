use shared_model::{Node, NodeKind};
use graph_reader::contracts::rows::t_node;
use graph_data::GraphError;
use tool_protocol::ProjectHandle;
use tool_explore_boundaries::*;
use explore_fixtures::indexed_source;
#[test]
fn no_boundary_scan_does_not_hide_a_pending_index_failure() {
    let project = project_fake::FakeProject::new("/fixture");
    project.record_error(GraphError::ReadOnly);
    assert!(build_dynamic_boundaries(&project, &[], &[], None, false).is_err());
}
#[test]
fn the_trusted_listed_flag_alone_adds_the_node_followup_to_the_dynamic_hint() {
    let node = Node { file_path: "a.ts".into(), end_line: 3, ..t_node("alpha", NodeKind::Function) };
    let tree = indexed_source(&node, explore_fixtures::DYNAMIC_SOURCE);
    let mut project = project_fake::FakeProject::with_rows(&tree.dir.path, &tree.rows()).unwrap();
    project.sources.insert(tree.path, tree.text, tree.record.modified_at);
    let unlisted = build_dynamic_boundaries(&project, &[node.clone()], &[], None, false).unwrap();
    let listed = build_dynamic_boundaries(&project, &[node], &[], None, true).unwrap();
    assert!(unlisted.contains("To follow it, run explore on a candidate;"));
    assert!(!unlisted.contains("or node"));
    assert_eq!(listed, unlisted.replace("explore on a candidate", "explore or node on a candidate"));
}
