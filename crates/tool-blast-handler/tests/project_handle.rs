use project_fake::FakeProject;

#[test]
fn boolean_depth_is_rejected_before_repository_access() {
    let project = FakeProject::new("/fixture");
    let args = [("depth".into(), true.into())].into_iter().collect();
    let result = tool_blast_handler::handlers::blast::handle_blast(&project, &args, None);
    assert!(result.content[0].text.contains("depth must be a positive number"));
}
