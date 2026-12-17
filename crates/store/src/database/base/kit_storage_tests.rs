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

mod integration {
    use persistence_kit::Storage;

    use crate::database::base::kit_storage::kit_storage;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_asks_the_kit_for_the_fork_page_cache_and_memory_temp_store() {
        let dir = TestDir::new("kit-storage-config");
        let storage = kit_storage(&dir.join("x.db"), 1.0).unwrap();
        assert_eq!(storage.configuration().sqlite_cache_size, Some(-64000));
        assert_eq!(
            storage.configuration().sqlite_temp_store,
            persistence_kit::SqliteTempStore::Memory
        );
    }

    #[test]
    fn zit_opens_a_connection_creating_the_file() {
        let dir = TestDir::new("kit-storage");
        assert!(kit_storage(&dir.join("x.db"), 1.0).is_ok());
        assert!(dir.join("x.db").is_file());
    }
}
