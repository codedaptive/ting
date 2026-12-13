//! The sub-project scan checks the requested data folder and does not descend into a child named as it.

use std::fs;

use store_connection::Database;
use store_location::{find_indexed_subproject_roots_in, SubprojectScanOptions};

use shared::test_support::TempDir;

#[test]
fn skips_a_child_named_as_the_data_folder() {
    let tmp = TempDir::new("subprojects-skip-named-folder");
    let root = tmp.join("root");
    let home = tmp.join("home");
    fs::create_dir_all(&home).unwrap();
    drop(Database::open_writer(&root.join("packages/api/idx/ccting.db")).unwrap());
    drop(Database::open_writer(&root.join("idx/nested/idx/ccting.db")).unwrap());

    assert_eq!(
        find_indexed_subproject_roots_in(&root, Some(&home), SubprojectScanOptions::default(), Some("idx")),
        vec![root.join("packages/api")],
    );
}
