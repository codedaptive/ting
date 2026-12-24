use super::{open_fake_project, OpenProjects};
use ::shared::test_repo::TempDir;
use std::sync::{Arc, Mutex};

#[test]
fn read_index_in_uses_canonical_root_without_opening_a_project() {
    let tmp = TempDir::new("index-reader");
    let root = std::fs::canonicalize(&tmp.path).unwrap();
    for (configured, folder) in [(false, None), (true, None), (true, Some(".custom"))] {
        let mut table = OpenProjects::new(open_fake_project(), None);
        let calls = Arc::new(Mutex::new(Vec::new()));
        if configured {
            let recorded = calls.clone();
            table = table.with_index_reader(Arc::new(move |path, name| {
                recorded.lock().unwrap().push((path.to_owned(), name.map(str::to_owned)));
                Err("stand-in".into())
            }));
        }
        let result = table.read_index_in(&tmp.path.join("."), folder, |_| ());
        if configured {
            assert!(matches!(result, Some(Err(message)) if message == "stand-in"));
            assert_eq!(*calls.lock().unwrap(), [(root.clone(), folder.map(str::to_owned))]);
        } else {
            assert!(result.is_none());
            assert!(calls.lock().unwrap().is_empty());
        }
        assert!(table.roots().is_empty());
    }
}

#[test]
fn read_index_in_refuses_only_the_fenced_folder() {
    let tmp = TempDir::new("index-reader-fence");
    let root = std::fs::canonicalize(&tmp.path).unwrap();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let recorded = calls.clone();
    let table = OpenProjects::new(open_fake_project(), None).with_index_reader(Arc::new(move |path, name| {
        recorded.lock().unwrap().push((path.to_owned(), name.map(str::to_owned)));
        Err("stand-in".into())
    }));
    table.release_fenced_in(&tmp.path, Some(".fenced"), || {
        assert!(table.read_index_in(&tmp.path.join("."), Some(".fenced"), |_| ()).is_none());
        assert!(calls.lock().unwrap().is_empty());
        assert!(matches!(
            table.read_index_in(&tmp.path, Some(".other"), |_| ()),
            Some(Err(message)) if message == "stand-in"
        ));
    });
    assert_eq!(*calls.lock().unwrap(), [(root, Some(".other".to_owned()))]);
    assert!(table.roots().is_empty());
}
