// codechi:test zit
//! The sub-project scan checks the requested data folder and does not descend into a child named as it.

use std::fs;

use store::location::{find_indexed_subproject_roots_in, SubprojectScanOptions};
use store::Store;

use crate::temp_dir::TempDir;

#[test]
fn zit_skips_a_child_named_as_the_data_folder() {
    let tmp = TempDir::new("subprojects-skip-named-folder");
    let root = tmp.join("root");
    let home = tmp.join("home");
    fs::create_dir_all(&home).unwrap();
    drop(Store::open_writer(&root.join("packages/api/idx/ccting.db")).unwrap());
    drop(Store::open_writer(&root.join("idx/nested/idx/ccting.db")).unwrap());

    assert_eq!(
        find_indexed_subproject_roots_in(&root, Some(&home), SubprojectScanOptions::default(), Some("idx")),
        vec![root.join("packages/api")],
    );
}

#[test]
fn zit_finds_subprojects_in_the_requested_folder() {
    let tmp = TempDir::new("subprojects-in-folder");
    let named = tmp.join("named");
    let default = tmp.join("default");
    let home = tmp.join("home");
    fs::create_dir_all(&home).unwrap();
    drop(Store::open_writer(&named.join("packages/api").join("idx").join("ccting.db")).unwrap());
    drop(Store::open_writer(&default.join("packages/api").join(".ccting").join("ccting.db")).unwrap());
    for (row, root, folder, expected) in [
        ("named folder matches", &named, Some("idx"), vec![named.join("packages/api")]),
        ("named folder not default", &named, None, vec![]),
        ("default folder matches", &default, None, vec![default.join("packages/api")]),
        ("default folder not named", &default, Some("idx"), vec![]),
    ] {
        assert_eq!(
            find_indexed_subproject_roots_in(root, Some(&home), SubprojectScanOptions::default(), folder),
            expected,
            "{row}"
        );
    }
}
