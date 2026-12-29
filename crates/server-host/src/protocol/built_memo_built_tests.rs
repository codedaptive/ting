// codechi:test zit
use super::built_memo::BuiltMemo;
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::git::canonical_path;
use ::shared::test_repo::TempDir;
use ::store::StoreError;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};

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

#[test]
fn built_memo_counts_a_folder_whose_status_check_errs_as_built() {
    let projects = OpenProjects::new(open_fake_project(), None)
        .with_status_built_check(Arc::new(|_: &Path, _: Option<&str>| Err(StoreError::ReadOnly)));
    let engine = Engine::new(ToolRegistry::new(), projects);
    assert!(BuiltMemo::default().built(&engine, Path::new("/nonexistent/built-memo-held"), None));
}

#[test]
fn built_memo_reports_its_starts_built_answer_once() {
    let tmp = TempDir::new("built-memo-start");
    let below = tmp.join("src");
    std::fs::create_dir_all(&below).unwrap();
    let root = tmp.path.clone();
    let projects = OpenProjects::new(open_fake_project(), None)
        .with_built_check(Arc::new(move |dir: &Path, _: Option<&str>| dir == root));
    let engine = Engine::new(ToolRegistry::new(), projects);
    for (case, start, other, built) in [
        ("a built start", &tmp.path, &below, true),
        ("an unbuilt start", &below, &tmp.path, false),
    ] {
        let (report, reported) = mpsc::channel();
        let memo = BuiltMemo { start: RefCell::new(Some((canonical_path(start), report))), ..Default::default() };
        memo.built(&engine, other, None);
        assert_eq!(reported.try_iter().count(), 0, "{case}: another folder was reported");
        memo.built(&engine, start, None);
        memo.built(&engine, start, None);
        assert_eq!(reported.try_iter().collect::<Vec<_>>(), [built], "{case}");
    }
}
