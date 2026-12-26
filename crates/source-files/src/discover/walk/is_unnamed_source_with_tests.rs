// codechi:test zut
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use super::is_unnamed_source_with::is_unnamed_source_with;
use crate::is_source_file_with;

#[test]
fn zut_is_unnamed_source_with_uses_the_raw_path_for_extensionless_names() {
    let root = Path::new("/nonexistent-tessera-fixture");
    let fixture = FileSourceFixture {
        files: vec![
            ("tool".into(), b"#!/usr/bin/python3\n".to_vec()),
            ("plain".into(), b"plain text\n".to_vec()),
        ],
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![
            (OsString::from_vec(b"\xffscript".to_vec()), "tool".into()),
            (OsString::from_vec(b"\xffplain".to_vec()), "plain".into()),
        ],
    };
    let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
    assert!(is_source_file_with(&files, "tool", None, Some(root)));
    let script = root.join(OsString::from_vec(b"\xffscript".to_vec()));
    let plain = root.join(OsString::from_vec(b"\xffplain".to_vec()));
    for (lossy, raw, expected) in [
        ("tool", None, false),
        ("x.rs", None, true),
        ("\u{fffd}script", Some(script.as_path()), true),
        ("\u{fffd}plain", Some(plain.as_path()), false),
    ] {
        assert_eq!(is_unnamed_source_with(&files, lossy, raw, None, Some(root)), expected, "{lossy}");
    }
}
