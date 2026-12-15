use project_fake::FakeProject;

#[test]
fn empty_project_reports_missing_callee_target() {
    let project = FakeProject::new("/fixture");
    let args = cli_nav_support::NavArgs {
        positionals: vec!["AbsentName".into()],
        ..Default::default()
    };
    let mut out = Vec::new();
    cli_nav_graph::graph_command(
        "callees", &project, &project.root, &args, &cli_support_terminal::UNICODE_GLYPHS, &mut out,
    ).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("AbsentName"), "{text}");
}
