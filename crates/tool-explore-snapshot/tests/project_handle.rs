use project_fake::FakeProject;

#[test]
fn missing_unindexed_source_fails() {
    let project = FakeProject::new("/fixture");
    let read = tool_explore_snapshot::read_explore_file(&project, "absent.rs");
    assert!(read.err().unwrap().contains("absent.rs"));
}
