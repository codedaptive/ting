use std::path::Path;

use super::detect_language_with;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;

#[test]
fn theme_marker_decides_template_json() {
    let root = Path::new("/nonexistent-tessera-fixture");
    for (name, expected) in [("layout/theme.liquid", Language::Liquid), ("other", Language::Unknown)] {
        let fixture = FileSourceFixture {
            files: vec![(name.into(), vec![])],
            links: vec![],
            dirs: vec![],
            others: vec![],
            unnamed: vec![],
            unnamed_links: vec![],
        };
        let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
        assert_eq!(detect_language_with(&files, "templates/x.json", None, None, Some(root)), expected, "{name}");
    }
}

#[test]
fn detects_python_from_supplied_text_or_file() {
    let root = Path::new("/nonexistent-tessera-fixture");
    let fixture = FileSourceFixture {
        files: vec![("tool".into(), b"#!/usr/bin/python3\n".to_vec())],
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
    for (path, source, expected) in [
        ("missing", Some("#!/usr/bin/env python3\n"), Language::Python),
        ("tool", None, Language::Python),
        ("tool", Some("#!/bin/sh\n"), Language::Unknown),
        ("x.rs", Some("#!python3\n"), Language::Rust),
    ] {
        assert_eq!(detect_language_with(&files, path, source, None, Some(root)), expected, "{path} {source:?}");
    }
}
