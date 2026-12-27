// codechi:test zut
#[cfg(unix)]
#[test]
fn unnamed_keeps_kind_extension_and_raw_path() {
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    use crate::EntryKind::{File, Symlink};
    use super::revision_unnamed::revision_unnamed;

    for (label, name, kind, extension, lossy) in [
        ("source", &b"\xffsource.rs"[..], File, Some(&b"rs"[..]), "\u{fffd}source.rs"),
        ("no extension", &b"\xff"[..], File, None, "\u{fffd}"),
        ("leading dot", &b".\xff"[..], File, None, ".\u{fffd}"),
        ("pair", &b"\xff\xfepair.rs"[..], File, Some(&b"rs"[..]), "\u{fffd}\u{fffd}pair.rs"),
        ("link", &b"\xfflink.rs"[..], Symlink, Some(&b"rs"[..]), "\u{fffd}link.rs"),
    ] {
        let (entry, path) = revision_unnamed(Path::new("/repo"), name, kind);
        assert_eq!((entry.kind, entry.extension.as_deref(), entry.target, entry.lossy_name.as_str()),
            (kind, extension, None, lossy), "{label}");
        assert_eq!(path.parent(), Some(Path::new("/repo")), "{label}");
        assert_eq!(path.file_name().unwrap().as_bytes(), name, "{label}");
    }
}
