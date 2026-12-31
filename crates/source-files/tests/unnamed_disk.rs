// codechi:test zit
#![cfg(unix)]

use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::{OsStrExt, OsStringExt};

use shared::test_repo::TempDir;
use shared::FileSource;
use source_files::{scan_directory_with_options, DiskFileSource, ScanConfig, ScanSkipStats};

#[test]
#[cfg_attr(target_os = "macos", ignore = "APFS refuses a file name that is not UTF-8")]
fn disk_unnamed_paths_give_raw_paths_in_listing_order() {
    let tree = TempDir::new("unnamed-disk-paths");
    let script = b"#!/usr/bin/env python3\nprint('hi')\n";
    for (name, body) in [
        (b"\xff".as_slice(), b"first".as_slice()),
        (b"\xfe".as_slice(), b"second".as_slice()),
        (b"\xffrun".as_slice(), script.as_slice()),
        (b"named".as_slice(), b"named".as_slice()),
    ] {
        fs::write(tree.path.join(OsString::from_vec(name.to_vec())), body).unwrap();
    }
    let paths = DiskFileSource.unnamed_paths(&tree.path).unwrap();
    let listing = DiskFileSource.list_directory(&tree.path).unwrap();
    assert_eq!(paths.iter().map(|(entry, _)| entry.clone()).collect::<Vec<_>>(), listing.unnamed);
    assert_eq!(paths.len(), 3);
    for (entry, path) in &paths {
        assert_eq!(path.parent(), Some(tree.path.as_path()));
        assert!(path.file_name().unwrap().to_str().is_none());
        assert_eq!(path.file_name().unwrap().to_string_lossy(), entry.lossy_name);
    }
    let twins: Vec<_> = paths.iter().filter(|(entry, _)| entry.lossy_name == "\u{fffd}")
        .map(|(_, path)| path.file_name().unwrap().as_bytes()).collect();
    assert_eq!(twins, [b"\xfe".as_slice(), b"\xff".as_slice()]);
    let script_path = &paths.iter().find(|(_, path)| path.file_name().unwrap().as_bytes() == b"\xffrun").unwrap().1;
    assert_eq!(DiskFileSource.read_file(script_path, 1_048_576).unwrap().bytes.as_deref(), Some(script.as_slice()));
}

#[test]
#[cfg_attr(target_os = "macos", ignore = "APFS refuses a file name that is not UTF-8")]
fn walk_counts_an_unnamed_python_script_once() {
    let script = b"#!/usr/bin/env python3\nprint('hi')\n".to_vec();
    let mut large = script.clone();
    large.resize(1_048_577, b'x');
    for (name, body, ignored, expected) in [
        ("script", script.clone(), false, 1),
        ("plain", b"plain text\n".to_vec(), false, 0),
        ("oversized", large, false, 0),
        ("included script", script, true, 1),
    ] {
        let tree = TempDir::new("unnamed-disk-walk");
        fs::create_dir(tree.path.join("gen")).unwrap();
        fs::write(tree.path.join("gen").join(OsString::from_vec(b"\xffrun".to_vec())), body).unwrap();
        fs::write(tree.path.join("gen/keep.rs"), b"fn main() {}\n").unwrap();
        if ignored {
            fs::write(tree.path.join(".gitignore"), b"gen/\n").unwrap();
        }
        let config = ScanConfig {
            include: if ignored { vec!["gen/**".into()] } else { vec![] },
            ..Default::default()
        };
        let mut stats = ScanSkipStats::default();
        let listing = scan_directory_with_options(&tree.path, &config, None, Some(&mut stats));
        assert_eq!(listing, ["gen/keep.rs"], "{name}");
        assert_eq!(stats.not_indexed_unnamed, expected, "{name}");
    }
}
