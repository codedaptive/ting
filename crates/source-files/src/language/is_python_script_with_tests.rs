use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use super::is_python_script_with;

#[test]
fn reads_only_the_first_line_of_bounded_extensionless_files() {
    let mut large = b"#!python3\n".to_vec();
    large.resize(1_048_577, b' ');
    let root = Path::new("/nonexistent-tessera-fixture");
    let fixture = FileSourceFixture {
        files: vec![
            ("run".into(), b"#!/usr/bin/env python3\n\xff".to_vec()),
            ("deploy".into(), b"#!/bin/sh\n".to_vec()),
            ("run.txt".into(), b"#!python3".to_vec()),
            ("invalid".into(), b"#!python3 \xff\n".to_vec()),
            ("large".into(), large),
        ],
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
    for (name, dir, expected) in [
        ("run", Some(root), true),
        ("deploy", Some(root), false),
        ("run.txt", Some(root), false),
        ("run", None, false),
        ("missing", Some(root), false),
        ("invalid", Some(root), false),
        ("large", Some(root), false),
    ] {
        assert_eq!(is_python_script_with(&files, name, dir), expected, "{name} {dir:?}");
    }
}
