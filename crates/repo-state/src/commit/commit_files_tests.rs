// codechi:test zut
use std::collections::BTreeMap;
use std::path::Path;

use super::commit_files::commit_files;
use super::revision_vcs::RevisionVcs;
use crate::{Revision, RevisionEntry, RevisionEntryKind};

fn entry(kind: RevisionEntryKind, path: &[u8], size: Option<u64>) -> RevisionEntry {
    RevisionEntry::new(kind, format!("id-{}", String::from_utf8_lossy(path)), String::from_utf8_lossy(path))
        .with_path_bytes(path.to_vec())
        .with_size(size)
}

#[test]
fn commit_files_lists_the_files_a_tree_may_hold_with_their_blob_ids() {
    use RevisionEntryKind::{ExecutableFile, File, Folder, Link, NestedRepository};
    #[rustfmt::skip]
    let rows: [(&str, RevisionEntry, bool); 19] = [
        ("a file", entry(File, b"src/a.rs", Some(10)), true),
        ("an executable file", entry(ExecutableFile, b"run.sh", Some(10)), true),
        ("a file of exactly the limit", entry(File, b"big.rs", Some(100)), true),
        ("a file of unknown size", entry(File, b"unknown.rs", None), true),
        ("a dotted name that is not a dot part", entry(File, b".gitignore", Some(1)), true),
        ("a name holding two dots", entry(File, b"a..b/c.rs", Some(1)), true),
        ("a file over the limit, by its size", entry(File, b"huge.rs", Some(101)), false),
        ("a link", entry(Link, b"link", Some(4)), false),
        ("a nested repository", entry(NestedRepository, b"sub", None), false),
        ("a folder", entry(Folder, b"dir", None), false),
        ("a name that is not valid UTF-8", entry(File, b"bad\xff.rs", Some(1)), false),
        ("an absolute path", entry(File, b"/etc/passwd", Some(1)), false),
        ("a parent part first", entry(File, b"../escape.rs", Some(1)), false),
        ("a parent part inside", entry(File, b"a/../../escape.rs", Some(1)), false),
        ("a current part first", entry(File, b"./a.rs", Some(1)), false),
        ("a current part inside", entry(File, b"a/./b.rs", Some(1)), false),
        ("an empty part inside", entry(File, b"a//b.rs", Some(1)), false),
        ("an empty last part", entry(File, b"a/", Some(1)), false),
        ("only a parent part", entry(File, b"..", Some(1)), false),
    ];
    for (row, entry, kept) in rows {
        let path = entry.path.clone();
        let answer = vec![entry];
        let vcs = RevisionVcs {
            files_at_revision: Box::new(move |revision: &Revision| {
                assert_eq!(revision, &Revision("c1".into()));
                Ok(answer.clone())
            }),
            ..RevisionVcs::default()
        };
        let expected: BTreeMap<String, String> =
            if kept { BTreeMap::from([(path.clone(), format!("id-{path}"))]) } else { BTreeMap::new() };
        let listed = commit_files(&vcs, Path::new("/repo"), &Revision("c1".into()), 100).unwrap();
        assert_eq!(listed, expected, "{row}");
    }
}
