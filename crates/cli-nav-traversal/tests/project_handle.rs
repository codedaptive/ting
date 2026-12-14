use project_fake::FakeProject;

#[test]
fn missing_target_has_no_traversal() {
    let project = FakeProject::new("/fixture");
    let args = cli_nav_support::NavArgs {
        positionals: vec!["AbsentName".into()],
        ..Default::default()
    };
    let result = cli_nav_traversal::read_graph_answer(&project, &project.root, "callers", &args).unwrap();
    assert!(result.is_none());
}
