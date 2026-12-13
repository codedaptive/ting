use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use index_workers::{run_watched_pool, PoolEvents, SystemClock};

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
        if self
            .release_arrivals
            .as_ref()
            .is_some_and(|(last, _)| (1..=*last).all(|item| self.log.contains(&Event::Arrived(item))))
        {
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
    assert_eq!(run_watched_pool(8, 4, 4, work, Arc::new(SystemClock::new()), &mut events), 8);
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
    let mut events = Events { zero_budget: Some(0), release_take: Some((0, release)), ..Events::default() };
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

#[test]
fn a_worker_panic_is_raised_again() {
    let outcome = std::panic::catch_unwind(|| {
        let mut events = Events::default();
        let work = Arc::new(|i| if i == 5 { panic!("item 5") } else { i });
        run_watched_pool(20, 3, 4, work, Arc::new(SystemClock::new()), &mut events)
    });
    let panic = outcome.expect_err("the worker panic must reach the caller");
    assert_eq!(panic.downcast_ref::<&str>(), Some(&"item 5"));
}
