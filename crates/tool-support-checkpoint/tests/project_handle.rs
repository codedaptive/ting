use project_fake::FakeProject;

#[test]
fn empty_index_against_an_empty_folder_has_no_pending_files() {
    let dir = shared::test_support::TempDir::new("empty-pending");
    let project = FakeProject::new(&dir.path);
    let result = tool_support_checkpoint::measure_pending(&project);
    assert_eq!(result, Some(0));
}
