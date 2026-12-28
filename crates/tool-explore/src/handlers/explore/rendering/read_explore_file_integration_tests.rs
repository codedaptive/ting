// codechi:test zit
use std::sync::Arc;

use ::repo_state::Vcs;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use ::tool_support::project::test_project::{file_record, TestProject};
use super::read_explore_file;

#[test]
fn left_out_explore_file_in_a_flat_sparse_folder_is_left_out() {
    let mut record = file_record("outside/b.rs", Language::Rust, 1);
    record.content_hash = ::source_files::hash_content("fn old() {}\n");
    let fixture = TestProject::with_rows("explore-sparse-source", &[], &[], &[record], false);
    fixture.sparse_checkout(
        &[("inside/a.rs", "fn a() {}\n"), ("outside/b.rs", "fn old() {}\n")],
        "inside",
    );
    assert!(!fixture.root().join("outside/b.rs").exists());
    let mut source = FileSourceFixture::contract();
    source.files.push(("outside/b.rs".into(), b"fn a() {}\n".to_vec()));
    let files = MemoryFileSource::from_fixture(fixture.root(), &source, None, false);
    let project = fixture.open().with_file_source(Arc::new(files));
    for (path, expected_text, expected_stale) in [("outside/b.rs", "", false)] {
        let snapshot = read_explore_file(&project, path).unwrap();
        assert_eq!(snapshot.text, expected_text, "{path}");
        assert_eq!(snapshot.stale, expected_stale, "{path}");
    }
}

#[test]
fn unknown_explore_file_in_a_flat_folder_is_not_read() {
    let mut record = file_record("a.rs", Language::Rust, 1);
    record.content_hash = ::source_files::hash_content("fn old() {}\n");
    let fixture = TestProject::with_rows("explore-unknown-source", &[], &[], &[record], false);
    fixture.git(&["init", "-q"]);
    std::fs::write(fixture.root().join("a.rs"), "fn changed() {}\n").unwrap();
    let project = fixture.open();
    std::fs::write(fixture.root().join(".git/config"), "[broken\n").unwrap();
    let result = ::shared::git::default_vcs().working_copy_root(fixture.root());
    assert!(matches!(result, Err(::repo_state::VcsError::Failed(_)) | Err(::repo_state::VcsError::Unavailable)), "{result:?}");
    let snapshot = read_explore_file(&project, "a.rs").unwrap();
    assert_eq!(snapshot.text, "");
    assert!(!snapshot.stale);
}
