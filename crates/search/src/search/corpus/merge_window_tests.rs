// codechi:test rit
use ::shared::test_support::TempDir;
use persistence_kit::{
    ColumnDeclaration, IndexDeclaration, SchemaDeclaration, Storage, TableDeclaration,
};

use super::corpus_test_support::sqlite_objects;
use super::merge_window::merge_window;
use super::search_kit_id::SEARCH_KIT_ID;
use super::sidecar_storage::sidecar_storage;

#[test]
fn rit_merge_window_restores_the_index_and_preserves_block_errors() {
    let dir = TempDir::new("merge-window");
    let path = dir.join("sidecar.db");
    let storage = sidecar_storage(&path, 1.0).unwrap();
    let table = TableDeclaration::new(
        "sample",
        vec![
            ColumnDeclaration::int("id"),
            ColumnDeclaration::text("name"),
        ],
        vec!["id".into()],
    );
    let index = IndexDeclaration::new("idx_name", "sample", vec!["name".into()]);
    storage
        .open(&SchemaDeclaration::new(SEARCH_KIT_ID, 1, vec![table]).with_indices(vec![index]))
        .unwrap();
    let present = || {
        sqlite_objects(&path, "index")
            .iter()
            .any(|name| name == "idx_name")
    };
    for expected in [Ok(()), Err(String::from("merge aborted"))] {
        assert!(present());
        let mut ran = false;
        let result = merge_window(&storage, &["idx_name"], &mut || {
            ran = true;
            assert!(!present());
            expected.clone()
        });
        assert!(ran);
        assert_eq!(result, expected);
        assert!(present());
    }
}
