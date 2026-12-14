use project_fake::FakeProject;

#[test]
fn empty_request_reports_the_open_index() {
    let project = FakeProject::new("/fixture");
    let answer = tool_status_report::handle_status(&project, &Default::default(), None);
    assert!(answer.content[0].text.contains("**Files indexed:** 0"), "{:?}", answer.content);
}
