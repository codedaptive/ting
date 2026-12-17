// codechi:test rit
use crate::anchor::select_index_root_for_call;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use ::store::location::database_path;
use std::path::Path;

#[test]
fn rit_a_schema_less_ancestor_is_not_an_initialized_index() {
    let tmp = TempDir::new("select-schema-less");
    let root = tmp.join("parent");
    let child = root.join("child");
    std::fs::create_dir_all(&child).unwrap();
    let db = database_path(&root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(&db, b"").unwrap();
    for has_builder in [false, true] {
        assert_eq!(select_index_root_for_call(&child, has_builder), None);
    }
    assert_eq!(std::fs::metadata(db).unwrap().len(), 0);
}

pub(super) fn marker(root: &Path) {
    let path = database_path(root);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    // Selection uses the store's initialization probe, so this fixture carries its real schema.
    ::store::Store::open_writer(&path).unwrap().close().unwrap();
}

#[test]
fn rit_both_contexts_require_an_index_file_not_just_a_directory_named_like_one() {
    let tmp = TempDir::new("select-call-index-file");
    let root = tmp.join("plain");
    std::fs::create_dir_all(root.join("src")).unwrap();
    for has_builder in [false, true] {
        assert_eq!(select_index_root_for_call(&root, has_builder), None);
        assert_eq!(
            select_index_root_for_call(&root.join("src/missing"), has_builder),
            None
        );
    }
    std::fs::create_dir_all(database_path(&root)).unwrap();
    for has_builder in [false, true] {
        assert_eq!(
            select_index_root_for_call(&root.join("src"), has_builder),
            None
        );
    }
    let indexed = root.join("src");
    marker(&indexed);
    for has_builder in [false, true] {
        assert_eq!(
            select_index_root_for_call(&indexed.join("new/tail"), has_builder),
            Some(indexed.clone()),
            "has_builder={has_builder}"
        );
    }
}

#[test]
fn rit_both_contexts_select_the_worktrees_own_index_for_root_and_missing_interior_paths() {
    let tmp = TempDir::new("select-call-own-index");
    let root = init_repo(&tmp.join("repo"));
    marker(&root);
    for has_builder in [false, true] {
        for path in [&root, &root.join("src/deep/not-created/tail")] {
            assert_eq!(
                select_index_root_for_call(path, has_builder),
                Some(root.clone()),
                "{} has_builder={has_builder}",
                path.display()
            );
        }
    }
}

#[test]
fn rit_both_contexts_skip_a_subproject_index_when_the_worktree_has_no_own_index() {
    let tmp = TempDir::new("select-call-subproject-only");
    let root = init_repo(&tmp.join("repo"));
    let subproject = root.join("src");
    marker(&subproject);
    for has_builder in [false, true] {
        assert_eq!(
            select_index_root_for_call(&subproject.join("deep/missing"), has_builder),
            None,
            "has_builder={has_builder}"
        );
    }
}

#[test]
fn rit_both_contexts_skip_a_subproject_index_in_favor_of_the_worktrees_own_index() {
    let tmp = TempDir::new("select-call-subproject-and-root");
    let root = init_repo(&tmp.join("repo"));
    let subproject = root.join("src");
    marker(&subproject);
    marker(&root);
    for has_builder in [false, true] {
        assert_eq!(
            select_index_root_for_call(&subproject.join("deep/missing"), has_builder),
            Some(root.clone()),
            "has_builder={has_builder}"
        );
    }
}

#[cfg(unix)]
#[test]
fn rit_both_contexts_canonicalize_aliases_and_preserve_missing_tails_beneath_symlinks() {
    let tmp = TempDir::new("select-call-symlink-tail");
    let root = init_repo(&tmp.join("repo"));
    marker(&root);
    let alias = tmp.join("alias");
    std::os::unix::fs::symlink(root.join("src"), &alias).unwrap();
    for has_builder in [false, true] {
        for path in [
            alias.clone(),
            alias.join("new/tail"),
            root.join("src/./deep/../deep/new/tail"),
        ] {
            assert_eq!(
                select_index_root_for_call(&path, has_builder),
                Some(root.clone()),
                "{} has_builder={has_builder}",
                path.display()
            );
        }
    }
}

#[test]
fn rit_plain_directories_select_an_index_file_but_not_a_directory_named_like_one() {
    let tmp = TempDir::new("select-own-plain");
    let root = tmp.join("plain");
    std::fs::create_dir_all(database_path(&root)).unwrap();
    assert_eq!(select_index_root_for_call(&root.join("src"), true), None);
    let actual = root.join("src");
    marker(&actual);
    assert_eq!(select_index_root_for_call(&actual.join("new/tail"), true), Some(actual));
}

#[test]
fn rit_a_subproject_index_cannot_replace_the_git_worktrees_own_index() {
    let tmp = TempDir::new("select-own-subproject");
    let root = init_repo(&tmp.join("repo"));
    let src = root.join("src");
    marker(&src);
    assert_eq!(select_index_root_for_call(&src.join("deep"), true), None);
    marker(&root);
    assert_eq!(select_index_root_for_call(&src.join("deep"), true), Some(root));
}

#[cfg(unix)]
#[test]
fn rit_symlinked_locations_with_missing_tails_select_the_real_index() {
    let tmp = TempDir::new("select-own-symlink");
    let root = init_repo(&tmp.join("repo"));
    marker(&root);
    let alias = tmp.join("alias");
    std::os::unix::fs::symlink(root.join("src"), &alias).unwrap();
    assert_eq!(select_index_root_for_call(&alias.join("new/tail"), true), Some(root));
}
