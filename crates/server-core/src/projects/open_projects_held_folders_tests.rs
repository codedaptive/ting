// codechi:test zut
use super::test_opener::{counting_opener, counting_opener_in, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::{Arc, Mutex};

#[test]
fn held_folders_lists_each_rows_root_and_folder_key() {
    let tmp = TempDir::new("proj-held-folders");
    let table = OpenProjects::new(counting_opener(Arc::new(Counts::default())), None)
        .with_opener_in(counting_opener_in(Arc::new(Counts::default()), Arc::new(Mutex::new(Vec::new()))));
    drop(table.open(&tmp.path).unwrap());
    drop(table.open_in(&tmp.path, Some(".ccting-x")).unwrap());
    assert_eq!(
        table.held_folders(),
        vec![(tmp.path.clone(), None), (tmp.path.clone(), Some(".ccting-x".to_string()))]
    );
}
