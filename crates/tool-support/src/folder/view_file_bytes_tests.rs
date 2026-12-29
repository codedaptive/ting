// codechi:test zut
use ::ccvcslib::VcsError;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource, TempDir};

use super::sparse_head_test_support::SparseHead;
use super::view_file_bytes::view_file_bytes_with;
use super::{sparse_top_of, ViewFailed};

#[test]
fn view_file_bytes_with_sparse_membership() {
    let dir = TempDir::new("view-file-bytes");
    let root = dir.join("sub");
    std::fs::create_dir_all(&root).unwrap();
    let mut fixture = FileSourceFixture::contract();
    for path in ["held/a.rs", "left/a.rs", "left/gone.rs", "faulty/a.rs"] {
        fixture.files.push((path.into(), b"memory".to_vec()));
    }
    let files = MemoryFileSource::from_fixture(&root, &fixture, None, false);
    for (name, path, flat, error, revision_error, blob, expected) in [
        ("held flat", "held/a.rs", true, None, false, "sub/held/a.rs", Ok(Some(&b"memory"[..]))),
        ("left flat", "left/a.rs", true, None, false, "sub/left/a.rs", Ok(None)),
        ("left absent flat", "left/gone.rs", true, None, false, "sub/left/a.rs", Ok(None)),
        ("faulty flat", "faulty/a.rs", true, None, false, "sub/faulty/a.rs", Err(ViewFailed)),
        ("escape flat", "../escape.rs", true, None, false, "sub/left/a.rs", Ok(None)),
        ("left layered", "left/a.rs", false, None, false, "sub/left/a.rs", Ok(Some(&b"head"[..]))),
        ("held layered", "held/a.rs", false, None, false, "sub/held/a.rs", Ok(Some(&b"memory"[..]))),
        ("faulty layered", "faulty/a.rs", false, None, false, "sub/faulty/a.rs", Ok(Some(&b"head"[..]))),
        ("unknown top layered", "held/a.rs", false, Some(VcsError::Unavailable), false, "held/a.rs", Err(ViewFailed)),
        ("faulty revision failure", "faulty/a.rs", false, None, true, "sub/faulty/a.rs", Err(ViewFailed)),
        ("left absent layered", "left/gone.rs", false, None, false, "sub/left/a.rs", Ok(None)),
        ("not a repository", "held/a.rs", true, Some(VcsError::NotAWorkingCopy), false, "held/a.rs", Ok(Some(&b"memory"[..]))),
        ("unavailable flat", "held/a.rs", true, Some(VcsError::Unavailable), false, "held/a.rs", Err(ViewFailed)),
        ("failed flat", "held/a.rs", true, Some(VcsError::Failed("denied".into())), false, "held/a.rs", Err(ViewFailed)),
    ] {
        let vcs = SparseHead { root: dir.path.clone(), error, revision_error, blob: Some((blob, b"head")), ..Default::default() };
        let top = sparse_top_of(&vcs, &root);
        let counts = (vcs.root_calls.load(std::sync::atomic::Ordering::Relaxed), vcs.sparse_calls.load(std::sync::atomic::Ordering::Relaxed));
        assert_eq!(view_file_bytes_with(&vcs, &root, &files, flat, &top, path), expected.map(|bytes| bytes.map(<[u8]>::to_vec)), "{name}");
        assert_eq!((vcs.root_calls.load(std::sync::atomic::Ordering::Relaxed), vcs.sparse_calls.load(std::sync::atomic::Ordering::Relaxed)), counts, "{name}");
    }
    for (name, checkout_off, sparse_error, expected) in [
        ("disabled left path", true, None, Ok(Some(b"memory".to_vec()))),
        ("unknown checkout does not read disk", false, Some(VcsError::Unavailable), Err(ViewFailed)),
    ] {
        let vcs = SparseHead { root: dir.path.clone(), checkout_off, sparse_error, ..Default::default() };
        let top = sparse_top_of(&vcs, &root);
        let counts = (vcs.root_calls.load(std::sync::atomic::Ordering::Relaxed), vcs.sparse_calls.load(std::sync::atomic::Ordering::Relaxed));
        for path in ["left/a.rs", "left/gone.rs"] {
            assert_eq!(view_file_bytes_with(&vcs, &root, &files, true, &top, path), expected, "{name}: {path}");
        }
        assert_eq!((vcs.root_calls.load(std::sync::atomic::Ordering::Relaxed), vcs.sparse_calls.load(std::sync::atomic::Ordering::Relaxed)), counts, "{name}");
    }
}
