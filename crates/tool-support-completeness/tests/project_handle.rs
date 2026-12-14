use project_fake::FakeProject;

#[test]
fn overlay_has_no_unheld_paths() {
    let project = FakeProject::new("/fixture");
    let mut project = project;
    project.layer_ids = std::sync::Arc::new(vec!["top".into()]);
    assert_eq!(tool_support_completeness::unheld_paths(&project), Default::default());
}
