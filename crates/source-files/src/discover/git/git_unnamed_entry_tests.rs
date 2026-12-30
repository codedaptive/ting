use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use super::git_unnamed_entry;
use ::shared::EntryKind::{Directory, File};

#[test]
fn zut_git_unnamed_entry_cuts_at_the_first_invalid_component() {
    let root = Path::new("/repo");
    for (rel, folder, parent, raw, kind, name) in [
        (b"\xff.rs".as_slice(), false, "", b"/repo/\xff.rs".as_slice(), File, "�.rs"),
        (b"\xff.rs/", true, "", b"/repo/\xff.rs", Directory, "�.rs"),
        (b"src/\xff/keep.rs", false, "src/", b"/repo/src/\xff", Directory, "�"),
        (b"src/\xfe.rs", false, "src/", b"/repo/src/\xfe.rs", File, "�.rs"),
        (b"src/\xff.rs", false, "src/", b"/repo/src/\xff.rs", File, "�.rs"),
    ] {
        let record = git_unnamed_entry(root, "", Path::new(OsStr::from_bytes(rel)), folder).unwrap();
        assert_eq!(record.raw.as_os_str().as_bytes(), raw, "{rel:?}");
        assert_eq!(record.parent, parent, "{rel:?}");
        assert_eq!(record.entry.kind, kind, "{rel:?}");
        assert_eq!(record.entry.lossy_name, name, "{rel:?}");
        assert_eq!(record.entry.target, None, "{rel:?}");
    }
    assert!(git_unnamed_entry(root, "", Path::new("src/é.rs"), false).is_none());
}
