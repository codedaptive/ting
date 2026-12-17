use ::shared::test_repo::init_repo;
use ::shared::test_support::TempDir;
use ::store_location::database_path;
use server_core_projects::DiskRoots;
use project_roots::select_index_root_for_call;
use std::path::Path;

fn marker(root: &Path) {
    let path = database_path(root);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    // Selection uses the store's initialization probe, so this fixture carries its real schema.
    drop(store_connection::Database::open_writer(&path).unwrap());
}

#[test]
fn a_schema_less_ancestor_is_not_an_initialized_index() {
    let tmp = TempDir::new("select-schema-less");
    let root = tmp.join("parent");
    let child = root.join("child");
    std::fs::create_dir_all(&child).unwrap();
    let db = database_path(&root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(&db, b"").unwrap();
    for has_builder in [false, true] {
        assert_eq!(select_index_root_for_call(&DiskRoots, &child, has_builder), None);
    }
    assert_eq!(std::fs::metadata(db).unwrap().len(), 0);
}

#[test]
fn only_the_worktrees_own_index_can_answer_instead_of_a_subproject_index() {
    let tmp = TempDir::new("select-subproject");
    let root = init_repo(&tmp.join("repo"));
    let subproject = root.join("src");
    marker(&subproject);
    let inside = subproject.join("deep/missing");
    for has_builder in [false, true] {
        assert_eq!(select_index_root_for_call(&DiskRoots, &inside, has_builder), None);
    }
    marker(&root);
    for has_builder in [false, true] {
        assert_eq!(select_index_root_for_call(&DiskRoots, &inside, has_builder), Some(root.clone()));
    }
}

#[cfg(unix)]
#[test]
fn both_contexts_canonicalize_aliases_and_preserve_missing_tails_beneath_symlinks() {
    let tmp = TempDir::new("select-call-symlink-tail");
    let root = init_repo(&tmp.join("repo"));
    marker(&root);
    let alias = tmp.join("alias");
    std::os::unix::fs::symlink(root.join("src"), &alias).unwrap();
    for has_builder in [false, true] {
        for path in [alias.clone(), alias.join("new/tail"), root.join("src/./deep/../deep/new/tail")] {
            assert_eq!(
                select_index_root_for_call(&DiskRoots, &path, has_builder),
                Some(root.clone()),
                "{} has_builder={has_builder}",
                path.display()
            );
        }
    }
}
