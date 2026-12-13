use ::tool_support_project::test_project::TestProject;
use tool_explore_snapshot::*;
#[test]
fn invalid_disk_utf8_cannot_be_claimed_as_verbatim_lossy_source() {
    let fixture = TestProject::with_rows("decode", &[], &[], &[], false);
    std::fs::write(fixture.root().join("a.ts"), [0xff, 0xfe]).unwrap();
    assert!(read_explore_file(&fixture.open(), "a.ts").is_err());
}
