// codechi:test rit
use crate::anchor::select_index_root_for_call_in;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use ::store::location::database_path_in;

mod integration {
    use super::*;

    #[test]
    fn rit_a_root_indexed_only_in_a_named_folder_is_selected_only_for_that_folder() {
        let tmp = TempDir::new("select-call-in-custom");
        let root = init_repo(&tmp.join("repo"));
        let path = database_path_in(&root, Some(".custom"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        ::store::Store::open_writer(&path).unwrap().close().unwrap();
        let start = root.join("src/not-created");
        for has_builder in [false, true] {
            let rows = [(Some(".custom"), Some(root.clone())), (None, None)];
            for (folder, expected) in rows {
                assert_eq!(
                    select_index_root_for_call_in(&start, has_builder, folder),
                    expected,
                    "folder={folder:?} has_builder={has_builder}"
                );
            }
        }
    }
}
