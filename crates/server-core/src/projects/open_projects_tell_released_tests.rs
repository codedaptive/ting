// codechi:test zit
use super::{open_fake_project, OpenProjects};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[test]
fn tells_the_hook_each_root_and_folder_in_order_and_without_a_hook_does_nothing() {
    let rows = [
        (PathBuf::from("/a"), None),
        (PathBuf::from("/a"), Some(".ccting-x".to_string())),
    ];
    OpenProjects::new(open_fake_project(), None).tell_released(&rows);
    let told = Arc::new(Mutex::new(Vec::new()));
    let sink = told.clone();
    let table = OpenProjects::new(open_fake_project(), None).with_release_hook_in(Arc::new(
        move |root: &Path, folder: Option<&str>| {
            sink.lock().unwrap().push((root.to_path_buf(), folder.map(str::to_string)))
        },
    ));
    table.tell_released(&rows);
    assert_eq!(*told.lock().unwrap(), rows);
}
