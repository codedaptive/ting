// codechi:test zit
use super::index_built_in;
use super::own_layer_built_in_tests::layered;
use ::shared::test_repo::TempDir;
use ::store::location::database_path_in;

#[test]
fn zit_index_built_in_asks_the_own_layer_of_a_layered_folder_and_ccting_db_otherwise() {
    let state = TempDir::new("index-built-in-state");
    let rows = [
        ("plain, no index", false, false, true, false),
        ("plain, index", false, true, true, true),
        ("plain, index, no state dir", false, true, false, true),
        ("layered, nothing built", true, false, true, false),
        ("layered, only a stray ccting.db", true, true, true, false),
    ];
    for (case, is_layered, has_db, with_state, expected) in rows {
        let tmp = TempDir::new("index-built-in");
        let root = std::fs::canonicalize(&tmp.path).unwrap();
        if is_layered {
            layered(&root);
        }
        if has_db {
            let db = database_path_in(&root, None);
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            ::store::Store::open_writer(&db).unwrap().close().unwrap();
        }
        let state_dir = with_state.then_some(state.path.as_path());
        assert_eq!(index_built_in(state_dir, &root, None), expected, "{case}");
    }
}
