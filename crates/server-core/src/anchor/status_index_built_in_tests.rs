// codechi:test zit
mod integration {
    use crate::anchor::own_layer_built_in_tests::layered;
    use crate::anchor::status_index_built_in;
    use ::shared::test_repo::TempDir;
    use ::store::location::database_path_in;

    #[test]
    fn zit_status_index_built_in_asks_the_own_layer_of_a_layered_folder_and_ccting_db_otherwise() {
        let state = TempDir::new("status-index-built-in-state");
        for (case, is_layered, has_db, expected) in [
            ("plain, no database", false, false, false),
            ("plain, database", false, true, true),
            ("layered, only a stray ccting.db", true, true, false),
        ] {
            let tmp = TempDir::new("status-index-built-in");
            let root = std::fs::canonicalize(&tmp.path).unwrap();
            if is_layered {
                layered(&root);
            }
            if has_db {
                let db = database_path_in(&root, None);
                std::fs::create_dir_all(db.parent().unwrap()).unwrap();
                ::store::Store::open_writer(&db).unwrap().close().unwrap();
            }
            let built = status_index_built_in(Some(&state.path), &root, None);
            assert_eq!(built.unwrap(), expected, "{case}");
        }
    }
}
