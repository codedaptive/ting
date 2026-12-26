// codechi:test zit
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;

use super::bounded_measurement::bounded_measurement;
use super::measurement_pending::Answer;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_test_support::{wait_until, Hold, LIMIT, LONG};
use super::{PendingChangeCounts, PendingChangeReport};

const COUNTED: PendingChangeReport = PendingChangeReport {
    counts: PendingChangeCounts { added: 1, modified: 0, removed: 0 },
    sparse_unread: false,
};

struct Held {
    release: Sender<()>,
    exited: Arc<AtomicBool>,
    caller: JoinHandle<Answer>,
}

fn held(registry: &'static MeasurementRegistry, database: &'static str, abandoned: bool) -> Held {
    let (release, released) = mpsc::channel::<()>();
    let (ready, entered) = mpsc::channel();
    let exited = Arc::new(AtomicBool::new(false));
    let exiting = exited.clone();
    let start = Instant::now();
    let after = if abandoned { start + LONG * 2 } else { start };
    let (hold, _parked, release_clock) = Hold::new(start, after);
    let caller = std::thread::spawn(move || {
        let path = Path::new(database);
        bounded_measurement(registry, path, path, LONG, &|| hold.clock(), move |_, _| {
            ready.send(()).unwrap();
            let _ = released.recv();
            exiting.store(true, Ordering::SeqCst);
            Ok(Some(COUNTED))
        })
    });
    entered.recv_timeout(LIMIT).expect("the worker entered");
    drop(release_clock);
    Held {
        release,
        exited,
        caller,
    }
}

fn measured(
    registry: &'static MeasurementRegistry,
    database: &str,
) -> (Option<PendingChangeReport>, usize) {
    let runs = Arc::new(AtomicUsize::new(0));
    let work_runs = runs.clone();
    let path = Path::new(database);
    let answer = bounded_measurement(registry, path, path, LONG, &Instant::now, move |_, _| {
        work_runs.fetch_add(1, Ordering::SeqCst);
        Ok(Some(COUNTED))
    });
    (answer.unwrap(), runs.load(Ordering::SeqCst))
}

#[test]
fn a_fence_joins_its_own_database_and_refuses_it_until_the_last_fence_drops() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let other = held(&REGISTRY, "other.db", false);
    for abandoned in [false, true] {
        assert!(
            wait_until(|| REGISTRY.unfinished() == 1),
            "abandoned {abandoned}: only the other database is measured"
        );
        let live = held(&REGISTRY, "fenced.db", abandoned);
        assert!(
            wait_until(|| REGISTRY.waiters(Path::new("fenced.db")) == usize::from(!abandoned)),
            "abandoned {abandoned}: only a timed-out caller has left"
        );
        let exited = live.exited.clone();
        let fencing = std::thread::spawn(move || {
            let fence = REGISTRY.fence(Path::new("keep/../fenced.db"));
            (fence, exited.load(Ordering::SeqCst))
        });
        let joining = wait_until(|| {
            let state = REGISTRY.state.lock().unwrap();
            state.live.iter().any(|(_, handle)| handle.is_none())
        });
        let settled = wait_until(|| live.caller.is_finished());
        let premature = fencing.is_finished();
        drop(live.release);
        let (outer, worker_exited) = fencing.join().unwrap();
        assert!(
            joining,
            "abandoned {abandoned}: the fence takes the worker to join"
        );
        assert!(
            settled,
            "abandoned {abandoned}: the caller settles while its worker is held"
        );
        assert!(
            !premature,
            "abandoned {abandoned}: the fence waits for the held worker"
        );
        assert!(
            worker_exited,
            "abandoned {abandoned}: the worker ends before the fence returns"
        );
        assert_eq!(live.caller.join().unwrap().unwrap(), None);

        let inner = REGISTRY.fence(Path::new("fenced.db"));
        assert_eq!(measured(&REGISTRY, "fenced.db"), (None, 0), "two fences");
        drop(outer);
        assert_eq!(measured(&REGISTRY, "fenced.db"), (None, 0), "one fence");
        drop(inner);
        assert_eq!(
            measured(&REGISTRY, "fenced.db"),
            (Some(COUNTED), 1),
            "no fence"
        );
    }
    drop(other.release);
    assert_eq!(
        other.caller.join().unwrap().unwrap(),
        Some(COUNTED),
        "the other database's measurement was never stopped"
    );
    REGISTRY.end();
}
