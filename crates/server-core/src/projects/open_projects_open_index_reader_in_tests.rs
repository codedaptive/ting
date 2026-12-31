use super::{open_fake_project, OpenProjects};
use ::shared::test_repo::TempDir;
use std::sync::{Arc, Mutex};

#[test]
fn index_reader_uses_canonical_root_without_opening_a_project() {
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
        let result = table.open_index_reader_in(&tmp.path.join("."), folder, |_| 7);
        if configured {
            assert!(matches!(result, Some(Err(message)) if message == "stand-in"));
            assert_eq!(*calls.lock().unwrap(), [(root.clone(), folder.map(str::to_owned))]);
        } else {
            assert!(result.is_none());
        }
        assert!(table.roots().is_empty());
    }
}

mod integration {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn index_reader_rejects_the_fenced_id_but_reads_another_folder() {
        let tmp = TempDir::new("index-reader-fenced");
        let db = tmp.path.join("reader.db");
        ::store::Store::open_writer(&db).unwrap().close().unwrap();
        let calls = Arc::new(Mutex::new(Vec::new()));
        let recorded = calls.clone();
        let table = OpenProjects::new(open_fake_project(), None).with_index_reader(Arc::new(move |path, folder| {
            recorded.lock().unwrap().push((path.to_owned(), folder.map(str::to_owned)));
            Ok(Box::new(::store::Store::open_reader(&db).unwrap()))
        }));
        table.release_fenced_in(&tmp.path, Some(".fenced"), || {
            assert!(table.open_index_reader_in(&tmp.path, Some(".fenced"), |_| 1).is_none());
            assert!(calls.lock().unwrap().is_empty());
            assert!(matches!(table.open_index_reader_in(&tmp.path, Some(".other"), |_| 7), Some(Ok(7))));
        });
        assert_eq!(*calls.lock().unwrap(), [(std::fs::canonicalize(&tmp.path).unwrap(), Some(".other".to_string()))]);
        assert!(table.roots().is_empty());
    }

    #[test]
    fn index_reader_rejects_an_id_being_released() {
        let tmp = TempDir::new("index-reader-releasing");
        let root = std::fs::canonicalize(&tmp.path).unwrap();
        let calls = Arc::new(Mutex::new(0));
        let recorded = calls.clone();
        let table = OpenProjects::new(open_fake_project(), None).with_index_reader(Arc::new(move |_, _| {
            *recorded.lock().unwrap() += 1;
            Err("unexpected opener".into())
        }));
        let handle = table.open_in(&root, None).unwrap();
        std::thread::scope(|scope| {
            let release = scope.spawn(|| table.release_in(&root, None));
            while table.table.lock().unwrap().releasing.is_empty() {
                std::thread::yield_now();
            }
            assert!(table.open_index_reader_in(&root, None, |_| 7).is_none());
            assert_eq!(*calls.lock().unwrap(), 0);
            drop(handle);
            assert!(release.join().unwrap());
        });
    }

    #[test]
    fn index_reader_in_flight_holds_fence_work_until_read_returns() {
        let tmp = TempDir::new("index-reader-in-flight");
        let root = std::fs::canonicalize(&tmp.path).unwrap();
        let db = root.join("reader.db");
        ::store::Store::open_writer(&db).unwrap().close().unwrap();
        let table = OpenProjects::new(open_fake_project(), None).with_index_reader(Arc::new(move |_, _| {
            Ok(Box::new(::store::Store::open_reader(&db).unwrap()))
        }));
        let order = Mutex::new(Vec::new());
        let (reading_tx, reading_rx) = mpsc::channel();
        let (finish_tx, finish_rx) = mpsc::channel();
        let (work_tx, work_rx) = mpsc::channel();
        std::thread::scope(|scope| {
            let table_ref = &table;
            let root_ref = &root;
            let order_ref = &order;
            let read = scope.spawn(move || table_ref.open_index_reader_in(root_ref, Some(".fenced"), |_| {
                reading_tx.send(()).unwrap();
                finish_rx.recv().unwrap();
                order_ref.lock().unwrap().push("read returned");
                7
            }));
            reading_rx.recv().unwrap();
            let release = scope.spawn(move || table_ref.release_fenced_in(root_ref, Some(".fenced"), || {
                order_ref.lock().unwrap().push("work");
                work_rx.recv().unwrap();
            }));
            while table.table.lock().unwrap().fences.is_empty() {
                std::thread::yield_now();
            }
            finish_tx.send(()).unwrap();
            assert!(matches!(read.join().unwrap(), Some(Ok(7))));
            work_tx.send(()).unwrap();
            release.join().unwrap();
        });
        assert_eq!(*order.lock().unwrap(), ["read returned", "work"]);
    }
}
