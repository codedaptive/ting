// codechi:test zut
use super::{Clock, Deadline};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub(super) struct FakeClock(pub(super) Mutex<Instant>);

impl Clock for FakeClock {
    fn now(&self) -> Instant {
        *self.0.lock().unwrap()
    }
}

#[test]
fn deadline_remaining() {
    let start = Instant::now();
    let clock = Arc::new(FakeClock(Mutex::new(start)));
    let bounded = Deadline::after(clock.clone(), Duration::from_millis(250));
    for (elapsed, expected) in [(0, Some(250)), (100, Some(150)), (250, Some(0)), (500, Some(0))] {
        *clock.0.lock().unwrap() = start + Duration::from_millis(elapsed);
        assert_eq!(bounded.remaining(), expected.map(Duration::from_millis), "{elapsed}");
    }
    assert_eq!(Deadline::unbounded().remaining(), None);
}
