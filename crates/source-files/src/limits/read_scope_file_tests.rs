use std::path::Path;

use super::read_scope_file;

#[test]
fn missing_scope_file_returns_none() {
    assert_eq!(read_scope_file(Path::new("/nonexistent/tessera/ccting.json")), None);
}
