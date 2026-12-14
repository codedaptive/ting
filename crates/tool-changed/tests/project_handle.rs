use project_fake::FakeProject;

#[test]
fn missing_paths_has_no_index_footer() {
    let project = FakeProject::new("/fixture");
    let answer = tool_changed::handlers::xiu_changed::handle_changed(&project, &Default::default(), None);
    let text = &answer.content[0].text;
    assert!(text.contains("paths"), "{text}");
    assert!(!text.contains("Index:"));
}
