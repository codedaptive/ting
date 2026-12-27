// codechi:test zut
use super::FileSourceError;

#[test]
fn file_source_error_display() {
    for (error, expected) in [
        (FileSourceError::NotFound, "file not found"),
        (FileSourceError::NotAFile, "not a file"),
        (FileSourceError::NotALink, "not a symbolic link"),
        (FileSourceError::NotADirectory, "not a directory"),
        (FileSourceError::Io("disk gone".into()), "file read failed: disk gone"),
    ] {
        assert_eq!(error.to_string(), expected);
    }
}
