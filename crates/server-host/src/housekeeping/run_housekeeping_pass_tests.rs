// codechi:test zut
use super::run_housekeeping_pass;
use ::server_core::projects::{open_fake_project, FakeProject, OpenProjects, ProjectHandle};
use ::shared::test_repo::TempDir;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

type Released = Arc<Mutex<Vec<(PathBuf, Option<String>)>>>;

fn table() -> (OpenProjects, Released) {
    let released = Released::default();
    let hook = released.clone();
    let projects = OpenProjects::new(open_fake_project(), None)
        .with_opener_in(Arc::new(|root: &Path, _: &str| {
            Ok(Arc::new(FakeProject { root: root.to_path_buf() }) as Arc<dyn ProjectHandle>)
        }))
        .with_release_hook_in(Arc::new(move |root: &Path, folder: Option<&str>| {
            hook.lock().unwrap().push((root.to_path_buf(), folder.map(str::to_owned)));
        }));
    (projects, released)
}

fn write_index(root: &Path) {
    let db = ::store::location::database_path(root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(db, b"index").unwrap();
}

#[test]
fn zut_missing_directory_is_released_and_hook_is_told() {
    let tmp = TempDir::new("housekeeping-missing-root");
    let root = tmp.join("gone");
    std::fs::create_dir_all(&root).unwrap();
    let (projects, released) = table();
    projects.open(&root).unwrap();
    std::fs::remove_dir(&root).unwrap();
    run_housekeeping_pass(&projects, None, None);
    assert!(projects.roots().is_empty());
    assert_eq!(*released.lock().unwrap(), vec![(root, None)]);
}

#[test]
fn zut_missing_database_is_released_and_hook_is_told() {
    let tmp = TempDir::new("housekeeping-missing-index");
    let (projects, released) = table();
    projects.open(&tmp.path).unwrap();
    run_housekeeping_pass(&projects, None, None);
    assert!(projects.roots().is_empty());
    assert_eq!(*released.lock().unwrap(), vec![(tmp.path.clone(), None)]);
}

#[test]
fn zut_live_indexed_root_is_kept() {
    let tmp = TempDir::new("housekeeping-live");
    write_index(&tmp.path);
    let (projects, released) = table();
    projects.open(&tmp.path).unwrap();
    run_housekeeping_pass(&projects, None, None);
    assert_eq!(projects.roots(), vec![tmp.path.clone()]);
    assert!(released.lock().unwrap().is_empty());
}

#[test]
fn zut_after_pass_runs_once_after_all_releases() {
    let tmp = TempDir::new("housekeeping-after");
    let gone = tmp.join("gone");
    let missing_index = tmp.join("missing-index");
    let live = tmp.join("live");
    for root in [&gone, &missing_index, &live] { std::fs::create_dir_all(root).unwrap(); }
    write_index(&live);
    let (projects, released) = table();
    for root in [&gone, &missing_index, &live] { projects.open(root).unwrap(); }
    std::fs::remove_dir(&gone).unwrap();
    let observed = Mutex::new(Vec::new());
    run_housekeeping_pass(&projects, None, Some(&|| {
        observed.lock().unwrap().push((projects.roots(), released.lock().unwrap().clone()));
    }));
    let observations = observed.lock().unwrap();
    assert_eq!(observations.len(), 1);
    assert_eq!(observations[0].0, vec![live]);
    let mut before_hook = observations[0].1.clone();
    before_hook.sort();
    let mut expected = vec![(gone, None), (missing_index, None)];
    expected.sort();
    assert_eq!(before_hook, expected);
}

#[test]
fn zut_a_panicking_after_pass_does_not_unwind_out_of_the_pass() {
    let tmp = TempDir::new("housekeeping-panicking-hook");
    let (projects, released) = table();
    projects.open(&tmp.path).unwrap();
    let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run_housekeeping_pass(&projects, None, Some(&|| panic!("after_pass failed")));
    }));
    assert!(ended.is_ok());
    assert!(projects.roots().is_empty());
    assert_eq!(*released.lock().unwrap(), vec![(tmp.path.clone(), None)]);
}

#[test]
fn zut_a_named_folder_row_is_released_by_its_own_folder_index() {
    const FOLDER: &str = ".ccting-x";
    for (name, indexed) in [("no-index", false), ("indexed", true)] {
        let tmp = TempDir::new(&format!("housekeeping-named-folder-{name}"));
        if indexed {
            let db = ::store::location::database_path_in(&tmp.path, Some(FOLDER));
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            std::fs::write(db, b"index").unwrap();
        }
        let (projects, released) = table();
        projects.open_in(&tmp.path, Some(FOLDER)).unwrap();
        run_housekeeping_pass(&projects, None, None);
        let row = vec![(tmp.path.clone(), Some(FOLDER.to_string()))];
        let (held, told) = if indexed { (row, vec![]) } else { (vec![], row) };
        assert_eq!(projects.held_folders(), held, "{name}");
        assert_eq!(*released.lock().unwrap(), told, "{name}");
    }
}
