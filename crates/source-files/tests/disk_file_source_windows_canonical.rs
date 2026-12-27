// codechi:test zit
#![cfg(windows)]

use std::fs;
use std::path::Component;

use source_files::DiskFileSource;
use ::shared::sensitive_path::strip_win32_namespace_prefix;
use ::shared::test_support::TempDir;
use ::shared::FileSource;

#[test]
fn disk_file_source_canonicalize_returns_standard_absolute_paths() {
    let tmp = TempDir::new("disk-source-windows-canonical");
    let root = strip_win32_namespace_prefix(&tmp.path);
    let sub = root.join("sub");
    fs::create_dir(&sub).unwrap();
    fs::write(root.join("marker.txt"), b"root marker").unwrap();
    fs::write(sub.join("marker.txt"), b"sub marker").unwrap();
    fs::write(sub.join("file.txt"), b"file contents").unwrap();

    for (name, input, marker, expected) in [
        ("root", root.clone(), Some("marker.txt"), b"root marker".as_slice()),
        (
            "sub with parent component",
            root.join("sub").join("..").join("sub"),
            Some("marker.txt"),
            b"sub marker".as_slice(),
        ),
        ("file", sub.join("file.txt"), None, b"file contents".as_slice()),
    ] {
        let result = DiskFileSource
            .canonicalize(&input)
            .unwrap_or_else(|error| panic!("{name}: canonicalize failed: {error:?}"));
        let text = result.as_os_str().to_string_lossy();
        assert!(!text.starts_with(r"\\?\"), "{name}: verbatim path {text}");
        assert!(!text.starts_with(r"\\.\"), "{name}: device path {text}");
        assert!(result.is_absolute(), "{name}: not absolute: {result:?}");
        assert!(
            result.components().all(|part| !matches!(part, Component::CurDir | Component::ParentDir)),
            "{name}: not resolved: {result:?}"
        );
        let probe = marker.map_or_else(|| result.clone(), |file| result.join(file));
        let bytes = fs::read(&probe).unwrap_or_else(|error| panic!("{name}: read {probe:?} failed: {error}"));
        assert_eq!(bytes, expected, "{name}: wrong entry");
    }
}
