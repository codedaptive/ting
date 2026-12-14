use tool_explore_snapshot::read_explore_file;

#[test]
fn invalid_utf8_cannot_be_claimed_as_verbatim_lossy_source() {
    let mut project = project_fake::FakeProject::new("/decode");
    project.sources.insert(project.root.join("a.ts"), [0xff, 0xfe], 1000);
    assert!(read_explore_file(&project, "a.ts").err().unwrap().contains("as UTF-8"));
}
