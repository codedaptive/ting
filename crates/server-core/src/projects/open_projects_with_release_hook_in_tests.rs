// codechi:test rit
use super::test_opener::{counting_opener, counting_opener_in, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// With `CCTING_DIR` unset in the test process, the server's own folder is the store's default, `DEFAULT_INDEX_DIR` (key None).
#[test]
fn the_hook_is_told_the_root_and_folder_of_each_row_let_go() {
    let tmp = TempDir::new("proj-hook-in");
    let root = tmp.path.clone();
    let counts = Arc::new(Counts::default());
    let told: Arc<Mutex<Vec<(PathBuf, Option<String>)>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = told.clone();
    let table = OpenProjects::new(counting_opener(counts.clone()), Some(Duration::from_secs(60)))
        .with_opener_in(counting_opener_in(counts, Arc::new(Mutex::new(Vec::new()))))
        .with_release_hook_in(Arc::new(move |root: &Path, folder: Option<&str>| {
            sink.lock().unwrap().push((root.to_path_buf(), folder.map(str::to_string)))
        }));
    drop(table.open_in(&root, Some(".ccting-x")).unwrap());
    let closed = table.close_idle(Instant::now() + Duration::from_secs(60));
    assert_eq!(closed, [root.clone()]);
    assert!(!table.release_in(&root, Some(".ccting-y")));
    drop(table.open(&root).unwrap());
    table.close_all();
    assert_eq!(
        *told.lock().unwrap(),
        [
            (root.clone(), Some(".ccting-x".to_string())),
            (root.clone(), Some(".ccting-y".to_string())),
            (root, None),
        ]
    );
}

/// A table over `counts` whose hook records each root it is told of, and whether the project had closed by then.
fn hooked(
    counts: Arc<Counts>,
    idle: Option<Duration>,
) -> (OpenProjects, Arc<Mutex<Vec<(PathBuf, usize)>>>) {
    let told = Arc::new(Mutex::new(Vec::new()));
    let (sink, seen) = (told.clone(), counts.clone());
    let table = OpenProjects::new(counting_opener(counts), idle).with_release_hook_in(Arc::new(
        move |root: &Path, _folder: Option<&str>| {
            let closed = seen.get().1;
            sink.lock().unwrap().push((root.to_path_buf(), closed));
        },
    ));
    (table, told)
}

#[test]
fn a_release_tells_the_hook_after_the_project_closed_and_also_for_a_root_it_did_not_hold() {
    let tmp = TempDir::new("proj-hook-release");
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let counts = Arc::new(Counts::default());
    let (table, told) = hooked(counts.clone(), None);
    drop(table.open(&a).unwrap());
    assert!(told.lock().unwrap().is_empty(), "an open tells nothing");
    assert!(table.release(&a.join("x/..")));
    assert!(!table.release(&b));
    assert_eq!(*told.lock().unwrap(), [(a, 1), (b, 1)]);
}

#[test]
fn an_idle_close_and_the_shutdown_close_tell_the_hook_of_each_root() {
    let tmp = TempDir::new("proj-hook-close");
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let counts = Arc::new(Counts::default());
    let (table, told) = hooked(counts.clone(), Some(Duration::from_secs(60)));
    drop(table.open(&a).unwrap());
    assert!(table.close_idle(Instant::now()).is_empty());
    assert!(
        told.lock().unwrap().is_empty(),
        "nothing closed, nothing told"
    );
    let closed = table.close_idle(Instant::now() + Duration::from_secs(61));
    assert_eq!(closed, [a.clone()]);
    drop(table.open(&b).unwrap());
    table.close_all();
    assert_eq!(*told.lock().unwrap(), [(a, 1), (b, 2)]);
}
