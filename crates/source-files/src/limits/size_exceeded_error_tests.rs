// codechi:test zut
use super::size_exceeded_error;
use ::shared::Severity;

#[test]
fn is_the_forks_size_exceeded_warning() {
    let error = size_exceeded_error("big/blob.ts", 2_000_000);
    assert_eq!(error.message, "File exceeds max size (2000000 > 1048576)");
    assert_eq!(error.file_path.as_deref(), Some("big/blob.ts"));
    assert_eq!(error.severity, Severity::Warning);
    assert_eq!(error.code.as_deref(), Some("size_exceeded"));
    assert_eq!((error.line, error.column), (None, None));
}
