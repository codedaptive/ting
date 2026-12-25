// codechi:test rit
use ::cli_support::index_commands::{resolve_own_project_path, resolve_project_path};
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::Store;

#[test]
fn rit_finds_the_schema_bearing_parent_or_returns_the_original_absolute_path() {
    let tmp = TempDir::new("cli-project-path");
    let root = tmp.join("repo"); let child = root.join("child");
    std::fs::create_dir_all(&child).unwrap();
    let db = database_path(&root); std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(&db, b"").unwrap();
    assert_eq!(resolve_project_path(None, &child), child);
    Store::open_writer(&db).unwrap().close().unwrap();
    assert_eq!(resolve_project_path(None, &child), root);
    assert_eq!(resolve_project_path(Some("child/deep"), &root), root);
    assert_eq!(resolve_project_path(Some("other"), &tmp.path), tmp.join("other"));
}

#[test]
fn rit_resolve_own_project_path_keeps_the_selected_path() {
    let tmp = TempDir::new("cli-own-project-path");
    let root = std::fs::canonicalize(&tmp.path).unwrap();
    let child = root.join("child");
    std::fs::create_dir(&child).unwrap();
    let child = std::fs::canonicalize(child).unwrap();
    let db = database_path(&root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    Store::open_writer(&db).unwrap().close().unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&child, root.join("link")).unwrap();
    let mut rows = vec![
        ("none in child", None, &child, child.clone()),
        ("empty in child", Some(""), &child, child.clone()),
        ("relative child", Some("child"), &root, child.clone()),
        ("dot", Some("."), &root, root.clone()),
        ("missing", Some("missing"), &root, root.join("missing")),
    ];
    #[cfg(unix)]
    rows.push(("symlink", Some("link"), &root, child.clone()));
    for (case, path, cwd, expected) in rows {
        assert_eq!(resolve_own_project_path(path, cwd), expected, "{case}");
    }
}
