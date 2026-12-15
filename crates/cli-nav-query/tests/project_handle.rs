use project_fake::FakeProject;

#[test]
fn empty_project_reports_no_hits() {
    let project = FakeProject::new("/fixture");
    let args = cli_nav_support::NavArgs {
        positionals: vec!["AbsentName".into()],
        ..Default::default()
    };
    let mut out = Vec::new();
    cli_nav_query::query_command(
        &project, &args, &cli_support_terminal::UNICODE_GLYPHS, &mut out, &mut Vec::new(),
    ).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("No results found for"), "{text}");
}
