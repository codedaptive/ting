use crate::EntryKind::{Directory, File, Symlink};
use crate::LinkTarget::{Broken, CannotFollow, Followed};
use crate::{DirEntry, DirListing, UnnamedEntry};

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
        ],
    };
    let nested = DirListing {
        entries: vec![],
        unnamed: vec![unnamed(File, Some(b"rs".to_vec()), None, "\u{FFFD}nested.rs")],
    };
    for (path, expected) in [(&subject.root, top), (&subject.root.join("dir"), nested)] {
        let actual = subject.source.list_directory(path);
        assert_eq!(actual.map(sorted_listing), Ok(sorted_listing(expected)), "list_directory: {path:?}");
    }
}
