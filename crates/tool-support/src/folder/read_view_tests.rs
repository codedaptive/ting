// codechi:test zut
use ::ccvcslib::VcsError;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource, TempDir};

use super::{read_view, sparse_head_test_support::SparseHead, sparse_top_of, ViewFailed};

#[test]
fn read_view_uses_view_top_and_reports_revision_failure() {
    let dir = TempDir::new("read-view");
    let root = dir.join("sub");
    std::fs::create_dir_all(&root).unwrap();
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("a.rs".into(), b"disk".to_vec()));
    let files = MemoryFileSource::from_fixture(&root, &fixture, None, false);
    for (name, error, revision_error, blob, expected) in [
        ("under", None, false, "sub/a.rs", Ok(Some(b"head".to_vec()))),
        ("unknown top", Some(VcsError::Unavailable), false, "a.rs", Err(ViewFailed)),
        ("revision failure", None, true, "sub/a.rs", Err(ViewFailed)),
    ] {
        let vcs = SparseHead { root: dir.path.clone(), error, revision_error, blob: Some((blob, b"head")), ..Default::default() };
        let top = sparse_top_of(&vcs, &root);
        let actual = read_view(&vcs, &root, &files, &top, |source, folder| {
            source.read_file(&folder.join("a.rs"), u64::MAX).unwrap().bytes
        });
        assert_eq!(actual, expected, "{name}");
    }
}
