// codechi:test zit
use super::built_memo::BuiltMemo;
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[test]
fn built_memo_checks_each_folder_once() {
    let tmp = TempDir::new("built-memo");
    let below = tmp.join("src");
    std::fs::create_dir_all(&below).unwrap();
    let checked = Arc::new(Mutex::new(Vec::<PathBuf>::new()));
    let (root, seen) = (tmp.path.clone(), checked.clone());
    let projects = OpenProjects::new(open_fake_project(), None)
        .with_built_check(Arc::new(move |dir: &Path, _: Option<&str>| {
            seen.lock().unwrap().push(dir.to_path_buf());
            dir == root
        }));
    let engine = Engine::new(ToolRegistry::new(), projects);
    let memo = BuiltMemo::default();
    for (case, dir, built) in [("the built root", &tmp.path, true), ("an unbuilt folder", &below, false)] {
        assert_eq!([memo.built(&engine, dir, None), memo.built(&engine, dir, None)], [built, built], "{case}");
    }
    assert_eq!(*checked.lock().unwrap(), vec![tmp.path.clone(), below]);
}
