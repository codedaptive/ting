// codechi:test rit
use super::test_opener::{counting_opener, counting_opener_in, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

/// How long the work gives a fenced open to arrive before it returns. Only an open the fence failed to hold can
/// arrive in it; with the fence holding, the result is the same however long or short this is.
const WINDOW: Duration = Duration::from_millis(50);

const FOLDER: &str = ".ccting-x";

fn table(counts: &Arc<Counts>) -> OpenProjects {
    OpenProjects::new(counting_opener(counts.clone()), None)
        .with_opener_in(counting_opener_in(counts.clone(), Arc::new(Mutex::new(Vec::new()))))
}

mod integration {
    use super::*;

    /// An open of the fenced root and folder waits until the work has returned; the root in its own folder and another
    /// root in the fenced folder open while the work runs.
    #[test]
    fn zit_release_fenced_in_opens_its_root_and_folder_only_after_the_work() {
        let tmp = TempDir::new("proj-fence");
        let other = TempDir::new("proj-fence-other");
        let counts = Arc::new(Counts::default());
        let table = table(&counts);
        drop(table.open_in(&tmp.path, Some(FOLDER)).unwrap());
        let mut order = Vec::new();
        let (tx, rx) = mpsc::channel();
        std::thread::scope(|s| {
            let answer = table.release_fenced_in(&tmp.path, Some(FOLDER), || {
                assert_eq!(counts.get(), (1, 1), "the fenced row is closed before the work runs");
                s.spawn(|| tx.send(table.open_in(&tmp.path, Some(FOLDER)).is_ok()));
                drop(table.open_in(&tmp.path, None).unwrap());
                drop(table.open_in(&other.path, Some(FOLDER)).unwrap());
                order.push("own folder and other root opened");
                if rx.recv_timeout(WINDOW).is_ok() {
                    order.push("fenced open answered");
                }
                order.push("work returned");
                7
            });
            assert_eq!(answer, 7);
            assert!(rx.recv().unwrap(), "the fenced open succeeds once the fence lifts");
            order.push("fenced open answered");
        });
        assert_eq!(
            order,
            ["own folder and other root opened", "work returned", "fenced open answered"]
        );
        assert_eq!(counts.get().0, 4);
    }

    #[test]
    fn zit_release_fenced_in_waits_for_in_flight_index_reader() {
        let tmp = TempDir::new("proj-fence-index-reader");
        let (opened_tx, opened_rx) = mpsc::channel();
        let (continue_tx, continue_rx) = mpsc::channel();
        let continue_rx = Mutex::new(continue_rx);
        let order = Arc::new(Mutex::new(Vec::new()));
        let reader_order = order.clone();
        let table = table(&Arc::new(Counts::default())).with_index_reader(Arc::new(move |_, _| {
            opened_tx.send(()).unwrap();
            continue_rx.lock().unwrap().recv().unwrap();
            reader_order.lock().unwrap().push("opener finished");
            Err("reader failed".into())
        }));
        let (work_tx, work_rx) = mpsc::channel();
        std::thread::scope(|scope| {
            let reader = scope.spawn(|| table.read_index_in(&tmp.path, Some(FOLDER), |_| ()));
            opened_rx.recv().unwrap();
            let release = scope.spawn(|| {
                table.release_fenced_in(&tmp.path, Some(FOLDER), || {
                    order.lock().unwrap().push("work ran");
                    work_tx.send(()).unwrap();
                });
            });
            let early = work_rx.recv_timeout(WINDOW).is_ok();
            continue_tx.send(()).unwrap();
            assert!(matches!(reader.join().unwrap(), Some(Err(message)) if message == "reader failed"));
            release.join().unwrap();
            assert!(!early);
        });
        assert_eq!(*order.lock().unwrap(), ["opener finished", "work ran"]);
    }

    /// A panic in the work lifts the fence: the root and folder open again.
    #[test]
    fn zit_release_fenced_in_lifts_the_fence_when_the_work_panics() {
        let tmp = TempDir::new("proj-fence-panic");
        let table = table(&Arc::new(Counts::default()));
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            table.release_fenced_in(&tmp.path, Some(FOLDER), || panic!("work failed"))
        }));
        assert!(outcome.is_err());
        assert!(table.table.lock().unwrap().fences.is_empty());
        assert!(table.open_in(&tmp.path, Some(FOLDER)).is_ok());
    }
}
