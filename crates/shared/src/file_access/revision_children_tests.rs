// codechi:test zut
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::Path;

use ccvcslib::{Revision, RevisionEntryKind::{File, Link}};
use crate::test_support::{FileSourceFixture, MemoryFileSource, TreeVcs};
use crate::{EntryKind, FileSource, FileSourceError::{Io, NotADirectory, NotFound}, HeldPaths, RevisionFileSource};
use super::revision_children::revision_children;

#[test]
fn lists_commit_and_held_children() {
    let root = Path::new("/repo");
    let tip = Revision("tip".into());
    let vcs = TreeVcs::new(&[
        (b"dir/a", File, b"a"), (b"dir/deleted", File, b"old"), (b"dir/sub/x", File, b"x"),
        (b"dir/z", Link, b"a"), (b"dir/\xffleft", File, b"left"), (b"absent/only", File, b"only"),
    ]);
    let held = MemoryFileSource::from_fixture(root, &FileSourceFixture {
        files: vec![("dir/z".into(), b"new".to_vec()), ("dir/a/disk".into(), vec![]), ("dir/ignored".into(), vec![])],
        links: vec![], dirs: vec![], others: vec![],
        unnamed: vec![
            (OsString::from_vec(b"dir/\xffheld".to_vec()), EntryKind::File),
            (OsString::from_vec(b"dir/\xffignored".to_vec()), EntryKind::File),
        ],
        unnamed_links: vec![],
    }, None, false);
    let commit = RevisionFileSource::new(&vcs, root, Some(&tip), None);
    let mixed = RevisionFileSource::new(&vcs, root, Some(&tip), Some(HeldPaths {
        source: &held,
        is_held: &|p| matches!(p, "dir" | "dir/z" | "dir/deleted" | "dir/\u{fffd}held"),
    }));
    let left_out = RevisionFileSource::new(&vcs, root, Some(&tip), Some(HeldPaths {
        source: &held,
        is_held: &|p| matches!(p, "dir/z" | "dir/deleted" | "dir/\u{fffd}held"),
    }));
    let blocked = MemoryFileSource::from_fixture(root, &FileSourceFixture {
        files: vec![("dir".into(), vec![])], links: vec![], dirs: vec![], others: vec![],
        unnamed: vec![], unnamed_links: vec![],
    }, None, false);
    let blocked_source = RevisionFileSource::new(&vcs, root, Some(&tip), Some(HeldPaths {
        source: &blocked,
        is_held: &|p| matches!(p, "dir/z" | "absent/held"),
    }));
    let looping = MemoryFileSource::from_fixture(root, &FileSourceFixture {
        files: vec![], links: vec![("dir".into(), "dir".into())], dirs: vec![], others: vec![],
        unnamed: vec![], unnamed_links: vec![],
    }, None, false);
    let looping_source = RevisionFileSource::new(&vcs, root, Some(&tip), Some(HeldPaths {
        source: &looping,
        is_held: &|p| matches!(p, "dir/z"),
    }));
    let holder: Option<&dyn FileSource> = Some(&held);
    for (label, source, rel, holder, expected) in [
        ("commit folder", &commit, "dir", None, Ok((
            vec![("a", EntryKind::File), ("deleted", EntryKind::File), ("sub", EntryKind::Directory), ("z", EntryKind::Symlink)],
            vec![("\u{fffd}left", &b"/repo/dir/\xffleft"[..])],
        ))),
        ("commit file", &commit, "dir/a", None, Err(NotADirectory)),
        ("absent path", &commit, "missing", None, Err(NotFound)),
        ("held folder", &mixed, "dir", holder, Ok((
            vec![("a", EntryKind::File), ("sub", EntryKind::Directory), ("z", EntryKind::File)],
            vec![("\u{fffd}held", &b"/repo/dir/\xffheld"[..]), ("\u{fffd}left", &b"/repo/dir/\xffleft"[..])],
        ))),
        ("left-out folder", &left_out, "dir", None, Ok((
            vec![("a", EntryKind::File), ("sub", EntryKind::Directory), ("z", EntryKind::File)],
            vec![("\u{fffd}held", &b"/repo/dir/\xffheld"[..]), ("\u{fffd}left", &b"/repo/dir/\xffleft"[..])],
        ))),
        ("held absent", &blocked_source, "absent", None, Ok((
            vec![("only", EntryKind::File)], vec![],
        ))),
        ("held error", &looping_source, "dir", None, Err(Io("too many symbolic links".into()))),
        ("held file at folder", &blocked_source, "dir", None, Ok((
            vec![("a", EntryKind::File), ("deleted", EntryKind::File), ("sub", EntryKind::Directory)],
            vec![("\u{fffd}left", &b"/repo/dir/\xffleft"[..])],
        ))),
    ] {
        let actual = revision_children(source, &root.join(rel), rel.as_bytes(), holder);
        let actual = actual.as_ref().map_err(Clone::clone).map(|(entries, unnamed)| (
            entries.iter().map(|e| (e.name.as_str(), e.kind)).collect::<Vec<_>>(),
            unnamed.iter().map(|(e, raw)| (e.lossy_name.as_str(), OsStr::as_bytes(raw.as_os_str()))).collect::<Vec<_>>(),
        ));
        assert_eq!(actual, expected, "{label}");
    }
}
