// codechi:test zut
use std::path::Path;

use ccvcslib::{Revision, RevisionEntryKind::{File, Link}};
use crate::test_support::{
    file_source_commit_link_contract, ContractSubject, FileSourceFixture, MemoryFileSource, TreeVcs,
};
use crate::{
    EntryKind, FileRequest, FileSource, FileSourceError::{NotADirectory, NotALink, NotFound}, HeldPaths, RevisionFileSource,
};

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
        RevisionFileSource::new(&self.vcs, Path::new("/repo"), Some(&self.tip), Some(HeldPaths {
            source: &self.held,
            is_held: &|p| matches!(p, "" | "edited" | "deleted" | "alias" | "local" | "dir/local"),
        }))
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
        ("/repo/known", Some(6), Err(NotFound)),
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
        ("files_at_revision", "".into()), ("stored_contents_up_to", "dir/run@5".into()),
    ], "only left-out, not oversize");
    let absent = RevisionFileSource::new(&f.vcs, Path::new("/repo"), None, None);
    assert_eq!(absent.read_file(Path::new("/repo/dir/run"), 4), Err(NotFound), "no revision");
    let commit = RevisionFileSource::new(&f.vcs, Path::new("/repo"), Some(&f.tip), None);
    assert_eq!(commit.read_file(Path::new("/repo/edited"), 4).map(|r| r.bytes), Ok(Some(b"old".to_vec())), "commit ignores held");
    assert!(commit.is_dir(Path::new("/repo/dir")), "cached directory");
    assert_eq!(commit.metadata(Path::new("/repo/big")).map(|m| m.size), Ok(5), "tree metadata");
    assert_eq!(commit.list_directory(Path::new("/repo/dir")).unwrap().entries.iter().map(|entry| (entry.name.as_str(), entry.kind)).collect::<Vec<_>>(), [("run", EntryKind::File)], "cached listing");
    assert_eq!(f.vcs.calls.lock().unwrap().iter().filter(|(name, _)| *name == "files_at_revision").count(), 2, "one tree read per source");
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
    let source = f.source();
    for (path, expected) in [
        ("/repo/edited", (EntryKind::File, 3, Some(7))),
        ("/repo/dir/run", (EntryKind::File, 4, None)),
        ("/repo/dir", (EntryKind::Directory, 0, None)),
    ] {
        let result = source.metadata(Path::new(path));
        assert_eq!(result.map(|m| (m.kind, m.size, m.modified_at)), Ok(expected), "{path}");
    }
    assert_eq!(*f.vcs.calls.lock().unwrap(), [
        ("files_at_revision", "".into()),
    ]);
    for path in ["/repo/missing", "/repo/deleted"] {
        assert_eq!(source.metadata(Path::new(path)).map(|m| m.kind), Err(NotFound), "{path}");
    }
}

#[test]
fn reads_and_describes_through_dyn_vcs() {
    let f = Fixture::new();
    let source: RevisionFileSource<'_, dyn ccvcslib::Vcs + Sync> =
        RevisionFileSource::new(&f.vcs, Path::new("/repo"), Some(&f.tip), None);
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
fn unnamed_paths() {
    let root = Path::new("/repo");
    let tip = Revision("tip".into());
    let vcs = TreeVcs::new(&[(b"src/x", File, b"x"), (b"dir/x", File, b"x")]);
    let held = MemoryFileSource::from_fixture(root, &FileSourceFixture::unnamed_contract(), None, false);
    let source = RevisionFileSource::new(&vcs, root, Some(&tip), Some(HeldPaths {
        source: &held,
        is_held: &|p| p.is_empty() || p.starts_with('\u{fffd}'),
    }));
    let paths = source.unnamed_paths(root).unwrap();
    assert_eq!(paths.len(), 12, "the held reader's unnamed entries at the root");
    assert!(paths.iter().all(|(_, path)| path.parent() == Some(root)), "raw paths under the root");
    assert_eq!(source.unnamed_paths(&root.join("src")), Ok(vec![]), "left-out folder");
    assert_eq!(source.unnamed_paths(&root.join("dir")), Ok(vec![]), "left-out folder with an unnamed entry on disk");
    assert_eq!(source.list_directory(&root.join("dir")).map(|l| l.unnamed), Ok(vec![]), "its listing agrees");
    assert_eq!(source.unnamed_paths(&root.join("missing")), Err(NotFound), "missing folder");
    #[cfg(unix)]
    {
        use std::ffi::{OsStr, OsString};
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        use crate::UnnamedEntry;

        let nested = RevisionFileSource::new(&vcs, root, Some(&tip), Some(HeldPaths {
            source: &held,
            is_held: &|p| p == "dir/\u{fffd}nested.rs",
        }));
        let dir = Path::new("/repo/dir");
        let expected = UnnamedEntry {
            kind: EntryKind::File, extension: Some(b"rs".to_vec()), target: None,
            lossy_name: "\u{fffd}nested.rs".into(),
        };
        assert_eq!(nested.unnamed_paths(dir).unwrap(), vec![(expected.clone(), dir.join(OsStr::from_bytes(b"\xffnested.rs")))]);
        let listing = nested.list_directory(dir).unwrap();
        assert_eq!(listing.unnamed, vec![expected]);
        assert_eq!(listing.entries.iter().map(|e| (e.name.as_str(), e.kind)).collect::<Vec<_>>(), [("x", EntryKind::File)]);

        let vcs = TreeVcs::new(&[(b"dir/\xffleft.rs", File, b"left"), (b"\xffstale.rs", File, b"stale")]);
        let fixture = FileSourceFixture {
            files: vec![], links: vec![], dirs: vec![], others: vec![],
            unnamed: vec![(OsString::from_vec(b"\xffheld.rs".to_vec()), EntryKind::File)],
            unnamed_links: vec![],
        };
        let held = MemoryFileSource::from_fixture(root, &fixture, None, false);
        let mixed = RevisionFileSource::new(&vcs, root, Some(&tip), Some(HeldPaths {
            source: &held,
            is_held: &|p| matches!(p, "" | "\u{fffd}held.rs" | "\u{fffd}stale.rs"),
        }));
        let commit = RevisionFileSource::new(&vcs, root, Some(&tip), None);
        for (label, source, dir, raw_name, lossy) in [
            ("held root", &mixed, "/repo", &b"\xffheld.rs"[..], "\u{fffd}held.rs"),
            ("left-out directory", &mixed, "/repo/dir", &b"\xffleft.rs"[..], "\u{fffd}left.rs"),
            ("commit root", &commit, "/repo", &b"\xffstale.rs"[..], "\u{fffd}stale.rs"),
        ] {
            let expected = UnnamedEntry { kind: EntryKind::File, extension: Some(b"rs".to_vec()), target: None, lossy_name: lossy.into() };
            let paths = source.unnamed_paths(Path::new(dir)).unwrap();
            assert_eq!(paths, vec![(expected.clone(), Path::new(dir).join(OsStr::from_bytes(raw_name)))], "{label}");
            if label == "held root" {
                assert_eq!(source.list_directory(Path::new(dir)).unwrap().unnamed, vec![expected], "root listing");
            }
        }
    }
}

#[test]
fn list_directory() {
    let f = Fixture::new();
    for (path, expected) in [
        ("/repo", vec![("alias", EntryKind::Symlink), ("big", EntryKind::File), ("dir", EntryKind::Directory), ("edited", EntryKind::File), ("lnk", EntryKind::Symlink), ("local", EntryKind::Directory)]),
        ("/repo/dir", vec![("local", EntryKind::File), ("run", EntryKind::File)]),
    ] {
        let listing = f.source().list_directory(Path::new(path)).unwrap();
        assert_eq!(listing.entries.iter().map(|e| (e.name.as_str(), e.kind)).collect::<Vec<_>>(), expected, "{path}");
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
    let absent = RevisionFileSource::new(&f.vcs, Path::new("/repo"), None, None);
    assert_eq!(absent.symlink_metadata(Path::new("/repo/lnk")), Err(NotFound), "symlink_metadata no revision");
    assert_eq!(absent.read_link(Path::new("/repo/lnk")), Err(NotFound), "read_link no revision");
}

#[test]
fn link_contract() {
    file_source_commit_link_contract(|fixture| {
        let root = Path::new("/repo");
        let leak = |bytes: &[u8]| -> &'static [u8] { bytes.to_vec().leak() };
        let files = fixture.files.iter().map(|(path, bytes)| (leak(path.as_bytes()), File, leak(bytes)));
        let links = fixture.links.iter().map(|(path, target)| (leak(path.as_bytes()), Link, leak(target.as_bytes())));
        let rows: Vec<_> = files.chain(links).collect();
        ContractSubject {
            source: Box::new(RevisionFileSource::new(
                Box::leak(Box::new(TreeVcs::new(&rows))), root, Some(Box::leak(Box::new(Revision("tip".into())))), None,
            )),
            root: root.into(),
            modified_at: None,
            has_identity: false,
            keep: Box::new(()),
        }
    });
}

#[test]
fn paths_outside_the_root() {
    let f = Fixture::new();
    let source = RevisionFileSource::new(&f.vcs, Path::new("/repo/dir"), Some(&f.tip), f.source().held);
    let read = source.read_file(Path::new("/repo/edited"), 4).map(|r| r.bytes);
    assert_eq!(read, Ok(Some(b"new".to_vec())), "read_file");
    assert_eq!(source.metadata(Path::new("/repo/edited")).map(|m| m.size), Ok(3), "metadata");
    assert_eq!(source.canonicalize(Path::new("/repo/alias")), Ok("/repo/edited".into()), "canonicalize");
    assert!(source.is_dir(Path::new("/repo/local")), "is_dir");
    let names = source.list_directory(Path::new("/repo")).map(|l| l.entries.into_iter().map(|e| e.name).collect());
    assert_eq!(names, Ok(vec!["alias".to_string(), "dir".into(), "edited".into(), "local".into()]), "list_directory");
    assert_eq!(source.symlink_metadata(Path::new("/repo/alias")).map(|m| m.kind), Ok(EntryKind::Symlink), "symlink_metadata");
    assert_eq!(source.read_link(Path::new("/repo/alias")), Ok("edited".into()), "read_link");
    assert_eq!(source.unnamed_paths(Path::new("/repo")), Ok(vec![]), "unnamed_paths");
    let commit = RevisionFileSource::new(&f.vcs, Path::new("/repo/dir"), Some(&f.tip), None);
    for path in ["/repo/edited", "/repo/alias", "/repo/local", "/repo"] {
        let path = Path::new(path);
        assert_eq!(commit.read_file(path, 4), Err(NotFound), "commit read_file {path:?}");
        assert_eq!(commit.metadata(path), Err(NotFound), "commit metadata {path:?}");
        assert_eq!(commit.canonicalize(path), Err(NotFound), "commit canonicalize {path:?}");
        assert!(!commit.is_dir(path), "commit is_dir {path:?}");
        assert_eq!(commit.list_directory(path), Err(NotFound), "commit list_directory {path:?}");
        assert_eq!(commit.unnamed_paths(path), Err(NotFound), "commit unnamed_paths {path:?}");
        assert_eq!(commit.symlink_metadata(path), Err(NotFound), "commit symlink_metadata {path:?}");
        assert_eq!(commit.read_link(path), Err(NotFound), "commit read_link {path:?}");
    }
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
    let source = RevisionFileSource::new(&f.vcs, Path::new("/repo"), Some(&f.tip), Some(HeldPaths {
        source: &held, is_held: &|_| false,
    }));
    let path = Path::new("/alias-root/edited");
    assert_eq!(source.read_file(path, 4).map(|r| r.bytes), Ok(Some(b"new".to_vec())));
    assert_eq!(source.canonicalize(path), Ok("/repo/edited".into()));
    assert!(f.vcs.calls.lock().unwrap().is_empty());
}
