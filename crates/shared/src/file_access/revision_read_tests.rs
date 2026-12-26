// codechi:test zut
use std::path::Path;
use ccvcslib::{Revision, RevisionEntryKind::*};
use crate::test_support::{FileSourceFixture, MemoryFileSource, TreeVcs};
use crate::{FileRequest, FileSourceError::*, RevisionFileSource};
use super::revision_read::revision_read;

#[test]
fn reads_only_regular_files() {
    let vcs = TreeVcs::new(&[(b"d/run", ExecutableFile, b"go"), (b"l", Link, b"x"), (b"sub", NestedRepository, b"")]);
    let root = Path::new("/repo");
    let source = RevisionFileSource {
        root, vcs: &vcs, revision: Some(&Revision("tip".into())), is_held: &|_| false,
        held: &MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, false),
    };
    for (rel, expected) in [
        ("d/run", Ok(Some(b"go".to_vec()))), ("d", Err(NotAFile)), ("l", Err(NotAFile)),
        ("sub", Err(NotAFile)), ("missing", Err(NotFound)),
    ] {
        let request = FileRequest { path: root.join(rel), size: None };
        assert_eq!(revision_read(&source, &request, rel, 2).map(|r| r.bytes), expected, "{rel}");
    }
}
