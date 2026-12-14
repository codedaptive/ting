use project_fake::FakeProject;

#[test]
fn unindexed_file_is_not_stale() {
    let project = FakeProject::new("/fixture");
    assert!(!tool_node_file::is_file_stale_on_disk(&project, "absent.rs"));
}
