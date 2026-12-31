// codechi:test zut
//! Tests of `same_data_folder`, the comparison callers make against this process's `CCTING_DIR` (`server_data_folder`).

use super::same_data_folder::same_data_folder;
use ::store::location::DEFAULT_INDEX_DIR;
use std::path::Path;

#[test]
fn same_data_folder_is_true_only_when_both_name_one_folder() {
    let root = Path::new("/r");
    let rows = [
        (None, None, true),
        (Some(DEFAULT_INDEX_DIR), None, true),
        (Some(".custom"), None, false),
        (None, Some(".custom"), false),
        (Some(".custom"), Some(".custom"), true),
    ];
    for (folder, server, expected) in rows {
        assert_eq!(same_data_folder(root, folder, server), expected, "{folder:?} {server:?}");
    }
}
