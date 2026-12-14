use project_fake::FakeProject;

#[test]
fn empty_request_names_the_required_query() {
    let project = FakeProject::new("/fixture");
    let answer = tool_explore_controller::handle_explore(&project, &Default::default(), None);
    assert!(answer.content[0].text.contains("query"), "{:?}", answer.content);
}
