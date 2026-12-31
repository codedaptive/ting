// codechi:test zut
use super::own_layer_open_error::own_layer_open_error;
use ::store::StoreError;
use std::path::{Path, PathBuf};

#[test]
fn own_layer_open_error_names_the_searched_folder_for_no_index_and_the_root_otherwise() {
    let rows: &[(&str, StoreError, &str)] = &[
        (
            "no index",
            StoreError::NoIndex { path: PathBuf::from("/r/.ccting") },
            "Could not open the Ting database at /r/.ccting: no index at /r/.ccting.",
        ),
        (
            "not in registry",
            StoreError::NotInRegistry { what: "pins".into() },
            "Could not open the Ting database for /r: ",
        ),
    ];
    let mut failures = Vec::new();
    for (case, err, expected) in rows {
        let message = own_layer_open_error(Path::new("/r"), err);
        if !message.starts_with(expected) || !message.ends_with('.') {
            failures.push(format!("{case}: {message}"));
        }
    }
    assert!(failures.is_empty(), "own_layer_open_error:\n{}", failures.join("\n"));
}
