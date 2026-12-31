// codechi:test zut
use super::read_error_entry::read_error_entry;
use ::shared::Severity;
use std::io;

#[test]
fn read_error_has_fork_message_and_location() {
    let err = io::Error::new(io::ErrorKind::NotFound, "gone");
    let entry = read_error_entry("a.rs", &err);
    assert_eq!(entry.message, format!("Failed to read file: {err}"));
    assert_eq!(entry.code.as_deref(), Some("read_error"));
    assert_eq!(entry.severity, Severity::Error);
    assert_eq!(entry.file_path.as_deref(), Some("a.rs"));
    assert_eq!((entry.line, entry.column), (None, None));
}
