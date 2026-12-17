// codechi:test rit
//! The shared-measurement registry at the bounded seam. A caller on a resolved root already in flight joins that
//! measurement: one work invocation, one slot, the first caller's deadline, every caller's error. The join is found
//! before the two-worker cap is checked. Joins are observed through `MeasurementRegistry::waiters`, never by a sleep.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, PoisonError};
use std::time::{Duration, Instant};

use super::bounded_measurement::bounded_measurement;
use super::measurement_registry::MeasurementRegistry;
use super::measurement_test_support::{wait_until, Hold, LIMIT};
use super::pending_change_counts::PendingChangeCounts;
use ::store::StoreError;

impl MeasurementRegistry {
    pub(super) fn unfinished(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .live
            .iter()
            .filter(|(_, handle)| handle.as_ref().is_none_or(|h| !h.is_finished()))
            .count()
    }

    pub(super) fn waiters(&self, root: &Path) -> usize {
        let root = super::measurement_root::measurement_root(root).unwrap();
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pending
            .iter()
            .find(|(key, _)| *key == root)
            .map_or(0, |(_, pending)| pending.waiters.load(Ordering::SeqCst))
    }

    pub(super) fn is_idle(&self) -> bool {
        self.waiting_roots() == 0 && self.unfinished() == 0
    }

    fn waiting_roots(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pending
            .len()
    }

    pub(super) fn is_poisoned(&self) -> bool {
        self.state.is_poisoned()
    }

    pub(super) fn with_admission_locked<T>(&self, work: impl FnOnce() -> T) -> T {
        let _guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        work()
    }
}

const LONG: Duration = Duration::from_secs(60);

fn counts(added: usize) -> PendingChangeCounts {
    PendingChangeCounts {
        added,
        ..Default::default()
    }
}

fn root() -> &'static Path {
    Path::new("measure/root")
}

#[test]
fn a_caller_on_a_root_in_flight_joins_it_and_occupies_no_second_slot() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let (release, held) = mpsc::channel::<()>();
    let owner_runs = Arc::new(AtomicUsize::new(0));
    let runs = owner_runs.clone();
    let owner = std::thread::spawn(move || {
        bounded_measurement(
            &REGISTRY,
            root(),
            Path::new("index.db"),
            LONG,
            &Instant::now,
            move |_, _| {
                runs.fetch_add(1, Ordering::SeqCst);
                let _ = held.recv();
                Ok(Some(counts(1)))
            },
        )
    });
    assert!(
        wait_until(|| REGISTRY.waiters(root()) == 1),
        "the owner's measurement is in flight"
    );
    let joiner_runs = Arc::new(AtomicUsize::new(0));
    let joins = joiner_runs.clone();
    let joiner = std::thread::spawn(move || {
        bounded_measurement(
            &REGISTRY,
            root(),
            Path::new("index.db"),
            Duration::ZERO,
            &Instant::now,
            move |_, _| {
                joins.fetch_add(1, Ordering::SeqCst);
                Ok(None)
            },
        )
    });
    assert!(
        wait_until(|| REGISTRY.waiters(root()) == 2),
        "the zero-bound caller joins the measurement in flight"
    );
    let other = bounded_measurement(
        &REGISTRY,
        Path::new("measure/other"),
        Path::new("index.db"),
        LONG,
        &Instant::now,
        |_, _| Ok(Some(counts(2))),
    );
    drop(release);
    let owner = owner.join().unwrap();
    let joiner = joiner.join().unwrap();
    assert_eq!(owner.unwrap(), Some(counts(1)));
    assert_eq!(
        joiner.unwrap(),
        Some(counts(1)),
        "the joined caller takes the one measurement's answer"
    );
    assert_eq!(
        other.unwrap(),
        Some(counts(2)),
        "a distinct root still enters the spare slot"
    );
    assert_eq!(
        owner_runs.load(Ordering::SeqCst),
        1,
        "one work invocation serves the root"
    );
    assert_eq!(
        joiner_runs.load(Ordering::SeqCst),
        0,
        "the joined caller starts no work of its own"
    );
    REGISTRY.end();
}

#[test]
fn equivalent_lexical_spellings_of_one_root_share_one_measurement() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let spelled = Path::new("measure/keep/../root");
    let (release, held) = mpsc::channel::<()>();
    let owner_runs = Arc::new(AtomicUsize::new(0));
    let runs = owner_runs.clone();
    let owner = std::thread::spawn(move || {
        bounded_measurement(
            &REGISTRY,
            root(),
            Path::new("index.db"),
            LONG,
            &Instant::now,
            move |_, _| {
                runs.fetch_add(1, Ordering::SeqCst);
                let _ = held.recv();
                Ok(Some(counts(3)))
            },
        )
    });
    assert!(
        wait_until(|| REGISTRY.waiters(root()) == 1),
        "the owner's measurement is in flight"
    );
    let joiner_runs = Arc::new(AtomicUsize::new(0));
    let joins = joiner_runs.clone();
    let joiner = std::thread::spawn(move || {
        bounded_measurement(
            &REGISTRY,
            spelled,
            Path::new("index.db"),
            Duration::ZERO,
            &Instant::now,
            move |_, _| {
                joins.fetch_add(1, Ordering::SeqCst);
                Ok(None)
            },
        )
    });
    assert!(
        wait_until(|| REGISTRY.waiters(root()) == 2),
        "the other spelling joins the same measurement"
    );
    drop(release);
    assert_eq!(owner.join().unwrap().unwrap(), Some(counts(3)));
    assert_eq!(joiner.join().unwrap().unwrap(), Some(counts(3)));
    assert_eq!(owner_runs.load(Ordering::SeqCst), 1);
    assert_eq!(joiner_runs.load(Ordering::SeqCst), 0);
    REGISTRY.end();
}

#[test]
fn a_joined_caller_inherits_the_first_pending_deadline() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let start = Instant::now();
    // The owner's clock passes its 3 second bound once released, while its worker is still held.
    let (hold, parked, release_clock) = Hold::new(start, start + Duration::from_secs(4));
    let (release_work, held) = mpsc::channel::<()>();
    let (entered_work, work_started) = mpsc::channel();
    let owner = std::thread::spawn(move || {
        let clock = || hold.clock();
        bounded_measurement(
            &REGISTRY,
            root(),
            Path::new("index.db"),
            Duration::from_secs(3),
            &clock,
            move |_, _| {
                entered_work.send(()).unwrap();
                let _ = held.recv();
                Ok(Some(counts(9)))
            },
        )
    });
    assert!(
        parked.recv_timeout(LIMIT).is_ok(),
        "the owner parks at its first checkpoint"
    );
    work_started.recv_timeout(LIMIT).expect("the worker is actually held before the clock advances");
    let joiner_runs = Arc::new(AtomicUsize::new(0));
    let joins = joiner_runs.clone();
    let (joined, joiner_answer) = mpsc::channel();
    let joiner_thread = std::thread::spawn(move || {
        let answer = bounded_measurement(
            &REGISTRY,
            root(),
            Path::new("index.db"),
            LONG,
            &Instant::now,
            move |_, _| {
                joins.fetch_add(1, Ordering::SeqCst);
                Ok(Some(counts(9)))
            },
        );
        let _ = joined.send(answer);
    });
    assert!(
        wait_until(|| REGISTRY.waiters(root()) == 2),
        "the 60 second caller joins the 3 second measurement"
    );
    drop(release_clock);
    let owner = owner.join().unwrap();
    let joiner = joiner_answer
        .recv_timeout(LIMIT)
        .expect("the joined caller is settled with the owner's deadline");
    joiner_thread.join().unwrap();
    assert_eq!(
        REGISTRY.waiters(root()),
        0,
        "timeout removes the pending key"
    );
    assert_eq!(
        REGISTRY.unfinished(),
        1,
        "the blocked thread retains its slot after settlement"
    );
    let later = bounded_measurement(
        &REGISTRY,
        root(),
        Path::new("later.db"),
        LONG,
        &Instant::now,
        |_, _| Ok(Some(counts(2))),
    );
    drop(release_work);
    REGISTRY.end();
    assert_eq!(
        later.unwrap(),
        Some(counts(2)),
        "a new pending call is not a cache hit on the abandoned worker"
    );
    assert_eq!(owner.unwrap(), None, "the owner's bound passed");
    assert_eq!(
        joiner.unwrap(),
        None,
        "the joined caller inherits that unknown answer, not its own 60 seconds"
    );
    assert_eq!(joiner_runs.load(Ordering::SeqCst), 0);
    REGISTRY.end();
}

#[test]
fn a_shared_store_error_is_an_error_for_every_caller() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let (release, held) = mpsc::channel::<()>();
    let owner = std::thread::spawn(move || {
        bounded_measurement(
            &REGISTRY,
            root(),
            Path::new("index.db"),
            LONG,
            &Instant::now,
            move |_, _| {
                let _ = held.recv();
                Err(StoreError::ReadOnly)
            },
        )
    });
    assert!(
        wait_until(|| REGISTRY.waiters(root()) == 1),
        "the owner's measurement is in flight"
    );
    let joiner = std::thread::spawn(move || {
        bounded_measurement(
            &REGISTRY,
            root(),
            Path::new("index.db"),
            Duration::ZERO,
            &Instant::now,
            |_, _| Ok(None),
        )
    });
    assert!(
        wait_until(|| REGISTRY.waiters(root()) == 2),
        "the zero-bound caller joins the failing measurement"
    );
    drop(release);
    let owner = owner
        .join()
        .unwrap()
        .expect_err("the owner gets the store error");
    let joiner = joiner
        .join()
        .unwrap()
        .expect_err("the joined caller gets an error, not unknown");
    // One caller takes the original; the other gets Unreadable with the pinned index path and original Display.
    let original = |error: &StoreError| matches!(error, StoreError::ReadOnly);
    let copy = |error: &StoreError| {
        matches!(error, StoreError::Unreadable { path, reason }
        if path == Path::new("index.db") && reason == &StoreError::ReadOnly.to_string())
    };
    assert!(original(&owner) || copy(&owner), "{owner:?}");
    assert!(original(&joiner) || copy(&joiner), "{joiner:?}");
    assert!(
        original(&owner) || original(&joiner),
        "one caller takes the original error"
    );
    REGISTRY.end();
}

#[test]
fn a_root_in_flight_joins_even_when_both_slots_are_held() {
    static REGISTRY: MeasurementRegistry = MeasurementRegistry::new();
    let (release, held) = mpsc::channel::<()>();
    let (other_release, other_held) = mpsc::channel::<()>();
    let owner = std::thread::spawn(move || {
        bounded_measurement(
            &REGISTRY,
            root(),
            Path::new("index.db"),
            LONG,
            &Instant::now,
            move |_, _| {
                let _ = held.recv();
                Ok(Some(counts(4)))
            },
        )
    });
    assert!(
        wait_until(|| REGISTRY.waiters(root()) == 1),
        "the owner's measurement is in flight"
    );
    let other = std::thread::spawn(move || {
        bounded_measurement(
            &REGISTRY,
            Path::new("measure/other"),
            Path::new("index.db"),
            LONG,
            &Instant::now,
            move |_, _| {
                let _ = other_held.recv();
                Ok(Some(counts(5)))
            },
        )
    });
    assert!(
        wait_until(|| REGISTRY.unfinished() == 2),
        "two distinct workers hold both slots"
    );
    let refused = bounded_measurement(
        &REGISTRY,
        Path::new("measure/third"),
        Path::new("index.db"),
        LONG,
        &Instant::now,
        |_, _| {
            panic!("a third root must not start while two workers are live");
        },
    );
    let joiner = std::thread::spawn(move || {
        bounded_measurement(
            &REGISTRY,
            root(),
            Path::new("index.db"),
            Duration::ZERO,
            &Instant::now,
            |_, _| Ok(None),
        )
    });
    assert!(
        wait_until(|| REGISTRY.waiters(root()) == 2),
        "the join is found before the cap is checked"
    );
    drop(release);
    drop(other_release);
    assert_eq!(
        refused.unwrap(),
        None,
        "two distinct held workers deny a third root"
    );
    assert_eq!(owner.join().unwrap().unwrap(), Some(counts(4)));
    assert_eq!(
        joiner.join().unwrap().unwrap(),
        Some(counts(4)),
        "a join is not refused by the full slots"
    );
    assert_eq!(other.join().unwrap().unwrap(), Some(counts(5)));
    REGISTRY.end();
}
