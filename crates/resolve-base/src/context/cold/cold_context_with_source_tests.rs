use super::ColdContext;
use crate::context::ResolutionContext;
use crate::test_support::{assert_source_reads, DirectorySource};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::DirState;
use std::path::Path;
use std::sync::Arc;

#[test]
fn zut_cold_dir_state_preserves_source_evidence() {
    let ctx = ColdContext::with_source(
        Path::new("/p/root"),
        &[],
        &[],
        &[],
        &[],
        Arc::new(DirectorySource::default()),
    );
    for (path, state, is_dir) in [
        ("dir", DirState::Dir, true),
        ("missing", DirState::NotDir, false),
        ("unread", DirState::NotRead, false),
    ] {
        for _ in 0..2 {
            assert_eq!(ctx.dir_state(path), state, "{path}");
            assert_eq!(ctx.is_directory(path), is_dir, "{path}");
        }
    }
}

#[test]
fn with_source() {
    let root = Path::new("/p/root");
    let source = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, false);
    assert_source_reads(&ColdContext::with_source(
        root,
        &[],
        &[],
        &[],
        &[],
        Arc::new(source),
    ));
    assert!(ColdContext::new(root, &[], &[], &[], &[])
        .file_source()
        .is_some());
}
