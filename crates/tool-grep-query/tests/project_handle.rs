use project_fake::FakeProject;

#[test]
fn empty_request_names_the_required_pattern() {
    let project = FakeProject::new("/fixture");
    let answer = tool_grep_query::handle_grep(&project, &Default::default(), None);
    assert!(answer.content[0].text.contains("pattern"), "{:?}", answer.content);
}
