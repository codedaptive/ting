use project_fake::FakeProject;

#[test]
fn childless_node_has_no_outline() {
    let project = FakeProject::new("/fixture");
    let node = search_api::contracts::definition();
    assert!(tool_node_details::container_outline(&project, &node).is_empty());
}
