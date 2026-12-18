// codechi:test zit
//! Admission by path rejects non-UTF-8 paths and opens only existing stores.

#[cfg(unix)]
#[test]
fn zut_admit_existing_rejects_non_utf8_path() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    use crate::location::{admit_existing, AdmitError};

    let path = Path::new(OsStr::from_bytes(b"/nonexistent/\xff.db"));
    assert!(matches!(admit_existing(path, 5.0), Err(AdmitError::NotUtf8)));
}
