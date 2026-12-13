use index_workers::{run_watched_pool, PoolClock, PoolEvents, VirtualClock};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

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
    assert_eq!(
        events.log,
        vec![
            TimedEvent::Late(0, Duration::from_millis(50), Duration::from_millis(50)),
            TimedEvent::Abandoned(0, Duration::from_millis(150), Duration::from_millis(150)),
            TimedEvent::Take(0, 999),
            TimedEvent::Take(1, 11),
            TimedEvent::Take(2, 12),
            TimedEvent::Take(3, 13),
        ]
    );
}
