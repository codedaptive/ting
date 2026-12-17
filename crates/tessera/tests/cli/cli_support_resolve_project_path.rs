// codechi:test rit
use ::cli_support::index_commands::resolve_project_path;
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
