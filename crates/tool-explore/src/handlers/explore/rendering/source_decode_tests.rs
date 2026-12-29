// codechi:test rit
use super::*;
use ::tool_support::project::test_project::TestProject;
#[test]
fn invalid_disk_utf8_cannot_be_claimed_as_verbatim_lossy_source() {
    let fixture = TestProject::with_rows("decode", &[], &[], &[], false);
    std::fs::write(fixture.root().join("a.ts"), [0xff, 0xfe]).unwrap();
    assert!(read_explore_file(&fixture.open(), &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "a.ts").is_err());
}
