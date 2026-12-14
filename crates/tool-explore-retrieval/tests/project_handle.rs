use project_fake::FakeProject;

#[test]
fn blank_query_keeps_no_roots() {
    let project = FakeProject::new("/fixture");
    let result = tool_explore_retrieval::find_relevant_context(&project, "  ", &Default::default()).unwrap();
    assert!(result.subgraph.roots.is_empty());
    assert!(!result.low_confidence);
}
