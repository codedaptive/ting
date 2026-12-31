// codechi:test zut
use std::path::Path;
use super::raw_path::raw_path;

#[test]
fn joins_raw_paths() {
    for (label, rel, expected) in [
        ("empty", &b""[..], "/repo"),
        ("nested", &b"dir/file"[..], "/repo/dir/file"),
        ("newline", &b"run\npiece"[..], "/repo/run\npiece"),
    ] {
        assert_eq!(raw_path(Path::new("/repo"), rel), Path::new(expected), "{label}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        for (label, name) in [("invalid", &b"bad\xff.rs"[..]), ("pair", &b"\xff\xfepair.rs"[..])] {
            let path = raw_path(Path::new("/repo"), name);
            assert_eq!(path.file_name().unwrap().as_bytes(), name, "{label}");
            assert_eq!(path.to_str(), None, "{label}");
        }
    }
}
