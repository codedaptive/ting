use tool_protocol::Projects;
use super::opener::{counting_opener, counting_opener_in, Counts};
use ::shared::test_support::TempDir;
use server_core_projects::projects::OpenProjects;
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

#[test]
fn release_fenced_in_opens_its_root_and_folder_only_after_the_work() {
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
    assert_eq!(order, ["own folder and other root opened", "work returned", "fenced open answered"]);
    assert_eq!(counts.get().0, 4);
}

#[test]
fn release_fenced_in_lifts_the_fence_when_the_work_panics() {
    let tmp = TempDir::new("proj-fence-panic");
    let table = table(&Arc::new(Counts::default()));
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        table.release_fenced_in(&tmp.path, Some(FOLDER), || panic!("work failed"))
    }));
    assert!(outcome.is_err());
    assert!(table.open_in(&tmp.path, Some(FOLDER)).is_ok());
}
