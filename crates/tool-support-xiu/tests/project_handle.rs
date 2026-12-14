use project_fake::FakeProject;

#[test]
fn no_definition_or_id_needs_no_catch_up() {
    let project = FakeProject::new("/fixture");
    assert!(!tool_support_xiu::behind(&project, &[], None));
}
