use project_fake::FakeProject;

#[test]
fn empty_request_reports_the_open_index() {
    let project = FakeProject::new("/fixture");
    let answer = tool_suspects_handler::handlers::suspects::handle_suspects(&project, &Default::default(), None);
    assert!(answer.content[0].text.contains("Index:"), "{:?}", answer.content);
}
