// codechi:test zut
use super::read_bounded_source;

#[test]
fn a_missing_path_is_not_found() {
    let err = read_bounded_source(std::path::Path::new("/nonexistent/tessera/x.ts")).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
}
