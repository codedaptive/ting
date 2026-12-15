use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use index_clock_memory::VirtualClock;
use index_workers::run_watched_pool;
use index_pool_memory::{Event, Events};

fn takes(events: &Events) -> Vec<(usize, usize)> {
    events
        .log
        .iter()
        .filter_map(|event| match event {
            Event::Take(i, result) => Some((*i, *result)),
            _ => None,
        })
        .collect()
}

#[test]
fn arrivals_pulse_while_head_is_blocked_but_never_for_the_head() {
    let (release, wait) = mpsc::channel();
    let wait = Mutex::new(wait);
    let mut events = Events { release_arrivals: Some((3, release)), ..Events::default() };
    let work = Arc::new(move |i| {
        if i == 0 {
            wait.lock().unwrap().recv().unwrap();
        }
        i * 10
    });
    assert_eq!(run_watched_pool(8, 4, 4, work, Arc::new(VirtualClock::new()), &mut events), 8);
    let mut head = 0;
    let mut arrivals = Vec::new();
    for event in &events.log {
        match event {
            Event::Arrived(i) => {
                assert!(*i > head);
                arrivals.push(*i);
            }
            Event::Take(i, _) => head = i + 1,
            _ => {}
        }
    }
    arrivals.sort_unstable();
    for i in 1..=3 {
        assert_eq!(arrivals.iter().filter(|&&n| n == i).count(), 1);
    }
    assert_eq!(takes(&events), (0..8).map(|i| (i, i * 10)).collect::<Vec<_>>());
}

#[test]
fn zero_budget_abandons_blocked_work_and_drops_its_late_result() {
    let (release, wait) = mpsc::channel();
    let (finished, done) = mpsc::channel();
    let wait = Mutex::new(wait);
    let mut events = Events { budgets: vec![Some(Duration::ZERO)], release_take: Some((0, release)), ..Events::default() };
    let work = Arc::new(move |i| {
        if i == 0 {
            wait.lock().unwrap().recv().unwrap();
            finished.send(()).unwrap();
        }
        i + 10
    });
    assert_eq!(run_watched_pool(5, 2, 3, work, Arc::new(VirtualClock::new()), &mut events), 5);
    done.recv().unwrap();
    assert_eq!(takes(&events), vec![(0, usize::MAX), (1, 11), (2, 12), (3, 13), (4, 14)]);
    let late = events.log.iter().position(|e| *e == Event::Late(0, Duration::ZERO)).unwrap();
    let abandoned = events.log.iter().position(|e| *e == Event::Abandoned(0, Duration::ZERO)).unwrap();
    let taken = events.log.iter().position(|e| *e == Event::Take(0, usize::MAX)).unwrap();
    assert!(late < abandoned && abandoned < taken);
    assert_eq!(events.log.iter().filter(|e| matches!(e, Event::Late(0, _) | Event::Abandoned(0, _))).count(), 2);
    assert_eq!(events.log.iter().filter(|e| **e == Event::Budget(0)).count(), 1);
}

#[test]
fn a_worker_panic_is_raised_again() {
    let outcome = std::panic::catch_unwind(|| {
        let mut events = Events::default();
        let work = Arc::new(|i| if i == 5 { panic!("item 5") } else { i });
        run_watched_pool(20, 3, 4, work, Arc::new(VirtualClock::new()), &mut events)
    });
    let panic = outcome.expect_err("the worker panic must reach the caller");
    assert_eq!(panic.downcast_ref::<&str>(), Some(&"item 5"));
}
