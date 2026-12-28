// codechi:test zit
use super::*;
use ::repo_state::Vcs;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use std::sync::Arc;
use ::tool_support::project::test_project::{file_record, TestProject};

#[test]
fn explore_file_exists_excludes_left_out_paths_in_a_flat_sparse_folder() {
    let fixture = TestProject::with_rows("explore-exists-sparse", &[], &[], &[], false);
    fixture.sparse_checkout(
        &[("inside/a.rs", "fn a() {}\n"), ("outside/b.rs", "fn old() {}\n")],
        "inside",
    );
    assert!(!fixture.root().join("outside/b.rs").exists());
    let mut source = FileSourceFixture::contract();
    source.files.extend([
        ("outside/b.rs".into(), b"fn memory() {}\n".to_vec()),
        ("inside/a.rs".into(), b"fn a() {}\n".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let project = fixture.open().with_file_source(Arc::new(files));
    for (path, expected) in [("outside/b.rs", false), ("inside/a.rs", true)] {
        assert_eq!(explore_file_exists(&project, path).unwrap(), expected, "{path}");
    }
}

#[test]
fn explore_file_exists_excludes_a_recorded_unknown_path() {
    let record = file_record("a.rs", ::shared::Language::Rust, 1);
    let fixture = TestProject::with_rows("explore-exists-unknown", &[], &[], &[record], false);
    fixture.git(&["init", "-q"]);
    std::fs::write(fixture.root().join("a.rs"), "fn changed() {}\n").unwrap();
    let project = fixture.open();
    std::fs::write(fixture.root().join(".git/config"), "[broken\n").unwrap();
    let result = ::shared::git::default_vcs().working_copy_root(fixture.root());
    assert!(matches!(result, Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)), "{result:?}");
    assert!(!explore_file_exists(&project, "a.rs").unwrap());
}
