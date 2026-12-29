// codechi:test zit
#![cfg(windows)]

use std::fs;
use std::io::ErrorKind;

use source_files::DiskFileSource;
use ::shared::test_support::TempDir;
use ::shared::{FileSource, FileSourceError};

#[test]
fn metadata_reports_error_for_child_of_file() {
    let tmp = TempDir::new("disk-source-windows-child");
    let file = tmp.join("file");
    fs::write(&file, b"data").unwrap();
    let child = file.join("child");
    let expected = match fs::metadata(&child).unwrap_err().kind() {
        ErrorKind::NotADirectory => FileSourceError::NotADirectory,
        ErrorKind::NotFound => FileSourceError::NotFound,
        kind => panic!("unexpected metadata error kind: {kind:?}"),
    };
    assert_eq!(DiskFileSource.metadata(&child), Err(expected));
}
