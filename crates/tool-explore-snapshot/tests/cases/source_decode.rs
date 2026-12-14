use shared::test_support::TempDir;
use tool_explore_snapshot::read_explore_file;

#[test]
fn invalid_disk_utf8_cannot_be_claimed_as_verbatim_lossy_source() {
    let dir = TempDir::new("decode");
    let mut project = project_fake::FakeProject::new(&dir.path);
    std::fs::write(dir.join("a.ts"), "").unwrap();
    project.sources.insert(dir.join("a.ts"), [0xff, 0xfe], 1000);
    assert!(read_explore_file(&project, "a.ts").err().unwrap().contains("as UTF-8"));
}
