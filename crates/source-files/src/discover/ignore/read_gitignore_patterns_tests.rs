// codechi:test zut
use crate::discover::read_gitignore_patterns;

#[test]
fn treats_a_missing_file_as_absent() {
    assert!(read_gitignore_patterns(&crate::DiskFileSource, std::path::Path::new("/nonexistent/tessera/.gitignore")).is_empty());
}
