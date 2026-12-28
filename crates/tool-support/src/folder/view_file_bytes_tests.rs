// codechi:test zut
use ::ccvcslib::VcsError;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource, TempDir};

use super::sparse_head_test_support::SparseHead;
use super::view_file_bytes::view_file_bytes_with;

#[test]
fn sparse_folders_read_held_files_from_memory_and_only_layered_folders_read_left_out_files_from_head() {
    let dir = TempDir::new("view-file-bytes");
    let root = dir.join("sub");
    std::fs::create_dir_all(&root).unwrap();
    let mut fixture = FileSourceFixture::contract();
    fixture.files.extend([
        ("held/a.rs".into(), b"memory".to_vec()),
        ("left/a.rs".into(), b"wrong memory".to_vec()),
        ("left/gone.rs".into(), b"wrong memory".to_vec()),
        ("faulty/a.rs".into(), b"wrong memory".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(&root, &fixture, None, false);
    let vcs = SparseHead {
        root: dir.path.clone(),
        blob: Some(("sub/left/a.rs", b"head")),
        ..Default::default()
    };
    for (path, flat, expected) in [
        ("held/a.rs", true, Some("memory")),
        ("left/a.rs", true, None),
        ("left/gone.rs", true, None),
        ("faulty/a.rs", true, None),
        ("../escape.rs", true, None),
        ("left/a.rs", false, Some("head")),
        ("held/a.rs", false, Some("memory")),
    ] {
        assert_eq!(
            view_file_bytes_with(&vcs, &root, &files, flat, path).as_deref(),
            expected.map(str::as_bytes),
            "{path}: flat={flat}"
        );
    }
}

#[test]
fn working_copy_root_errors_only_fall_back_for_non_repositories() {
    let dir = TempDir::new("view-file-bytes-root-errors");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("held/a.rs".into(), b"memory".to_vec()));
    let files = MemoryFileSource::from_fixture(&dir.path, &fixture, None, false);
    for (error, expected) in [
        (VcsError::NotAWorkingCopy, Some("memory")),
        (VcsError::Unavailable, None),
        (VcsError::Failed("denied".into()), None),
    ] {
        let case = format!("{error:?}");
        let vcs = SparseHead { root: dir.path.clone(), error: Some(error), ..Default::default() };
        assert_eq!(view_file_bytes_with(&vcs, &dir.path, &files, true, "held/a.rs").as_deref(), expected.map(str::as_bytes), "{case}");
    }
}
