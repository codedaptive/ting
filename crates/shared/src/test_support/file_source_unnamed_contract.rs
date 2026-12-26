use crate::EntryKind::{Directory, File, Symlink};
use crate::LinkTarget::{Broken, CannotFollow, Followed};
use crate::{DirEntry, DirListing, FileRead, FileRequest, UnnamedEntry};

use super::{sorted_listing::sorted_listing, ContractSubject, FileSourceFixture};

pub fn file_source_unnamed_contract(build: impl FnOnce(&FileSourceFixture) -> ContractSubject) {
    let subject = build(&FileSourceFixture::unnamed_contract());
    let unnamed = |kind, extension, target, name: &str| UnnamedEntry {
        kind,
        extension,
        target,
        lossy_name: name.into(),
    };
    let top = DirListing {
        entries: vec![
            DirEntry { name: "dir".into(), kind: Directory },
            DirEntry { name: "target.txt".into(), kind: File },
            DirEntry { name: "main.rs".into(), kind: File },
            DirEntry { name: "script".into(), kind: File },
            DirEntry { name: "notes".into(), kind: File },
            DirEntry { name: "cycle".into(), kind: Symlink },
        ],
        unnamed: vec![
            unnamed(File, Some(b"rs".to_vec()), None, "\u{FFFD}source.rs"),
            unnamed(File, Some(b"rs".to_vec()), None, "\u{FFFD}\u{FFFD}pair.rs"),
            unnamed(File, Some(b"bin".to_vec()), None, "\u{FFFD}data.bin"),
            unnamed(Directory, None, None, "\u{FFFD}dir"),
            unnamed(Symlink, Some(b"txt".to_vec()), Some(Followed(File)), "\u{FFFD}filelink"),
            unnamed(Symlink, Some(b"rs".to_vec()), Some(Followed(File)), "\u{FFFD}srclink"),
            unnamed(Symlink, Some(b"rs".to_vec()), Some(Followed(File)), "\u{FFFD}datalink.bin"),
            unnamed(Symlink, Some(b"d".to_vec()), Some(Followed(Directory)), "\u{FFFD}dirlink.d"),
            unnamed(Symlink, Some(b"rs".to_vec()), Some(Broken), "\u{FFFD}broken.rs"),
            unnamed(Symlink, Some(b"rs".to_vec()), Some(CannotFollow), "\u{FFFD}loop.rs"),
            unnamed(Symlink, None, Some(Followed(File)), "\u{FFFD}run"),
            unnamed(Symlink, None, Some(Followed(File)), "\u{FFFD}readme"),
        ],
    };
    let nested = DirListing {
        entries: vec![],
        unnamed: vec![
            unnamed(File, Some(b"rs".to_vec()), None, "\u{FFFD}nested.rs"),
            unnamed(File, Some(b"rs".to_vec()), None, "\u{FFFD}alpha.rs"),
        ],
    };
    check_unnamed_paths(&subject, &top, &nested);
    for (path, expected) in [(&subject.root, top), (&subject.root.join("dir"), nested)] {
        let actual = subject.source.list_directory(path);
        assert_eq!(actual.map(sorted_listing), Ok(sorted_listing(expected)), "list_directory: {path:?}");
    }
}

fn check_unnamed_paths(subject: &ContractSubject, top: &DirListing, nested: &DirListing) {
    let root = &subject.root;
    let source = &subject.source;
    let paths = source.unnamed_paths(root).expect("unnamed_paths: root");
    let nested_root = root.join("dir");
    let nested_paths = source.unnamed_paths(&nested_root).expect("unnamed_paths: nested");
    for (name, dir, actual, expected) in [
        ("root", root, &paths, top),
        ("nested", &nested_root, &nested_paths, nested),
    ] {
        let entries: Vec<_> = actual.iter().map(|(entry, _)| entry.clone()).collect();
        let listed = source.list_directory(dir).expect("list_directory").unnamed;
        assert_eq!(entries, listed, "unnamed_paths order matches list_directory: {name}");
        let mut entries = entries;
        entries.sort();
        let mut expected_entries = expected.unnamed.clone();
        expected_entries.sort();
        assert_eq!(entries, expected_entries, "unnamed_paths entries: {name}");
        for (entry, path) in actual {
            assert_eq!(path.parent(), Some(dir.as_path()), "unnamed_paths parent: {name}: {entry:?}");
            let file_name = path.file_name().expect("unnamed_paths filename");
            assert_eq!(file_name.to_str(), None, "unnamed_paths raw name: {name}: {entry:?}");
            assert_eq!(file_name.to_string_lossy(), entry.lossy_name, "unnamed_paths lossy name: {name}");
        }
    }
    let path = |name: &str| {
        paths.iter().find(|(entry, _)| entry.lossy_name == name)
            .unwrap_or_else(|| panic!("unnamed_paths missing: {name}"))
            .1.clone()
    };
    for (name, lossy, size, bytes) in [
        ("shebang", "\u{FFFD}run", 35, b"#!/usr/bin/env python3\nprint('hi')\n".as_slice()),
        ("no shebang", "\u{FFFD}readme", 12, b"plain words\n".as_slice()),
        ("plain file", "\u{FFFD}source.rs", 0, b"".as_slice()),
    ] {
        let path = path(lossy);
        let mut actual = source.read_file(&path, 64);
        if let Ok(read) = &mut actual {
            assert_eq!(read.modified_at.take(), subject.modified_at, "read_file modified_at: {name}");
        }
        assert_eq!(actual, Ok(FileRead { path, size, modified_at: None, bytes: Some(bytes.to_vec()) }), "read_file: {name}");
    }
    let path = path("\u{FFFD}data.bin");
    assert_eq!(
        source.read_files(&[FileRequest { path: path.clone(), size: Some(1000) }], 64),
        vec![Ok(FileRead { path, size: 1000, modified_at: None, bytes: None })],
        "read_files: over limit, known size"
    );
}
