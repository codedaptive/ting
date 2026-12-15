use project_fake::FakeProject;

#[test]
fn changed_file_with_no_tests() {
    let project = FakeProject::new("/fixture");
    let mut out = Vec::new();
    let handle = std::sync::Arc::new(project);
    cli_nav_reach::affected_report(
        &["a.rs".into()], &Default::default(), &cli_support_terminal::ASCII_GLYPHS,
        &mut out, &mut Vec::new(), &|_| false, &|| Ok(handle.clone()),
    ).unwrap();
    assert!(String::from_utf8(out).unwrap().contains("No test files reached"));
}
