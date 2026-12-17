use shared_model::{Node, NodeKind};
use graph_reader::contracts::rows::t_node;
use graph_data::GraphError;
use tool_protocol::ProjectHandle;
use tool_explore_flow::ExploreFlow;
use tool_explore_narrative::*;
use explore_fixtures::indexed_source;
#[test]
fn empty_narrative_propagates_pending_errors() {
    let project = project_fake::FakeProject::new("/fixture");
    project.record_error(GraphError::ReadOnly);
    assert!(build_flow_narrative(&project, &mut ExploreFlow::default(), None, false).is_err());
}
#[test]
fn the_narrative_forwards_the_trusted_capability_to_runtime_boundaries() {
    let node = Node { file_path: "a.ts".into(), end_line: 3, ..t_node("alpha", NodeKind::Function) };
    let tree = indexed_source(&node, explore_fixtures::DYNAMIC_SOURCE);
    let mut project = project_fake::FakeProject::with_rows(&tree.dir.path, &tree.rows()).unwrap();
    project.sources.insert(tree.path, tree.text, tree.record.modified_at);
    let flow = || ExploreFlow {
        tokens: vec!["alpha".into(), "other".into()],
        named: vec![node.clone()],
        ..Default::default()
    };
    let unlisted = build_flow_narrative(&project, &mut flow(), None, false).unwrap();
    let listed = build_flow_narrative(&project, &mut flow(), None, true).unwrap();
    assert!(unlisted.contains("**Dynamic boundaries"));
    assert!(!unlisted.contains("or node"));
    assert!(listed.contains("explore or node on a candidate;"));
    assert_eq!(listed, unlisted.replace("explore on a candidate", "explore or node on a candidate"));
}
