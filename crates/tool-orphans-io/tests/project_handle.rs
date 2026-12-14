use project_fake::FakeProject;

#[test]
fn empty_index_has_no_mentions() {
    let project = FakeProject::new("/fixture");
    let result = tool_orphans_io::search_project(&project, "token", 2).unwrap();
    assert!(result.hits.is_empty() && !result.truncated);
}
