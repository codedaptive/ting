use ::shared::test_repo::init_repo;
use ::shared::test_support::TempDir;
use ::store_location::database_path_in;
use server_core_projects::DiskRoots;
use project_roots::select_index_root_for_call_in;

#[test]
fn a_root_indexed_only_in_a_named_folder_is_selected_only_for_that_folder() {
    let tmp = TempDir::new("select-call-in-custom");
    let root = init_repo(&tmp.join("repo"));
    let path = database_path_in(&root, Some(".custom"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    drop(store_connection::Database::open_writer(&path).unwrap());
    let start = root.join("src/not-created");
    for has_builder in [false, true] {
        let rows = [(Some(".custom"), Some(root.clone())), (None, None)];
        for (folder, expected) in rows {
            assert_eq!(
                select_index_root_for_call_in(&DiskRoots, &start, has_builder, folder),
                expected,
                "folder={folder:?} has_builder={has_builder}"
            );
        }
    }
}

#[test]
fn checkout_observations() {
    use server_core_projects::projects::OpenProjects;
    use tool_protocol::Projects;
    let tmp = TempDir::new("checkout-observations");
    let root = init_repo(&tmp.join("repo"));
    let linked = tmp.join("linked");
    shared::test_repo::add_worktree(&root, &linked);
    let nested = init_repo(&root.join("nested"));
    let path = database_path_in(&root, Some(".custom"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    drop(store_connection::Database::open_writer(&path).unwrap());
    let table = OpenProjects::new(project_fake::open_fake_project(), None);
    root_api::contracts::roots(table.root_probe(), &root, &linked, &nested, &tmp.path);
    assert!(table.roots().is_empty());
}
