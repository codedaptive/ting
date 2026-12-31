// codechi:test zut
#[cfg(unix)]
#[test]
fn unnamed_keeps_kind_lossy_name_and_raw_path() {
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    use crate::EntryKind::{File, Symlink};
    use super::revision_unnamed::revision_unnamed;

    for (label, name, kind, lossy) in [
        ("source", &b"\xffsource.rs"[..], File, "\u{fffd}source.rs"),
        ("leading dot", &b".\xff"[..], File, ".\u{fffd}"),
        ("pair", &b"\xff\xfepair.rs"[..], File, "\u{fffd}\u{fffd}pair.rs"),
        ("link", &b"\xfflink.rs"[..], Symlink, "\u{fffd}link.rs"),
    ] {
        let (entry, path) = revision_unnamed(Path::new("/repo"), name, kind);
        assert_eq!((entry.kind, entry.target, entry.lossy_name.as_str()), (kind, None, lossy), "{label}");
        assert_eq!(path.parent(), Some(Path::new("/repo")), "{label}");
        assert_eq!(path.file_name().unwrap().as_bytes(), name, "{label}");
    }
}
