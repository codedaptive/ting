use project_fake::FakeProject;

#[test]
fn missing_symbol_has_no_index_footer() {
    let project = FakeProject::new("/fixture");
    let answer = tool_orphans_reachable::handle_reachable(&project, &Default::default(), None);
    let text = &answer.content[0].text;
    assert!(text.contains("symbol"), "{text}");
    assert!(!text.contains("Index:"));
}
