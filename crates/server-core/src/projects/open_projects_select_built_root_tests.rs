// codechi:test zit
use super::{open_fake_project, OpenProjects};
use ::shared::test_repo::TempDir;
use ::store::location::database_path_in;
use std::sync::Arc;

#[test]
fn zit_select_built_root_uses_the_sets_built_check_and_folder() {
    let tmp = TempDir::new("projects-select-built-root");
    let rows = [
        ("check selects root without database", Some(true), false, None, true, true),
        ("check rejects root with database", Some(false), true, None, false, false),
        ("custom folder database without check", None, true, Some(".custom"), false, true),
        ("no database or check", None, false, None, false, false),
    ];
    let mut failures = Vec::new();
    for (case, check, database, folder, missing, expected_built) in rows {
        let root = tmp.join(case);
        std::fs::create_dir_all(root.join("sub")).unwrap();
        let root = std::fs::canonicalize(root).unwrap();
        if database {
            let db = database_path_in(&root, folder);
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            ::store::Store::open_writer(&db).unwrap().close().unwrap();
        }
        let mut projects = OpenProjects::new(open_fake_project(), None);
        if let Some(built) = check {
            let checked_root = root.clone();
            projects = projects.with_built_check(Arc::new(move |dir, _| built && dir == checked_root));
        }
        let path = if missing { root.join("sub/missing") } else { root.join("sub") };
        let expected = expected_built.then_some(root);
        let actual = projects.select_built_root(&path, false, folder);
        if actual != expected {
            failures.push(format!("{case}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "select_built_root:\n{}", failures.join("\n"));
}
