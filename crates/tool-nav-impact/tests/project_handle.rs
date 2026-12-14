use project_fake::FakeProject;

#[test]
fn empty_request_names_the_required_symbol() {
    let project = FakeProject::new("/fixture");
    let answer = tool_nav_impact::impact::handle_impact(&project, &Default::default(), None);
    assert!(answer.content[0].text.contains("symbol"), "{:?}", answer.content);
}
