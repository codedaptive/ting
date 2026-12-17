// codechi:test rit
use super::test_opener::{counting_opener, counting_opener_in, Counts};
use ::store::location::DEFAULT_INDEX_DIR;
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::{Arc, Mutex};

/// With `CCTING_DIR` unset in the test process, the server's own folder is the store's default, `DEFAULT_INDEX_DIR`.
#[test]
fn one_root_holds_a_row_per_data_folder_each_from_its_own_opener() {
    let tmp = TempDir::new("proj-open-in");
    let a = tmp.join("a");
    std::fs::create_dir_all(&a).unwrap();
    let (counts, names) = (Arc::new(Counts::default()), Arc::new(Mutex::new(Vec::new())));
    let table = OpenProjects::new(counting_opener(counts.clone()), None)
        .with_opener_in(counting_opener_in(counts.clone(), names.clone()));
    let own = table.open(&a).unwrap();
    let x = table.open_in(&a, Some(".ccting-x")).unwrap();
    let y = table.open_in(&a, Some(".ccting-y")).unwrap();
    let x_again = table.open_in(&a.join("."), Some(".ccting-x")).unwrap();
    let named_own = table.open_in(&a, Some(DEFAULT_INDEX_DIR)).unwrap();
    let unset = table.open_in(&a, None).unwrap();
    assert!(Arc::ptr_eq(&x, &x_again));
    assert!(Arc::ptr_eq(&own, &named_own) && Arc::ptr_eq(&own, &unset));
    assert!(!Arc::ptr_eq(&x, &y) && !Arc::ptr_eq(&own, &x));
    assert_eq!(own.root(), a.as_path());
    assert_eq!(x.root(), a.join(".ccting-x").as_path());
    assert_eq!(*names.lock().unwrap(), [".ccting-x", ".ccting-y"]);
    assert_eq!(counts.get(), (3, 0));
    let folders: Vec<Option<String>> =
        table.table.lock().unwrap().rows.iter().map(|r| r.folder.clone()).collect();
    assert_eq!(folders, [Some(".ccting-y".into()), Some(".ccting-x".into()), None]);
}

#[test]
fn another_folder_without_an_opener_for_it_is_refused_and_holds_nothing() {
    let tmp = TempDir::new("proj-open-in-none");
    let table = OpenProjects::new(counting_opener(Arc::new(Counts::default())), None);
    assert_eq!(
        table.open_in(&tmp.path, Some(".ccting-x")).err().as_deref(),
        Some("This server cannot open an index in the folder .ccting-x.")
    );
    assert!(table.roots().is_empty());
}
