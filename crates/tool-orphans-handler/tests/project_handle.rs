use project_fake::FakeProject;

#[test]
fn missing_base_has_no_index_footer() {
    let project = FakeProject::new("/fixture");
    let answer = tool_orphans_handler::handle_orphans(&project, &Default::default(),
        &vcs_fake::Repository::default(), &tool_orphans_fake::FakeStore::default(), &|_| panic!("missing base"));
    let text = &answer.content[0].text;
    assert!(text.contains("base"), "{text}");
    assert!(!text.contains("Index:"));
}
