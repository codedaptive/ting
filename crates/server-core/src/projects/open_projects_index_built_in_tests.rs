// codechi:test zit
use super::{open_fake_project, OpenProjects};
use ::shared::test_repo::TempDir;
use ::store::location::database_path_in;
use std::sync::Arc;

#[test]
fn zit_index_built_in_is_the_set_checks_answer_and_ccting_db_without_one() {
    let tmp = TempDir::new("projects-index-built-in");
    let built = tmp.join("built");
    let empty = tmp.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let db = database_path_in(&built, Some(".custom"));
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    ::store::Store::open_writer(&db).unwrap().close().unwrap();
    let rows = [
        ("no check, index in the folder", None, &built, Some(".custom"), true),
        ("no check, index in another folder", None, &built, None, false),
        ("no check, empty dir", None, &empty, Some(".custom"), false),
        ("check says built, empty dir", Some((empty.clone(), Some(".custom"))), &empty, Some(".custom"), true),
        ("check says not built, index in the folder", Some((empty.clone(), None)), &built, Some(".custom"), false),
    ];
    for (case, check_builds, root, folder, expected) in rows {
        let mut projects = OpenProjects::new(open_fake_project(), None);
        if let Some((built_root, built_folder)) = check_builds {
            projects = projects.with_built_check(Arc::new(move |dir, name| dir == built_root && name == built_folder));
        }
        assert_eq!(projects.index_built_in(root, folder), expected, "{case}");
    }
}
