// codechi:test zut
#![cfg(unix)]

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use super::is_python_script_at::is_python_script_at;

#[test]
fn zut_is_python_script_at_reads_raw_unnamed_paths() {
    let root = Path::new("/nonexistent-tessera-python-at");
    let mut large = b"#!/usr/bin/env python3\n".to_vec();
    large.resize(1_048_577, b'x');
    let fixture = FileSourceFixture {
        files: vec![
            ("script".into(), b"#!/usr/bin/env python3\nprint('hi')\n".to_vec()),
            ("plain".into(), b"plain words\n".to_vec()),
            ("large".into(), large),
            ("invalid".into(), b"#!python3 \xff\n".to_vec()),
        ],
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: ["script", "plain", "large", "invalid"].into_iter().map(|name| {
            (OsString::from_vec([b"\xff".as_slice(), name.as_bytes()].concat()), name.into())
        }).collect(),
    };
    let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
    for (name, expected) in [("script", true), ("plain", false), ("large", false), ("missing", false), ("invalid", false)] {
        let path = root.join(OsString::from_vec([b"\xff".as_slice(), name.as_bytes()].concat()));
        assert_eq!(is_python_script_at(&files, &path), expected, "{name}");
    }
}
