// codechi:test zit
//! `kit_storage`: a connection on a path; a non-UTF-8 path is refused.

use crate::database::base::kit_storage::kit_storage;
use crate::database::StoreError;

#[cfg(unix)]
#[test]
fn a_path_that_is_not_utf8_is_invalid() {
    use std::os::unix::ffi::OsStrExt;
    let path = std::path::Path::new(std::ffi::OsStr::from_bytes(b"/tmp/\xff.db"));
    assert!(matches!(
        kit_storage(path, 1.0),
        Err(StoreError::InvalidPath { .. })
    ));
}
