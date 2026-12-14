use project_fake::FakeProject;

#[test]
fn unfocused_call_has_no_prefixes() {
    let project = FakeProject::new("/fixture");
    let prefixes = tool_support_focus::focus_prefixes_of_call(&project, &Default::default(), true);
    assert!(prefixes.is_none());
}
