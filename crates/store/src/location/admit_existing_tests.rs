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

mod integration {
    use crate::database::Store;
    use crate::location::admit_existing;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_admit_existing_missing_path_does_not_create_file() {
        let dir = TestDir::new("admit-existing-missing");
        let path = dir.join("missing.db");
        assert!(matches!(admit_existing(&path, 5.0), Ok(None)));
        assert!(!path.exists());
    }

    #[test]
    fn zit_admit_existing_opens_store() {
        let dir = TestDir::new("admit-existing-store");
        let path = dir.join("store.db");
        drop(Store::open_writer(&path).unwrap());
        assert!(matches!(admit_existing(&path, 5.0), Ok(Some(_))));
    }
}
