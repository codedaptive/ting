use cli_nav_fresh::fresh_checkpoint;
use vcs_fake::Repository;
use ccvcslib::Vcs;
use tool_protocol::{FreshSync, FreshSyncError, FreshSyncRace};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::Duration;
use tool_support::checkpoint::{AnswerCheckpoint, Dirty};

/// Records each `hold`, and answers each `sync_racing` with the next scripted race and records the time it was
/// passed. A `StillRunning` race took all of that time on `clock`, as a real race does.
struct ScriptedSync {
    held: Mutex<Vec<PathBuf>>,
    races: Mutex<VecDeque<FreshSyncRace>>,
    passed: Mutex<Vec<Duration>>,
    clock: AtomicU64,
}

impl FreshSync for ScriptedSync {
    fn hold(&self, root: &Path) {
        self.held.lock().unwrap().push(root.to_path_buf());
    }

    fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
        unreachable!("the wait syncs through sync_racing")
    }

    fn sync_racing(&self, root: &Path, within: Duration) -> FreshSyncRace {
        assert_eq!(root, Path::new("/project"));
        assert_eq!(*self.held.lock().unwrap(), [PathBuf::from("/project")], "the root is held before it is synced");
        self.passed.lock().unwrap().push(within);
        let race = self.races.lock().unwrap().pop_front().expect("unexpected sync");
        if matches!(race, FreshSyncRace::StillRunning(_)) {
            self.clock.fetch_add(u64::try_from(within.as_millis()).unwrap(), Ordering::SeqCst);
        }
        race
    }
}

/// Runs the wait from clock 100 with the `timeout` bound: its checkpoint (or error), whether a still-running sync
/// was handed back, the times each sync was passed, and the sleeps.
fn run(
    vcs: &Repository,
    measures: &[Option<usize>],
    races: Vec<FreshSyncRace>,
    timeout: u64,
) -> (Result<(AnswerCheckpoint, bool), String>, Vec<Duration>, Vec<u64>) {
    let sync = ScriptedSync { held: Mutex::new(Vec::new()), races: Mutex::new(races.into()), passed: Mutex::new(Vec::new()), clock: AtomicU64::new(100) };
    let mut measures: VecDeque<_> = measures.iter().copied().collect();
    let mut sleeps = Vec::new();
    let result = fresh_checkpoint(
        Path::new("/project"),
        vcs,
        &mut || measures.pop_front().expect("unexpected measure"),
        &sync,
        timeout,
        &|| sync.clock.load(Ordering::SeqCst),
        &mut |ms| {
            sleeps.push(ms);
            sync.clock.fetch_add(ms, Ordering::SeqCst);
        },
    );
    assert!(measures.is_empty(), "unconsumed measurements");
    assert!(sync.races.lock().unwrap().is_empty(), "unconsumed syncs");
    assert_eq!(*sync.held.lock().unwrap(), [PathBuf::from("/project")], "the root is held once");
    let passed = sync.passed.lock().unwrap().clone();
    (result.map(|(checkpoint, settled)| (checkpoint, settled.is_some())), passed, sleeps)
}

#[test]
fn zut_fresh_checkpoint_waits_syncs_and_reports() {
    let vcs = Repository::default();
    let root = Path::new("/project");
    vcs.make_repository(root).unwrap();
    let head = vcs.commit_index(root, "a", "a@b", "init").unwrap();
    let checkpoint = |pending, waited_ms, timed_out| AnswerCheckpoint {
        head: Some(head.0.clone()), dirty: Dirty::None, pending, fresh: pending == Some(0),
        waited_ms, timed_out, sync_error: None,
    };
    let sync = ScriptedSync {
        held: Mutex::default(), races: Mutex::new([FreshSyncRace::Done(Ok(3))].into()),
        passed: Mutex::default(), clock: AtomicU64::new(0),
    };
    sync.hold(Path::new("/project"));
    tool_protocol::contracts::fresh_sync::done(&sync, Path::new("/project"), Duration::ZERO, Ok(3));
    let ms = Duration::from_millis;
    let contended = || FreshSyncRace::Done(Err(FreshSyncError::LockContended("held".into())));
    let (_running, still_running) = mpsc::channel();
    type Row = (&'static str, Vec<Option<usize>>, Vec<FreshSyncRace>, u64, Result<(AnswerCheckpoint, bool), String>, Vec<Duration>, Vec<u64>);
    let rows: Vec<Row> = vec![
        ("fresh at once", vec![Some(0)], vec![], 1000, Ok((checkpoint(Some(0), 0, false), false)), vec![], vec![]),
        ("one sync", vec![Some(2), Some(0)], vec![FreshSyncRace::Done(Ok(2))], 1000, Ok((checkpoint(Some(0), 0, false), false)), vec![ms(1000)], vec![]),
        ("contention retries after a poll", vec![Some(2), Some(2), Some(2), Some(0)], vec![contended(), contended(), FreshSyncRace::Done(Ok(2))], 1000,
            Ok((checkpoint(Some(0), 500, false), false)), vec![ms(1000), ms(750), ms(500)], vec![250, 250]),
        ("contention to the bound", vec![Some(1), Some(1), Some(1)], vec![contended(), contended()], 300,
            Ok((checkpoint(Some(1), 300, true), false)), vec![ms(300), ms(50)], vec![250, 50]),
        ("a sync still running at the bound is handed back", vec![Some(2), Some(1)], vec![FreshSyncRace::StillRunning(still_running)], 1000,
            Ok((checkpoint(Some(1), 1000, true), true)), vec![ms(1000)], vec![]),
        ("a failed sync is an error", vec![Some(2), Some(1)], vec![FreshSyncRace::Done(Err(FreshSyncError::Failed("boom".into())))], 1000,
            Err("boom".into()), vec![ms(1000)], vec![]),
        ("no builder with files pending is an error", vec![Some(2), Some(2)], vec![FreshSyncRace::Done(Err(FreshSyncError::NoBuilder))], 1000,
            Err("this session holds the index read-only".into()), vec![ms(1000)], vec![]),
    ];
    for (name, measures, races, timeout, expected, passed, sleeps) in rows {
        assert_eq!(run(&vcs, &measures, races, timeout), (expected, passed, sleeps), "{name}");
    }
}
