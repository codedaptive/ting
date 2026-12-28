// codechi:test zut
use std::path::Path;

use super::EntryKind::{File, Symlink};
use super::{LinkTarget, UnnamedEntry};

#[test]
fn new() {
    #[cfg(unix)]
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

    let rs = Some(b"rs".as_slice());
    for (path, kind, name, target, extension) in [
        (Path::new("/repo/main.rs"), File, "main.rs", None, rs),
        (Path::new("/repo/notes"), File, "notes", None, None),
        (Path::new("/repo/.hidden"), File, ".hidden", None, None),
        (Path::new("/repo/a.tar.gz"), File, "a.tar.gz", None, Some(&b"gz"[..])),
        (Path::new("/repo/link.rs"), Symlink, "alias", Some(LinkTarget::Followed(File)), rs),
        #[cfg(unix)]
        (Path::new(OsStr::from_bytes(b"\xffsrc.rs")), File, "\u{fffd}src.rs", None, rs),
        #[cfg(unix)]
        (Path::new(OsStr::from_bytes(b"\xff")), File, "\u{fffd}", None, None),
        #[cfg(unix)]
        (Path::new(OsStr::from_bytes(b".\xff")), File, ".\u{fffd}", None, None),
        #[cfg(unix)]
        (Path::new(OsStr::from_bytes(b"\xff\xfepair.rs")), File, "\u{fffd}\u{fffd}pair.rs", None, rs),
        #[cfg(unix)]
        (Path::new(OsStr::from_bytes(b"\xfflink.rs")), Symlink, "\u{fffd}link.rs", None, rs),
    ] {
        let entry = UnnamedEntry::new(path, kind, name.into(), target);
        assert_eq!(entry.extension.as_deref(), extension, "{path:?}");
        assert_eq!(entry.kind, kind, "{path:?}");
        assert_eq!(entry.lossy_name, name, "{path:?}");
        assert_eq!(entry.target, target, "{path:?}");
    }
}
