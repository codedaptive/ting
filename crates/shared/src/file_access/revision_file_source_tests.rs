// codechi:test zut
use std::path::Path;

use ccvcslib::{Revision, RevisionEntryKind::File};
use crate::test_support::{FileSourceFixture, MemoryFileSource, TreeVcs};
use crate::{EntryKind, FileRequest, FileSource, FileSourceError::NotFound, RevisionFileSource};

struct Fixture {
    vcs: TreeVcs,
    held: MemoryFileSource,
    tip: Revision,
}

impl Fixture {
    fn new() -> Self {
        let fixture = FileSourceFixture {
            files: vec![("edited".into(), b"new".to_vec()), ("dir/local".into(), vec![])],
            links: vec![("alias".into(), "edited".into())],
            dirs: vec!["local".into()], others: vec![], unnamed: vec![], unnamed_links: vec![],
        };
        Self {
            vcs: TreeVcs::new(&[
                (b"edited", File, b"old"), (b"deleted", File, b"old"),
                (b"dir/run", File, b"test"), (b"big", File, b"large"),
            ]),
            held: MemoryFileSource::from_fixture(Path::new("/repo"), &fixture, Some(7), false),
            tip: Revision("tip".into()),
        }
    }

    fn source(&self) -> RevisionFileSource<'_, TreeVcs> {
        RevisionFileSource {
            root: Path::new("/repo"), vcs: &self.vcs, held: &self.held, revision: Some(&self.tip),
            is_held: &|p| matches!(p, "" | "edited" | "deleted" | "alias" | "local" | "dir/local"),
        }
    }
}

#[test]
fn reads_relative_paths_at_revision_with_size_limit() {
    let f = Fixture::new();
    let rows = [
        ("/repo/edited", None, Ok((3, Some(b"new".to_vec()), Some(7)))),
        ("/repo/dir/run", None, Ok((4, Some(b"test".to_vec()), None))),
        ("/repo/deleted", None, Err(NotFound)),
        ("/repo/big", None, Ok((5, None, None))),
        ("/repo/known", Some(6), Ok((6, None, None))),
        ("/repo/missing", None, Err(NotFound)),
        ("/other/dir/run", None, Err(NotFound)),
    ];
    let requests: Vec<_> = rows.iter().map(|&(path, size, _)| FileRequest { path: path.into(), size }).collect();
    let results = f.source().read_files(&requests, 4);
    assert_eq!(results.len(), 7, "batch length");
    for ((path, _, expected), result) in rows.into_iter().zip(results) {
        assert_eq!(result.map(|r| (r.size, r.bytes, r.modified_at)), expected, "{path}");
    }
    assert_eq!(*f.vcs.calls.lock().unwrap(), [
        ("tree_entry", "dir/run".into()), ("file_bytes_at_revision", "dir/run".into()),
        ("tree_entry", "big".into()), ("file_bytes_at_revision", "big".into()),
        ("tree_entry", "missing".into()),
    ], "only left-out, not known oversize");
    let absent = RevisionFileSource { revision: None, ..f.source() };
    assert_eq!(absent.read_file(Path::new("/repo/dir/run"), 4), Err(NotFound), "no revision");
}

#[test]
fn is_dir() {
    let f = Fixture::new();
    for (path, expected) in [("/repo/local", true), ("/repo/dir", true), ("/other", false)] {
        assert_eq!(f.source().is_dir(Path::new(path)), expected, "{path}");
    }
}

#[test]
fn metadata() {
    let f = Fixture::new();
    for (path, expected) in [
        ("/repo/edited", (EntryKind::File, 3, Some(7))),
        ("/repo/dir/run", (EntryKind::File, 4, None)),
        ("/repo/dir", (EntryKind::Directory, 0, None)),
    ] {
        let result = f.source().metadata(Path::new(path));
        assert_eq!(result.map(|m| (m.kind, m.size, m.modified_at)), Ok(expected), "{path}");
    }
}

#[test]
fn canonicalize() {
    let f = Fixture::new();
    for (path, expected) in [("/repo/alias", "/repo/edited"), ("/repo/dir/run", "/repo/dir/run")] {
        assert_eq!(f.source().canonicalize(Path::new(path)), Ok(expected.into()), "{path}");
    }
}

#[test]
fn list_directory() {
    let f = Fixture::new();
    for (path, expected) in [
        ("/repo", vec!["alias", "big", "dir", "edited", "local"]),
        ("/repo/dir", vec!["local", "run"]),
    ] {
        let listing = f.source().list_directory(Path::new(path)).unwrap();
        assert_eq!(listing.entries.iter().map(|e| &e.name).collect::<Vec<_>>(), expected, "{path}");
    }
}
