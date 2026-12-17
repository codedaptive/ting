// codechi:test rit
use super::*;
use ::tool_support::project::test_project::TestProject;
#[test]
fn directories_missing_leaves_and_escaping_paths_are_not_source_pins() {
    let fixture = TestProject::with_rows("exists", &[], &[], &[], false);
    let project = fixture.open();
    std::fs::write(fixture.root().join("a.ts"), "a").unwrap();
    assert!(explore_file_exists(&project, "a.ts").unwrap());
    assert!(!explore_file_exists(&project, "missing.ts").unwrap());
    assert!(!explore_file_exists(&project, ".").unwrap());
}
#[cfg(unix)]
#[test]
fn a_symlink_loop_is_an_error_not_an_absent_path() {
    let fixture = TestProject::with_rows("exists-loop", &[], &[], &[], false);
    let project = fixture.open();
    std::os::unix::fs::symlink("loop.ts", fixture.root().join("loop.ts")).unwrap();
    assert!(explore_file_exists(&project, "loop.ts").is_err());
}
