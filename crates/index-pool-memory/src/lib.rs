//! Records pool activity and releases blocked work when a chosen event arrives.

use index_clock_api::PoolClock;
use index_pool_api::PoolEvents;
use std::sync::{mpsc, Arc};
use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Budget(usize),
    Arrived(usize),
    Late(usize, Duration),
    Abandoned(usize, Duration),
    Take(usize, usize),
}

#[derive(Default)]
pub struct Events {
    pub log: Vec<Event>,
    pub budgets: Vec<Option<Duration>>,
    pub clock: Option<Arc<dyn PoolClock>>,
    pub times: Vec<Duration>,
    pub release_arrivals: Option<(usize, mpsc::Sender<()>)>,
    pub release_take: Option<(usize, mpsc::Sender<()>)>,
    pub stop_at: Option<usize>,
}

impl PoolEvents<usize> for Events {
    fn budget(&mut self, i: usize) -> Option<Duration> {
        self.log.push(Event::Budget(i));
        self.budgets.get(i).copied().flatten()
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
        if let Some(clock) = &self.clock { self.times.push(clock.now()); }
        self.log.push(Event::Late(i, budget));
    }

    fn abandoned(&mut self, i: usize, after: Duration) -> usize {
        if let Some(clock) = &self.clock { self.times.push(clock.now()); }
        self.log.push(Event::Abandoned(i, after));
        usize::MAX - i
    }

    fn take(&mut self, i: usize, result: usize) -> bool {
        self.log.push(Event::Take(i, result));
        if self.release_take.as_ref().is_some_and(|(item, _)| *item == i) {
            self.release_take.take().unwrap().1.send(()).unwrap();
        }
        self.stop_at != Some(i)
    }
}
