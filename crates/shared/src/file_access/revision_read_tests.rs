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
    for (name, given_size, limit, expected, calls) in [
        ("over limit", None, 1, (2, None), vec![("tree_entry", "d/run"), ("stored_file_size", "d/run")]),
        ("within limit", None, 2, (2, Some(b"go".to_vec())), vec![("tree_entry", "d/run"), ("stored_file_size", "d/run"), ("file_bytes_at_revision", "d/run")]),
        ("known over limit", Some(3), 2, (3, None), vec![]),
    ] {
        vcs.calls.lock().unwrap().clear();
        let request = FileRequest { path: root.join("d/run"), size: given_size };
        assert_eq!(revision_read(&source, &request, "d/run", limit).map(|r| (r.size, r.bytes)), Ok(expected), "{name}");
        let actual = vcs.calls.lock().unwrap();
        let actual: Vec<_> = actual.iter().map(|(method, path)| (*method, path.as_str())).collect();
        assert_eq!(actual, calls, "{name}");
    }
}
