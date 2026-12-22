use std::path::Path;

use super::is_source_file_with;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

#[test]
fn theme_marker_decides_template_json() {
    let root = Path::new("/nonexistent-tessera-fixture");
    for (name, expected) in [("layout/theme.liquid", true), ("other", false)] {
        let fixture = FileSourceFixture {
            files: vec![(name.into(), vec![])],
            links: vec![],
            dirs: vec![],
            others: vec![],
            unnamed: vec![],
            unnamed_links: vec![],
        };
        let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
        assert_eq!(is_source_file_with(&files, "templates/x.json", None, Some(root)), expected, "{name}");
    }
}

#[test]
fn discovers_extensionless_python_scripts() {
    let root = Path::new("/nonexistent-tessera-fixture");
    let fixture = FileSourceFixture {
        files: vec![
            ("bin/tool".into(), b"#!/usr/bin/env python3\n".to_vec()),
            ("bin/deploy".into(), b"#!/bin/sh\n".to_vec()),
            ("v1.2/land".into(), b"#!/usr/bin/python3\n".to_vec()),
        ],
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
    for (path, expected) in [("bin/tool", true), ("bin/deploy", false), ("v1.2/land", true)] {
        assert_eq!(is_source_file_with(&files, path, None, Some(root)), expected, "{path}");
    }
}
