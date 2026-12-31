// codechi:test zut
use std::path::Path;
use ccvcslib::{RevisionEntry, RevisionEntryKind::*};
use crate::{FileRead, FileRequest, FileSourceError::*};
use crate::test_support::TreeVcs;
use super::revision_entries::RevisionEntries;
use super::revision_read::revision_read;

#[test]
fn reads_only_sized_regular_files_in_one_batch() {
    let vcs = TreeVcs::new(&[(b"d/run", ExecutableFile, b"go"), (b"big", File, b"large"), (b"l", Link, b"x"), (b"sub", NestedRepository, b"")]);
    let entries: RevisionEntries = [
        (b"d/run".to_vec(), RevisionEntry::new(ExecutableFile, "d/run", "d/run").with_size(Some(2))),
        (b"big".to_vec(), RevisionEntry::new(File, "big", "big").with_size(Some(5))),
        (b"l".to_vec(), RevisionEntry::new(Link, "l", "l").with_size(Some(1))),
        (b"sub".to_vec(), RevisionEntry::new(NestedRepository, "sub", "sub")),
        (b"unknown".to_vec(), RevisionEntry::new(File, "unknown", "unknown")),
    ].into_iter().collect();
    let rows = [
        ("exact", "d/run", None, Ok((2, Some(b"go".to_vec())))),
        ("tree oversize", "big", None, Ok((5, None))),
        ("absent, known oversize", "absent", Some(8), Err(NotFound)),
        ("folder", "d", None, Err(NotAFile)), ("link", "l", None, Err(NotAFile)),
        ("nested", "sub", None, Err(NotAFile)), ("missing", "missing", None, Err(NotFound)),
        ("duplicate", "d/run", None, Ok((2, Some(b"go".to_vec())))),
    ];
    let requests: Vec<_> = rows.iter().map(|(_, rel, size, _)| FileRequest { path: Path::new("/repo").join(rel), size: *size }).collect();
    let input: Vec<_> = requests.iter().zip(rows.iter()).map(|(r, (_, rel, _, _))| (r, rel.as_bytes())).collect();
    let actual = revision_read(&vcs, Path::new("/repo"), &Ok(&entries), &input, 2);
    assert_eq!(actual.len(), rows.len());
    for (((label, _, _, expected), request), result) in rows.into_iter().zip(&requests).zip(actual) {
        let expected = expected.map(|(size, bytes)| FileRead { path: request.path.clone(), size, modified_at: None, bytes });
        assert_eq!(result, expected, "{label}");
    }
    assert_eq!(*vcs.calls.lock().unwrap(), [("stored_contents_up_to", "d/run,d/run@3".into())]);
    let request = FileRequest { path: "/repo/unknown".into(), size: None };
    assert_eq!(
        revision_read(&vcs, Path::new("/repo"), &Ok(&entries), &[(&request, b"unknown")], 2),
        vec![Err(Io("no size for unknown at the revision".into()))],
        "unknown tree size",
    );
    let oversize = FileRequest { path: "/repo/absent".into(), size: Some(8) };
    let error = Err(Io("tree failed".into()));
    let result = revision_read(&vcs, Path::new("/repo"), &error, &[(&oversize, b"absent"), (&request, b"unknown")], 2);
    assert_eq!(result, vec![Err(Io("tree failed".into())), Err(Io("tree failed".into()))]);
    let mut broken = entries.clone();
    broken.insert(b"unknown".to_vec(), RevisionEntry::new(File, "missing-blob", "unknown").with_size(Some(1)));
    assert!(matches!(&revision_read(&vcs, Path::new("/repo"), &Ok(&broken), &[(&request, b"unknown")], 2)[0], Err(Io(_))), "blob failure");
    let unlimited = FileRequest { path: "/repo/d/run".into(), size: None };
    assert_eq!(revision_read(&vcs, Path::new("/repo"), &Ok(&entries), &[(&unlimited, b"d/run")], u64::MAX),
        vec![Ok(FileRead { path: unlimited.path, size: 2, modified_at: None, bytes: Some(b"go".to_vec()) })], "saturating limit");
    assert_eq!(vcs.calls.lock().unwrap().last(), Some(&("stored_contents_up_to", "d/run@18446744073709551615".into())));
    let mut short = TreeVcs::new(&[(b"d/run", ExecutableFile, b"go")]);
    short.short_reads = true;
    let request = FileRequest { path: "/repo/d/run".into(), size: None };
    let result = revision_read(&short, Path::new("/repo"), &Ok(&entries), &[(&request, b"d/run"), (&request, b"d/run")], 2);
    assert_eq!(result[0], Ok(FileRead { path: "/repo/d/run".into(), size: 2, modified_at: None, bytes: Some(b"go".to_vec()) }));
    assert!(matches!(&result[1], Err(Io(_))), "short blob response");
    let root = Path::new("/repo");
    for (name, given_size, limit, expected, calls) in [
        ("over limit", None, 1, (2, None), vec![]),
        ("within limit", None, 2, (2, Some(b"go".to_vec())), vec![("stored_contents_up_to", "d/run@3")]),
        ("known over limit", Some(2), 1, (2, None), vec![]),
    ] {
        vcs.calls.lock().unwrap().clear();
        let request = FileRequest { path: root.join("d/run"), size: given_size };
        assert_eq!(revision_read(&vcs, root, &Ok(&entries), &[(&request, b"d/run")], limit).remove(0).map(|r| (r.size, r.bytes)), Ok(expected), "{name}");
        let actual = vcs.calls.lock().unwrap();
        let actual: Vec<_> = actual.iter().map(|(method, path)| (*method, path.as_str())).collect();
        assert_eq!(actual, calls, "{name}");
    }
}
