// codechi:test zut
use ::ccvcslib::VcsError;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource, TempDir};
use ::shared::Language;
use ::source_files::hash_content;

use super::stale_unless_left_out_with;
use crate::folder::sparse_head_test_support::SparseHead;
use crate::folder::sparse_top_of;
use crate::project::test_project::file_record;

#[test]
fn left_out_paths_are_never_stale_and_held_paths_are_judged_by_the_source() {
    let dir = TempDir::new("stale-unless-left-out");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.extend([
        ("left/b.rs".into(), b"changed".to_vec()),
        ("held/a.rs".into(), b"changed".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(&dir.path, &fixture, None, false);
    for (path, indexed, expected) in [
        ("left/b.rs", "indexed", false),
        ("held/a.rs", "indexed", true),
        ("held/a.rs", "changed", false),
        ("held/gone.rs", "indexed", true),
    ] {
        let vcs = SparseHead { root: dir.path.clone(), ..Default::default() };
        let mut record = file_record(path, Language::Rust, 1);
        record.content_hash = hash_content(indexed);
        let top = sparse_top_of(&vcs, &dir.path);
        let counts = (vcs.root_calls.load(std::sync::atomic::Ordering::Relaxed), vcs.sparse_calls.load(std::sync::atomic::Ordering::Relaxed));
        assert_eq!(
            stale_unless_left_out_with(
                &vcs,
                &files,
                &top,
                path,
                Some(&record),
                &dir.join(path),
            ),
            expected,
            "{path}: {indexed}"
        );
        assert!(!stale_unless_left_out_with(&vcs, &files, &top, "left/b.rs", None, &dir.join("left/b.rs")));
        assert_eq!((vcs.root_calls.load(std::sync::atomic::Ordering::Relaxed), vcs.sparse_calls.load(std::sync::atomic::Ordering::Relaxed)), counts, "{path}");
    }
}

#[test]
fn unknown_sparse_membership_is_not_stale_but_plain_folders_use_the_file_source() {
    let dir = TempDir::new("stale-unless-left-out-errors");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.extend([
        ("held/a.rs".into(), b"changed".to_vec()),
        ("faulty/a.rs".into(), b"changed".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(&dir.path, &fixture, None, false);
    let mut failures = Vec::new();
    for (name, error, path, indexed, expected) in [
        ("unavailable root, changed", Some(VcsError::Unavailable), "held/a.rs", "indexed", false),
        ("failed root, missing", Some(VcsError::Failed("denied".into())), "held/gone.rs", "indexed", false),
        ("sparse query error, changed", None, "faulty/a.rs", "indexed", false),
        ("plain folder, changed", Some(VcsError::NotAWorkingCopy), "held/a.rs", "indexed", true),
        ("plain folder, unchanged", Some(VcsError::NotAWorkingCopy), "held/a.rs", "changed", false),
    ] {
        let vcs = SparseHead { root: dir.path.clone(), error, ..Default::default() };
        let mut record = file_record(path, Language::Rust, 1);
        record.content_hash = hash_content(indexed);
        let actual = stale_unless_left_out_with(
            &vcs,
            &files,
            &sparse_top_of(&vcs, &dir.path),
            path,
            Some(&record),
            &dir.join(path),
        );
        if actual != expected {
            failures.push((name, actual, expected));
        }
    }
    assert!(failures.is_empty(), "case failures (name, actual, expected): {failures:?}");
}
