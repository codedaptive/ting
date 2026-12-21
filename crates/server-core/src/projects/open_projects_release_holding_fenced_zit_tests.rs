// codechi:test zit
use super::test_opener::{counting_opener, counting_opener_in, counting_status_opener, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

#[test]
fn release_holding_fenced_releases_recorded_open_and_status_stacks() {
    let first = TempDir::new("holding-first");
    let second = TempDir::new("holding-second");
    let other = TempDir::new("holding-other");
    let file = first.path.join("shared.db");
    let alias = first.path.join("..").join(first.path.file_name().unwrap()).join("shared.db");
    let roots = [first.path.clone(), second.path.clone(), other.path.clone()];
    let stacks = Arc::new(Mutex::new(vec![
        (roots[0].clone(), vec![alias]),
        (roots[1].clone(), vec![file.clone()]),
        (roots[2].clone(), vec![other.path.join("other.db")]),
    ]));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let releases = Arc::new(Mutex::new(Vec::new()));
    let opens = Arc::new(Counts::default());
    let statuses = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(opens.clone()), None)
        .with_opener_in(counting_opener_in(opens.clone(), Arc::new(Mutex::new(Vec::new()))))
        .with_status_opener(counting_status_opener(statuses.clone()))
        .with_project_stack({
            let stacks = stacks.clone();
            let calls = calls.clone();
            Arc::new(move |root, key| {
                calls.lock().unwrap().push((root.to_path_buf(), key.map(str::to_owned)));
                stacks.lock().unwrap().iter().find(|(r, _)| r == root).unwrap().1.clone()
            })
        })
        .with_release_hook_in({
            let releases = releases.clone();
            Arc::new(move |root, key| releases.lock().unwrap().push((root.to_path_buf(), key.map(str::to_owned))))
        });
    let rows = [(&roots[0], Some(".ccting-x")), (&roots[1], None), (&roots[2], None)];
    for (root, key) in rows {
        drop(table.open_in(root, key).unwrap());
        drop(table.open_status_in(root, key).unwrap().unwrap());
    }
    assert_eq!(opens.get(), (3, 0));
    assert_eq!(statuses.get(), (3, 0));
    for (root, key) in rows {
        assert!(calls.lock().unwrap().contains(&(root.clone(), key.map(str::to_owned))));
    }
    stacks.lock().unwrap().clear();
    let calls_before = calls.lock().unwrap().len();
    let answer = table.release_holding_fenced(&file, || {
        assert_eq!(opens.get(), (3, 2));
        assert_eq!(statuses.get(), (3, 2));
        let mut got = releases.lock().unwrap().clone();
        got.sort();
        let mut want = vec![(roots[0].clone(), Some(".ccting-x".to_string())), (roots[1].clone(), None)];
        want.sort();
        assert_eq!(got, want);
        assert_eq!(calls.lock().unwrap().len(), calls_before);
        42
    });
    assert_eq!(answer, 42);
}

const WINDOW: Duration = Duration::from_millis(50);

fn table(counts: &Arc<Counts>) -> OpenProjects {
    OpenProjects::new(counting_opener(counts.clone()), None)
        .with_opener_in(counting_opener_in(counts.clone(), Arc::new(Mutex::new(Vec::new()))))
}

mod integration {
    use super::*;

    #[test]
    fn zit_release_holding_fenced_waits_only_for_holders() {
        let holder = TempDir::new("file-fence-holder");
        let other = TempDir::new("file-fence-other");
        let file = holder.path.join("shared.db");
        let counts = Arc::new(Counts::default());
        let table = table(&counts).with_status_opener(super::super::test_opener::counting_status_opener(Arc::new(Counts::default())))
            .with_project_stack({
                let root = holder.path.clone();
                let file = file.clone();
                Arc::new(move |at, _| if at == root { vec![file.clone()] } else { vec![] })
            });
        drop(table.open(&holder.path).unwrap());
        let (tx, rx) = mpsc::channel();
        std::thread::scope(|scope| {
            table.release_holding_fenced(&file, || {
                assert_eq!(counts.get(), (1, 1));
                scope.spawn(|| tx.send(table.open(&holder.path).is_ok()).unwrap());
                assert!(table.open_status_in(&holder.path, None).unwrap().is_none());
                assert!(table.open_status_in(&other.path, None).unwrap().is_some());
                drop(table.open(&other.path).unwrap());
                assert!(matches!(rx.recv_timeout(WINDOW), Err(mpsc::RecvTimeoutError::Timeout)));
            });
            assert!(rx.recv().unwrap());
        });
        assert_eq!(counts.get(), (3, 1));
    }

    #[test]
    fn zit_release_holding_fenced_lifts_the_fence_on_panic() {
        let holder = TempDir::new("file-fence-panic");
        let file = holder.path.join("shared.db");
        let table = table(&Arc::new(Counts::default())).with_project_stack({
            let file = file.clone();
            Arc::new(move |_, _| vec![file.clone()])
        });
        let result = catch_unwind(AssertUnwindSafe(|| {
            table.release_holding_fenced(&file, || panic!("work failed"))
        }));
        assert!(result.is_err());
        assert!(table.open(&holder.path).is_ok());
    }
}

#[test]
fn zit_file_fence_blocks_metadata_only_for_holders() {
    let holder = TempDir::new("metadata-holder");
    let other = TempDir::new("metadata-other");
    let file = holder.path.join("shared.db");
    let table = table(&Arc::new(Counts::default()))
        .with_project_stack(Arc::new(|root, _| vec![root.join("shared.db")]))
        .with_index_reader(Arc::new(|_, _| Err("stand-in".into())));
    table.release_holding_fenced(&file, || {
        for (root, blocked) in [(&holder.path, true), (&other.path, false)] {
            assert_eq!(table.is_fenced_in(root, None), blocked, "{root:?}");
            assert_eq!(table.open_index_reader_in(root, None).is_none(), blocked, "{root:?}");
        }
    });
    assert!(!table.is_fenced_in(&holder.path, None));
    assert!(table.open_index_reader_in(&holder.path, None).is_some());
}

#[test]
fn zit_file_fence_finds_a_retired_status_reader_by_its_old_stack() {
    let holder = TempDir::new("retired-holder");
    let file = holder.path.join("shared.db");
    let table = table(&Arc::new(Counts::default()))
        .with_status_opener(counting_status_opener(Arc::new(Counts::default())))
        .with_status_read_bound(Duration::ZERO)
        .with_project_stack(Arc::new(|root, _| vec![root.join("shared.db")]));
    let reader = table.open_status_in(&holder.path, None).unwrap().unwrap();
    let table = table
        .with_project_stamp(Arc::new(|_, _| "new".into()))
        .with_project_stack(Arc::new(|_, _| Vec::new()));
    drop(table.open_status_in(&holder.path, None).unwrap().unwrap());
    assert_eq!(table.table.lock().unwrap().status_retired.len(), 1);
    table.release_holding_fenced(&file, || {
        assert!(table.table.lock().unwrap().status_retired.is_empty());
    });
    drop(reader);
}
