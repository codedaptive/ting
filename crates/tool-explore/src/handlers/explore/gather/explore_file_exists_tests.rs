// codechi:test rit
use super::*;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use std::sync::Arc;
use ::tool_support::project::test_project::TestProject;
#[test]
fn explore_file_exists_uses_the_project_file_source() {
    let fixture = TestProject::with_rows("explore-exists-memory", &[], &[], &[], false);
    let files = FileSourceFixture {
        files: vec![("src/memory.ts".into(), b"memory".to_vec())],
        links: vec![], dirs: vec![], others: vec![], unnamed: vec![], unnamed_links: vec![],
    };
    let source = MemoryFileSource::from_fixture(fixture.root(), &files, Some(1_000), false);
    let project = fixture.open().with_file_source(Arc::new(source));
    for (path, expected) in [("src/memory.ts", true), ("src", false), ("missing.ts", false)] {
        assert_eq!(explore_file_exists(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), path).unwrap(), expected, "{path}");
    }
}

#[test]
fn directories_missing_leaves_and_escaping_paths_are_not_source_pins() {
    let fixture = TestProject::with_rows("exists", &[], &[], &[], false);
    let project = fixture.open();
    std::fs::write(fixture.root().join("a.ts"), "a").unwrap();
    assert!(explore_file_exists(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "a.ts").unwrap());
    assert!(!explore_file_exists(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "missing.ts").unwrap());
    assert!(!explore_file_exists(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), ".").unwrap());
}
#[cfg(unix)]
#[test]
fn a_symlink_loop_is_an_error_not_an_absent_path() {
    let fixture = TestProject::with_rows("exists-loop", &[], &[], &[], false);
    let project = fixture.open();
    std::os::unix::fs::symlink("loop.ts", fixture.root().join("loop.ts")).unwrap();
    assert!(explore_file_exists(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "loop.ts").is_err());
}
