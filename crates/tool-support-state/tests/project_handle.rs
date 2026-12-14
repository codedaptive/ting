use project_fake::FakeProject;

#[test]
fn missing_and_repeated_paths_produce_no_records() {
    let project = FakeProject::new("/fixture");
    assert!(tool_support_state::used_records(&project, ["absent", "absent"]).is_empty());
}
