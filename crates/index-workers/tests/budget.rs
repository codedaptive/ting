use index_clock_memory::VirtualClock;
use index_workers::run_watched_pool;
use index_pool_memory::{Event, Events};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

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
    let budget = Duration::from_millis(50);
    let mut events = Events {
        clock: Some(clock.clone()),
        budgets: vec![Some(budget)],
        release_take: Some((0, release)),
        ..Events::default()
    };

    assert_eq!(run_watched_pool(4, 2, 3, work, clock, &mut events), 4);
    done.recv().unwrap();
    assert_eq!(events.times, [budget, budget * 3]);
    events.log.retain(|e| !matches!(e, Event::Budget(_) | Event::Arrived(_)));
    assert_eq!(
        events.log,
        [
            Event::Late(0, budget),
            Event::Abandoned(0, budget * 3),
            Event::Take(0, usize::MAX),
            Event::Take(1, 11),
            Event::Take(2, 12),
            Event::Take(3, 13),
        ]
    );
}
