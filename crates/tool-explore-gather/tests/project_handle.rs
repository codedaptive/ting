use project_fake::FakeProject;

#[test]
fn method_without_an_owner_is_not_an_interface_member() {
    let project = FakeProject::new("/fixture");
    let mut node = search_api::contracts::definition();
    node.kind = shared::NodeKind::Method;
    assert!(!tool_explore_gather::is_interface_owned_member(&project, &node));
}
