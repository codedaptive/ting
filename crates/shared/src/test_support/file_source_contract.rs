use crate::{DirEntry, DirListing, DirState, EntryKind, FileRead, FileRequest, FileSourceError};

use super::{sorted_listing::sorted_listing, ContractSubject, FileSourceFixture};

pub fn file_source_contract(build: impl FnOnce(&FileSourceFixture) -> ContractSubject) {
    let subject = build(&FileSourceFixture::contract());
    check_reads(&subject);
    check_directories(&subject);
    check_paths(&subject);
    super::file_source_link_contract::check_links(&subject, false);
}

fn check_reads(subject: &ContractSubject) {
    let root = &subject.root;
    let source = &subject.source;
    let file = |path: &str, size, bytes| Ok(FileRead {
        path: root.join(path),
        size,
        modified_at: None,
        bytes,
    });
    let ten = file("ten.txt", 10, Some(b"0123456789".to_vec()));
    let big = file("big.txt", 20, None);
    let rows = [
        ("exact limit", "ten.txt", None, true, ten.clone()),
        ("actual over limit", "big.txt", None, true, big.clone()),
        ("known exact size", "dir/b.rs", Some(9), true, file("dir/b.rs", 9, Some(b"fn b() {}".to_vec()))),
        ("source-given oversize", "big.txt", Some(20), false, file("big.txt", 20, None)),
        ("other", "fifo", None, true, Err(FileSourceError::NotAFile)),
        ("file link", "link.txt", None, true, file("link.txt", 10, Some(b"0123456789".to_vec()))),
        ("large link", "biglink", None, true, file("biglink", 20, None)),
        ("directory link", "dirlink", None, true, Err(FileSourceError::NotAFile)),
        ("broken link", "broken", None, true, Err(FileSourceError::NotFound)),
        ("missing", "missing.txt", None, true, Err(FileSourceError::NotFound)),
        ("directory", "dir", None, true, Err(FileSourceError::NotAFile)),
        ("wrong small size", "ten.txt", Some(1), true, ten.clone()),
        ("wrong small size for big file", "big.txt", Some(1), true, big),
    ];
    let requests: Vec<_> = rows.iter().map(|(_, path, size, _, _)| FileRequest {
        path: root.join(path),
        size: *size,
    }).collect();
    let check = |name: &str, mut actual: Result<FileRead, FileSourceError>, expected, looked_up| {
        if let Ok(read) = &mut actual {
            assert_eq!(
                read.modified_at.take(),
                if looked_up { subject.modified_at } else { None },
                "modified_at: {name}"
            );
        }
        assert_eq!(actual, expected, "{name}");
    };
    let results = source.read_files(&requests, 10);
    assert_eq!(results.len(), rows.len(), "read_files result count");
    for ((name, _, _, looked_up, expected), actual) in rows.into_iter().zip(results) {
        check(name, actual, expected, looked_up);
    }
    assert_eq!(source.read_files(&[], 10), vec![], "read_files: empty batch");
    for (name, path, expected) in [
        ("read_file: exact limit", "ten.txt", ten),
        ("read_file: other", "fifo", Err(FileSourceError::NotAFile)),
        ("read_file: missing", "missing.txt", Err(FileSourceError::NotFound)),
    ] {
        check(name, source.read_file(&root.join(path), 10), expected, true);
    }

    let request = |name: &str| FileRequest { path: root.join(name), size: None };
    assert!(matches!(source.read_files(&[request("loop")], 10).as_slice(), [Err(FileSourceError::Io(_))]));
    let whole = file("big.txt", 20, Some(b"01234567890123456789".to_vec()));
    let mut results = source.read_files(&[request("big.txt")], u64::MAX);
    assert_eq!(results.len(), 1, "read_files: unlimited");
    check("read_files: unlimited", results.remove(0), whole.clone(), true);
    check("read_file: unlimited", source.read_file(&root.join("big.txt"), u64::MAX), whole, true);
}

fn check_directories(subject: &ContractSubject) {
    use EntryKind::{Directory, File, Other, Symlink};
    let root = &subject.root;
    let source = &subject.source;
    let entry = |name: &str, kind| DirEntry { name: name.into(), kind };
    let nested = DirListing { entries: vec![entry("b.rs", File), entry("sub", Directory)], unnamed: vec![] };
    let top = DirListing {
        entries: vec![
            entry("bad.txt", File),
            entry("big.txt", File),
            entry("biglink", Symlink),
            entry("broken", Symlink),
            entry("dir", Directory),
            entry("dirlink", Symlink),
            entry("empty", Directory),
            entry("fifo", Other),
            entry("link.txt", Symlink),
            entry("loop", Symlink),
            entry("ten.txt", File),
        ],
        unnamed: vec![],
    };
    let directories = [
        ("root", "", Ok(top)),
        ("nested", "dir", Ok(nested.clone())),
        ("directory link", "dirlink", Ok(nested)),
        ("empty", "empty", Ok(DirListing::default())),
        ("missing", "missing.txt", Err(FileSourceError::NotFound)),
        ("file", "ten.txt", Err(FileSourceError::NotADirectory)),
    ];
    for (name, path, expected) in directories {
        let actual = source.list_directory(&root.join(path));
        assert_eq!(actual.map(sorted_listing), expected.map(sorted_listing), "list_directory: {name}");
    }
    for (path, expected) in [
        ("dirlink", true), ("broken", false), ("fifo", false),
        ("", true), ("dir", true), ("dir/sub", true), ("empty", true), ("ten.txt", false), ("missing.txt", false),
    ] {
        assert_eq!(source.is_dir(&root.join(path)), expected, "is_dir: {path}");
        assert_eq!(
            source.dir_state(&root.join(path)),
            if expected { DirState::Dir } else { DirState::NotDir },
            "dir_state: {path}"
        );
    }
}

fn check_paths(subject: &ContractSubject) {
    let root = &subject.root;
    let source = &subject.source;
    for (path, expected) in [
        ("fifo", Ok(root.join("fifo"))),
        ("ten.txt", Ok(root.join("ten.txt"))),
        ("link.txt", Ok(root.join("ten.txt"))),
        ("dirlink/b.rs", Ok(root.join("dir/b.rs"))),
        ("missing.txt", Err(FileSourceError::NotFound)),
        ("broken", Err(FileSourceError::NotFound)),
    ] {
        assert_eq!(source.canonicalize(&root.join(path)), expected, "canonicalize: {path}");
    }
    assert!(matches!(source.canonicalize(&root.join("loop")), Err(FileSourceError::Io(_))));
    let [ten, link, big, dir, dirlink] = [
        ("ten.txt", EntryKind::File, Some(10)),
        ("link.txt", EntryKind::File, Some(10)),
        ("big.txt", EntryKind::File, Some(20)),
        ("dir", EntryKind::Directory, None),
        ("dirlink", EntryKind::Directory, None),
    ].map(|(path, kind, size)| {
        let metadata = source.metadata(&root.join(path)).unwrap_or_else(|e| panic!("metadata: {path}: {e:?}"));
        assert_eq!(metadata.kind, kind, "metadata kind: {path}");
        if let Some(expected) = size {
            assert_eq!(metadata.size, expected, "metadata size: {path}");
        }
        assert_eq!(metadata.modified_at, subject.modified_at, "metadata time: {path}");
        assert_eq!(metadata.identity.is_some(), subject.has_identity, "metadata identity: {path}");
        metadata.identity
    });
    if subject.has_identity {
        assert_eq!(link, ten, "link.txt target");
        assert_eq!(dirlink, dir, "dirlink target");
        assert_ne!(ten, big, "ten.txt and big.txt");
        assert_ne!(ten, dir, "ten.txt and dir");
        assert_ne!(big, dir, "big.txt and dir");
    }
    assert_eq!(source.metadata(&root.join("missing.txt")), Err(FileSourceError::NotFound));
    assert_eq!(source.metadata(&root.join("fifo")), Err(FileSourceError::NotAFile), "metadata: fifo");
    assert!(matches!(source.metadata(&root.join("loop")), Err(FileSourceError::Io(_))));
    for (path, expected) in [
        ("ten.txt", true), ("dir", true), ("link.txt", true), ("broken", false),
        ("fifo", true), ("missing.txt", false), ("loop", false),
    ] {
        assert_eq!(source.exists(&root.join(path)), expected, "exists: {path}");
    }
}
