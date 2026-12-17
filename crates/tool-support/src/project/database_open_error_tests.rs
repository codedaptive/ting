// codechi:test rit
use std::path::{Path, PathBuf};

use ::store::location::{DATABASE_FILENAME, DEFAULT_INDEX_DIR};
use ::store::StoreError;

use super::database_open_error::database_open_error;

#[test]
fn zut_database_open_error_names_the_path_and_the_store_reason() {
    let base = format!("/work/base/{DEFAULT_INDEX_DIR}/{DATABASE_FILENAME}");
    let overlay = format!("/work/overlay/{DEFAULT_INDEX_DIR}/{DATABASE_FILENAME}");
    for (name, path, err, expected) in [
        (
            "no-index",
            &base,
            StoreError::NoIndex {
                path: PathBuf::from(&base),
            },
            format!("Could not open the Ting database at {base}: no index at {base}."),
        ),
        (
            "not-an-overlay",
            &overlay,
            StoreError::NotAnOverlay {
                path: PathBuf::from(&overlay),
            },
            format!("Could not open the Ting database at {overlay}: the index at {overlay} is not an overlay."),
        ),
    ] {
        assert_eq!(
            database_open_error(Path::new(path), err),
            expected,
            "{name}"
        );
    }
}
