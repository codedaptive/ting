// codechi:test rit
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Barrier, Mutex};
use std::time::Duration;

use super::{run_watched_pool, PoolClock, PoolEvents, SystemClock, VirtualClock};

#[derive(Debug, PartialEq, Eq)]
enum Event {
    Budget(usize),
    Arrived(usize),
    Late(usize, Duration),
    Abandoned(usize, Duration),
    Take(usize, usize),
}

#[derive(Default)]
struct Events {
    log: Vec<Event>,
    zero_budget: Option<usize>,
    release_arrivals: Option<(usize, mpsc::Sender<()>)>,
    release_take: Option<(usize, mpsc::Sender<()>)>,
    stop_at: Option<usize>,
}

impl PoolEvents<usize> for Events {
    fn budget(&mut self, i: usize) -> Option<Duration> {
        self.log.push(Event::Budget(i));
        (self.zero_budget == Some(i)).then_some(Duration::ZERO)
    }

    fn arrived(&mut self, i: usize) {
        self.log.push(Event::Arrived(i));
        if self.release_arrivals.as_ref().is_some_and(|(last, _)| {
            (1..=*last).all(|item| self.log.contains(&Event::Arrived(item)))
        }) {
            self.release_arrivals.take().unwrap().1.send(()).unwrap();
        }
    }

    fn late(&mut self, i: usize, budget: Duration) {
        self.log.push(Event::Late(i, budget));
    }

    fn abandoned(&mut self, i: usize, after: Duration) -> usize {
        self.log.push(Event::Abandoned(i, after));
        999
    }

    fn take(&mut self, i: usize, result: usize) -> bool {
        self.log.push(Event::Take(i, result));
        if self.release_take.as_ref().is_some_and(|(item, _)| *item == i) {
            self.release_take.take().unwrap().1.send(()).unwrap();
        }
        self.stop_at != Some(i)
    }
}

fn takes(events: &Events) -> Vec<(usize, usize)> {
    events.log.iter().filter_map(|event| match event {
        Event::Take(i, result) => Some((*i, *result)),
        _ => None,
    }).collect()
}

#[test]
fn no_item_past_the_window_starts_while_the_head_is_blocked() {
    // Item 0 is held until items 1 and 2 (the rest of a window of 3) have arrived. Until work(0) returns the pool
    // cannot hand item 0 over, so the window stays at 0..3 and no item above 2 may start; a window of 4 would let
    // a free thread start item 3 meanwhile.
    let (release, wait) = mpsc::channel();
    let wait = Mutex::new(wait);
    let head_done = AtomicBool::new(false);
    let highest_before_head = Arc::new(AtomicUsize::new(0));
    let mut events = Events { release_arrivals: Some((2, release)), ..Events::default() };
    let work = Arc::new({
        let highest = highest_before_head.clone();
        move |i| {
            if i == 0 {
                wait.lock().unwrap().recv().unwrap();
                head_done.store(true, Ordering::SeqCst);
            } else if !head_done.load(Ordering::SeqCst) {
                highest.fetch_max(i, Ordering::SeqCst);
            }
            i * 10
        }
    });
    assert_eq!(run_watched_pool(60, 6, 3, work, Arc::new(SystemClock::new()), &mut events), 60);
    assert_eq!(takes(&events), (0..60).map(|i| (i, i * 10)).collect::<Vec<_>>());
    assert_eq!(highest_before_head.load(Ordering::SeqCst), 2);
}

#[test]
fn arrivals_pulse_while_head_is_blocked_but_never_for_the_head() {
    let (release, wait) = mpsc::channel();
    let wait = Mutex::new(wait);
    let mut events = Events { release_arrivals: Some((3, release)), ..Events::default() };
    let work = Arc::new(move |i| {
        if i == 0 { wait.lock().unwrap().recv().unwrap(); }
        i * 10
    });
    assert_eq!(run_watched_pool(8, 4, 4, work, Arc::new(SystemClock::new()), &mut events), 8);
    let mut head = 0;
    let mut arrivals = Vec::new();
    for event in &events.log {
        match event {
            Event::Arrived(i) => { assert!(*i > head); arrivals.push(*i); }
            Event::Take(i, _) => head = i + 1,
            _ => {}
        }
    }
    arrivals.sort_unstable();
    for i in 1..=3 { assert_eq!(arrivals.iter().filter(|&&n| n == i).count(), 1); }
    assert_eq!(takes(&events), (0..8).map(|i| (i, i * 10)).collect::<Vec<_>>());
}

#[test]
fn no_budget_takes_real_results_without_late_or_abandonment() {
    let mut events = Events::default();
    assert_eq!(run_watched_pool(5, 2, 3, Arc::new(|i| i + 10), Arc::new(SystemClock::new()), &mut events), 5);
    assert_eq!(takes(&events), vec![(0, 10), (1, 11), (2, 12), (3, 13), (4, 14)]);
    assert!(!events.log.iter().any(|e| matches!(e, Event::Late(..) | Event::Abandoned(..))));
}

#[test]
fn zero_budget_abandons_blocked_work_and_drops_its_late_result() {
    let (release, wait) = mpsc::channel();
    let (finished, done) = mpsc::channel();
    let wait = Mutex::new(wait);
    let mut events = Events {
        zero_budget: Some(0), release_take: Some((0, release)), ..Events::default()
    };
    let work = Arc::new(move |i| {
        if i == 0 {
            wait.lock().unwrap().recv().unwrap();
            finished.send(()).unwrap();
        }
        i + 10
    });
    assert_eq!(run_watched_pool(5, 2, 3, work, Arc::new(SystemClock::new()), &mut events), 5);
    done.recv().unwrap();
    assert_eq!(takes(&events), vec![(0, 999), (1, 11), (2, 12), (3, 13), (4, 14)]);
    let late = events.log.iter().position(|e| *e == Event::Late(0, Duration::ZERO)).unwrap();
    let abandoned = events.log.iter().position(|e| *e == Event::Abandoned(0, Duration::ZERO)).unwrap();
    let taken = events.log.iter().position(|e| *e == Event::Take(0, 999)).unwrap();
    assert!(late < abandoned && abandoned < taken);
    assert_eq!(events.log.iter().filter(|e| matches!(e, Event::Late(0, _) | Event::Abandoned(0, _))).count(), 2);
    assert_eq!(events.log.iter().filter(|e| **e == Event::Budget(0)).count(), 1);
}

/// Sends once when dropped, so a test learns that a panic is unwinding through the work that holds it.
struct SendOnDrop(mpsc::Sender<()>);

impl Drop for SendOnDrop {
    fn drop(&mut self) {
        let _ = self.0.send(());
    }
}

#[test]
fn a_panic_after_abandonment_is_not_raised_again() {
    // Item 0 is abandoned at once (zero budget), released from `take(0)`, and then panics; item 1 finishes only once
    // that panic is unwinding, so the panic happens before the pool ends and the run must still return normally.
    let (release, wait) = mpsc::channel();
    let (panicking, unwinding) = mpsc::channel();
    let (wait, unwinding) = (Mutex::new(wait), Mutex::new(unwinding));
    let mut events = Events {
        zero_budget: Some(0), release_take: Some((0, release)), ..Events::default()
    };
    let work = Arc::new(move |i| {
        if i == 0 {
            let _signal = SendOnDrop(panicking.clone());
            wait.lock().unwrap().recv().unwrap();
            panic!("item 0 after its abandonment");
        }
        if i == 1 {
            unwinding.lock().unwrap().recv().unwrap();
        }
        i + 10
    });
    assert_eq!(run_watched_pool(3, 2, 2, work, Arc::new(SystemClock::new()), &mut events), 3);
    assert_eq!(takes(&events), vec![(0, 999), (1, 11), (2, 12)]);
    assert!(events.log.contains(&Event::Abandoned(0, Duration::ZERO)));
}

#[test]
fn a_result_received_without_a_deadline_is_taken_normally() {
    let mut events = Events::default();
    assert_eq!(run_watched_pool(1, 1, 1, Arc::new(|_| 42), Arc::new(SystemClock::new()), &mut events), 1);
    assert_eq!(takes(&events), vec![(0, 42)]);
    assert!(!events.log.iter().any(|e| matches!(e, Event::Abandoned(..))));
}

#[test]
fn a_false_take_stops_after_that_item() {
    let mut events = Events { stop_at: Some(9), ..Events::default() };
    assert_eq!(run_watched_pool(100, 4, 4, Arc::new(|i| i), Arc::new(SystemClock::new()), &mut events), 10);
    assert_eq!(takes(&events), (0..10).map(|i| (i, i)).collect::<Vec<_>>());
}

#[test]
fn stop_does_not_wait_for_another_item_past_its_zero_budget() {
    let started = Arc::new(Barrier::new(2));
    let (release, wait) = mpsc::channel();
    let wait = Mutex::new(wait);
    let mut events = Events { stop_at: Some(0), zero_budget: Some(1), ..Events::default() };
    let work = Arc::new(move |i| {
        if i < 2 { started.wait(); }
        if i == 1 { wait.lock().unwrap().recv().unwrap(); }
        i
    });
    assert_eq!(run_watched_pool(2, 2, 2, work, Arc::new(SystemClock::new()), &mut events), 1);
    release.send(()).unwrap();
    assert_eq!(takes(&events), vec![(0, 0)]);
    assert!(!events.log.iter().any(|e| matches!(e, Event::Late(1, _) | Event::Abandoned(1, _))));
}

#[derive(Debug, PartialEq, Eq)]
enum TimedEvent {
    Late(usize, Duration, Duration),
    Abandoned(usize, Duration, Duration),
    Take(usize, usize),
}

struct TimedEvents {
    clock: Arc<VirtualClock>,
    release: Option<mpsc::Sender<()>>,
    log: Vec<TimedEvent>,
}

impl PoolEvents<usize> for TimedEvents {
    fn budget(&mut self, i: usize) -> Option<Duration> {
        (i == 0).then_some(Duration::from_millis(50))
    }

    fn arrived(&mut self, _: usize) {}

    fn late(&mut self, i: usize, budget: Duration) {
        self.log.push(TimedEvent::Late(i, budget, self.clock.now()));
    }

    fn abandoned(&mut self, i: usize, after: Duration) -> usize {
        self.log.push(TimedEvent::Abandoned(i, after, self.clock.now()));
        999
    }

    fn take(&mut self, i: usize, result: usize) -> bool {
        self.log.push(TimedEvent::Take(i, result));
        if i == 0 {
            self.release.take().unwrap().send(()).unwrap();
        }
        true
    }
}

#[test]
fn positive_budget_fires_late_and_abandonment_at_one_and_three_times_budget() {
    let clock = Arc::new(VirtualClock::new());
    let (release, wait) = mpsc::channel();
    let (finished, done) = mpsc::channel();
    let wait = Mutex::new(wait);
    let work = Arc::new(move |i| {
        if i == 0 {
            wait.lock().unwrap().recv().unwrap();
            finished.send(()).unwrap();
        }
        i + 10
    });
    let mut events = TimedEvents { clock: clock.clone(), release: Some(release), log: Vec::new() };

    assert_eq!(run_watched_pool(4, 2, 3, work, clock, &mut events), 4);
    done.recv().unwrap();
    assert_eq!(events.log, vec![
        TimedEvent::Late(0, Duration::from_millis(50), Duration::from_millis(50)),
        TimedEvent::Abandoned(0, Duration::from_millis(150), Duration::from_millis(150)),
        TimedEvent::Take(0, 999),
        TimedEvent::Take(1, 11),
        TimedEvent::Take(2, 12),
        TimedEvent::Take(3, 13),
    ]);
}

#[test]
fn a_worker_panic_is_raised_again() {
    let outcome = std::panic::catch_unwind(|| {
        let mut events = Events::default();
        run_watched_pool(20, 3, 4, Arc::new(|i| if i == 5 { panic!("item 5") } else { i }), Arc::new(SystemClock::new()), &mut events)
    });
    assert!(outcome.is_err());
}

mod integration {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{mpsc, Arc};
    use std::time::Duration;

    use ::repo_state::git::temp_dir;
    use ::shared::git::default_vcs;
    use ::store::Store;

    use crate::index::index_repo_with::index_repo_with;
    use crate::index::index_seams::IndexSeams;
    use crate::index::index_test_support::write;
    use crate::index::{extract_one, IndexOptions, IndexPhase, IndexProgress, SystemClock};
    use crate::NoSearchSink;

    #[test]
    fn zit_extractors_read_a_whole_batch_ahead_of_the_writer_at_a_batch_boundary() {
        let dir = temp_dir("index-writer-batch-ahead");
        let root = dir.join("project");
        let paths: Vec<_> = (0..60).map(|i| format!("src/f{i:02}.rs")).collect();
        for (i, path) in paths.iter().enumerate() {
            write(&root, path, &format!("pub fn f{i:02}() {{}}\n"));
        }
        let store = Store::open_writer(&dir.join("parallel.db")).unwrap();
        let reference = Store::open_writer(&dir.join("serial.db")).unwrap();
        let options = IndexOptions {
            threads: 2, window: 0, files_per_batch: 20, indexed_at: Some(12345), resolve: false,
            ..IndexOptions::default()
        };
        let (reached, wait) = mpsc::channel();
        let calls = AtomicUsize::new(0);
        let seams = IndexSeams {
            extract: Arc::new(move |root, path, overrides, at, frameworks, _cancel| {
                if calls.fetch_add(1, Ordering::SeqCst) == 39 {
                    reached.send(()).unwrap();
                }
                extract_one(root, path, overrides, at, frameworks)
            }),
            budget: Arc::new(|_, _| None),
            clock: Arc::new(SystemClock::new()),
            ..IndexSeams::default()
        };
        let mut takes = Vec::new();
        let mut gated = false;
        let mut progress = |p: &IndexProgress| {
            if p.phase == IndexPhase::Parsing && p.current > 0
                && p.current_file.as_deref() == paths.get(p.current - 1).map(String::as_str)
            {
                takes.push((p.current, p.current_file.clone().unwrap()));
                if p.current == 20 && !gated {
                    gated = true;
                    wait.recv_timeout(Duration::from_secs(60))
                        .expect("extractors never reached the second batch's end");
                }
            }
        };
        index_repo_with(&root, &store, &options, &mut NoSearchSink, &mut progress, None, seams, &default_vcs()).unwrap();
        assert!(gated);
        assert_eq!(takes, paths.iter().enumerate().map(|(i, path)| (i + 1, path.clone())).collect::<Vec<_>>());

        let serial = IndexOptions { threads: 1, window: 1, ..options };
        let seams = IndexSeams { budget: Arc::new(|_, _| None), ..IndexSeams::default() };
        index_repo_with(&root, &reference, &serial, &mut NoSearchSink, &mut |_| {}, None, seams, &default_vcs()).unwrap();
        let files = store.all_files().unwrap();
        assert_eq!(files, reference.all_files().unwrap());
        assert_eq!(files.iter().map(|file| &file.path).collect::<Vec<_>>(), paths.iter().collect::<Vec<_>>());
        for (i, path) in paths.iter().enumerate() {
            let nodes = store.nodes_by_file(path).unwrap();
            assert_eq!(nodes, reference.nodes_by_file(path).unwrap());
            assert!(nodes.iter().any(|node| node.file_path == *path && node.name == format!("f{i:02}")));
        }
    }
}
