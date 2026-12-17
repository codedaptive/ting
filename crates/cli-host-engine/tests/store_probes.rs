// These tests run the store's index-location functions for real on indexes in temp folders (the rit_ tests).
mod integration {
    use cli_hook_api::FrontloadProbes;
    use cli_host_engine::StoreProbes;
    use shared::test_support::TempDir;
    use std::path::Path;
    use store_location::{database_path, database_path_in};
    use store_handle::Store;

    fn index(dir: &Path) {
        std::fs::create_dir_all(dir).unwrap();
        drop(Store::open_writer(&database_path(dir)).unwrap());
    }

    fn workspace(dir: &Path) {
        std::fs::write(dir.join("package.json"), "{}").unwrap();
    }

    #[test]
    fn rit_home_as_the_root_gives_no_subprojects() {
        let root = TempDir::new("frontload-home");
        workspace(&root.path);
        index(&root.join("packages/api"));
        let probes = StoreProbes { home: Some(root.path.clone()), folder: None };
        assert!(probes.find_indexed_subproject_roots(&root.path).is_empty());
    }

    #[test]
    fn rit_probes_read_only_the_requests_folder() {
        // (case, folder the index is in, folder the probes are given, initialized, subproject found)
        let rows = [
            ("custom index, custom asked", ".custom", Some(".custom"), true, true),
            ("custom index, unset asked", ".custom", None, false, false),
            ("default index, unset asked", graph_data::DEFAULT_INDEX_DIR, None, true, true),
            ("default index, custom asked", graph_data::DEFAULT_INDEX_DIR, Some(".custom"), false, false),
        ];
        for (case, held_in, asked, initialized, found) in rows {
            let (root, home) = (TempDir::new("frontload-folder"), TempDir::new("frontload-folder-home"));
            let api = root.join("packages/api");
            let db = database_path_in(&api, Some(held_in));
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            drop(Store::open_writer(&db).unwrap());
            let probes = StoreProbes { home: Some(home.path.clone()), folder: asked.map(String::from) };
            assert_eq!(probes.is_initialized(&api), initialized, "{case}");
            let expected = if found { vec![api.clone()] } else { vec![] };
            assert_eq!(probes.find_indexed_subproject_roots(&root.path), expected, "{case}");
        }
    }
}

#[test]
fn workspace_and_index() {
    let temp = shared::test_support::TempDir::new("workspace-probes");
    std::fs::write(temp.join("package.json"), "{}").unwrap();
    let db = store_location::database_path(&temp.join("api"));
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    drop(store_handle::Store::open_writer(&db).unwrap());
    let probes = cli_host_engine::StoreProbes { folder: None, home: None };
    cli_hook_api::contracts::probes(&probes, &temp.path);
}
