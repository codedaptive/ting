// codechi:test zut
use std::path::Path;

use ccvcslib::{Revision, RevisionEntryKind::{File, Link}};
use crate::test_support::{
    file_source_commit_link_contract, ContractSubject, FileSourceFixture, MemoryFileSource, TreeVcs,
};
use crate::{EntryKind, FileRequest, FileSource, FileSourceError::{NotADirectory, NotALink, NotFound}, RevisionFileSource};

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
                (b"dir/run", File, b"test"), (b"big", File, b"large"), (b"lnk", Link, b"dir/run"),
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
        ("tree_entry", "dir/run".into()), ("stored_file_size", "dir/run".into()),
        ("file_bytes_at_revision", "dir/run".into()),
        ("tree_entry", "big".into()), ("stored_file_size", "big".into()),
        ("tree_entry", "missing".into()),
    ], "only left-out, not known oversize");
    let absent = RevisionFileSource { revision: None, ..f.source() };
    assert_eq!(absent.read_file(Path::new("/repo/dir/run"), 4), Err(NotFound), "no revision");
}

#[test]
fn is_dir() {
    let f = Fixture::new();
    for (path, expected) in [
        ("/repo/local", true), ("/repo/dir", true), ("/other", false), ("/repo/dir/run", false), ("/repo/missing", false),
    ] {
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
    assert_eq!(*f.vcs.calls.lock().unwrap(), [
        ("tree_entry", "dir/run".into()), ("stored_file_size", "dir/run".into()),
        ("tree_entry", "dir".into()),
    ]);
    for path in ["/repo/missing", "/repo/deleted"] {
        assert_eq!(f.source().metadata(Path::new(path)).map(|m| m.kind), Err(NotFound), "{path}");
    }
}

#[test]
fn reads_and_describes_through_dyn_vcs() {
    let f = Fixture::new();
    let source: RevisionFileSource<'_, dyn ccvcslib::Vcs + Sync> = RevisionFileSource {
        vcs: &f.vcs, root: Path::new("/repo"), revision: Some(&f.tip), held: &f.held, is_held: &|_| false,
    };
    let path = Path::new("/repo/dir/run");
    assert_eq!(source.read_file(path, 4).map(|r| (r.size, r.bytes)), Ok((4, Some(b"test".to_vec()))));
    assert_eq!(source.metadata(path).map(|m| (m.kind, m.size)), Ok((EntryKind::File, 4)));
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
        ("/repo", vec!["alias", "big", "dir", "edited", "lnk", "local"]),
        ("/repo/dir", vec!["local", "run"]),
    ] {
        let listing = f.source().list_directory(Path::new(path)).unwrap();
        assert_eq!(listing.entries.iter().map(|e| &e.name).collect::<Vec<_>>(), expected, "{path}");
    }
    for (path, expected) in [("/repo/missing", NotFound), ("/repo/dir/run", NotADirectory)] {
        assert_eq!(f.source().list_directory(Path::new(path)).map(|l| l.entries.len()), Err(expected), "{path}");
    }
}

#[test]
fn symlink_metadata_and_read_link() {
    let f = Fixture::new();
    for (path, metadata, link) in [
        ("/repo/alias", Ok((EntryKind::Symlink, 6)), Ok("edited".into())),
        ("/repo/lnk", Ok((EntryKind::Symlink, 7)), Ok("dir/run".into())),
        ("/repo/edited", Ok((EntryKind::File, 3)), Err(NotALink)),
        ("/repo/dir/run", Ok((EntryKind::File, 4)), Err(NotALink)),
        ("/repo/deleted", Err(NotFound), Err(NotFound)),
    ] {
        let actual = f.source().symlink_metadata(Path::new(path)).map(|m| (m.kind, m.size));
        assert_eq!(actual, metadata, "symlink_metadata {path}");
        assert_eq!(f.source().read_link(Path::new(path)), link, "read_link {path}");
    }
    let dir = f.source().symlink_metadata(Path::new("/repo/dir/")).map(|m| m.kind);
    assert_eq!(dir, Ok(EntryKind::Directory), "trailing slash on a left-out folder");
}

#[test]
fn link_contract() {
    file_source_commit_link_contract(|fixture| {
        let root = Path::new("/repo");
        let leak = |bytes: &[u8]| -> &'static [u8] { bytes.to_vec().leak() };
        let files = fixture.files.iter().map(|(path, bytes)| (leak(path.as_bytes()), File, leak(bytes)));
        let links = fixture.links.iter().map(|(path, target)| (leak(path.as_bytes()), Link, leak(target.as_bytes())));
        let rows: Vec<_> = files.chain(links).collect();
        let nothing = FileSourceFixture {
            files: vec![], links: vec![], dirs: vec![], others: vec![], unnamed: vec![], unnamed_links: vec![],
        };
        ContractSubject {
            source: Box::new(RevisionFileSource {
                root,
                vcs: Box::leak(Box::new(TreeVcs::new(&rows))),
                revision: Some(Box::leak(Box::new(Revision("tip".into())))),
                held: Box::leak(Box::new(MemoryFileSource::from_fixture(root, &nothing, None, false))),
                is_held: &|_| false,
            }),
            root: root.into(),
            modified_at: None,
            has_identity: false,
            keep: Box::new(()),
        }
    });
}

#[test]
fn paths_outside_the_root_read_from_held() {
    let f = Fixture::new();
    let source = RevisionFileSource { root: Path::new("/repo/dir"), ..f.source() };
    let read = source.read_file(Path::new("/repo/edited"), 4).map(|r| r.bytes);
    assert_eq!(read, Ok(Some(b"new".to_vec())), "read_file");
    assert_eq!(source.metadata(Path::new("/repo/edited")).map(|m| m.size), Ok(3), "metadata");
    assert_eq!(source.canonicalize(Path::new("/repo/alias")), Ok("/repo/edited".into()), "canonicalize");
    assert!(source.is_dir(Path::new("/repo/local")), "is_dir");
    let names = source.list_directory(Path::new("/repo")).map(|l| l.entries.into_iter().map(|e| e.name).collect());
    assert_eq!(names, Ok(vec!["alias".to_string(), "dir".into(), "edited".into(), "local".into()]), "list_directory");
    assert_eq!(source.symlink_metadata(Path::new("/repo/alias")).map(|m| m.kind), Ok(EntryKind::Symlink), "symlink_metadata");
    assert_eq!(source.read_link(Path::new("/repo/alias")), Ok("edited".into()), "read_link");
    assert!(f.vcs.calls.lock().unwrap().is_empty(), "no revision lookup outside the root");
}

#[test]
fn alias_form_paths_read_from_held() {
    let f = Fixture::new();
    let fixture = FileSourceFixture {
        files: vec![("repo/edited".into(), b"new".to_vec())],
        links: vec![("alias-root".into(), "/repo".into())],
        dirs: vec![], others: vec![], unnamed: vec![], unnamed_links: vec![],
    };
    let held = MemoryFileSource::from_fixture(Path::new("/"), &fixture, None, false);
    let source = RevisionFileSource { held: &held, ..f.source() };
    let path = Path::new("/alias-root/edited");
    assert_eq!(source.read_file(path, 4).map(|r| r.bytes), Ok(Some(b"new".to_vec())));
    assert_eq!(source.canonicalize(path), Ok("/repo/edited".into()));
    assert!(f.vcs.calls.lock().unwrap().is_empty());
}

#[test]
fn unnamed_paths() {
    let root = Path::new("/repo");
    let vcs = TreeVcs::new(&[(b"src/x", File, b"x"), (b"dir/x", File, b"x")]);
    let tip = Revision("tip".into());
    let held = MemoryFileSource::from_fixture(root, &FileSourceFixture::unnamed_contract(), None, false);
    let source = RevisionFileSource { root, vcs: &vcs, revision: Some(&tip), held: &held, is_held: &|p| p.is_empty() };
    let paths = source.unnamed_paths(root).unwrap();
    assert_eq!(paths.len(), 12, "the held reader's unnamed entries at the root");
    assert!(paths.iter().all(|(_, path)| path.parent() == Some(root)), "raw paths under the root");
    assert_eq!(source.unnamed_paths(&root.join("src")), Ok(vec![]), "left-out folder");
    assert_eq!(source.unnamed_paths(&root.join("dir")), Ok(vec![]), "left-out folder with an unnamed entry on disk");
    assert_eq!(source.list_directory(&root.join("dir")).map(|l| l.unnamed), Ok(vec![]), "its listing agrees");
    assert_eq!(source.unnamed_paths(&root.join("missing")), Err(NotFound), "missing folder");
}
