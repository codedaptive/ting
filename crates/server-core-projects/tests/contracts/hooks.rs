use tool_protocol::Projects;
use super::opener::{counting_opener, counting_opener_in, Counts};
use ::shared::test_support::TempDir;
use server_core_projects::projects::OpenProjects;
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
