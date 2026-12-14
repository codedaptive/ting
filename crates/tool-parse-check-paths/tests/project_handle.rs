use project_fake::FakeProject;

#[test]
fn missing_file_has_no_index_footer() {
    let project = FakeProject::new("/fixture");
    let answer = tool_parse_check_paths::xiu_imports::handle_imports(&project, &Default::default(), None);
    let text = &answer.content[0].text;
    assert!(text.contains("file"), "{text}");
    assert!(!text.contains("Index:"));
}
