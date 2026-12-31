use super::deadline_tests::FakeClock;
use super::Deadline;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[test]
fn deadline_at() {
    let start = Instant::now();
    let clock = Arc::new(FakeClock(Mutex::new(start)));
    let deadline = Deadline::after(clock.clone(), Duration::from_secs(2));
    for elapsed in [0, 750, 3000] {
        *clock.0.lock().unwrap() = start + Duration::from_millis(elapsed);
        assert_eq!(deadline.at(), Some(start + Duration::from_millis(2000)), "{elapsed}");
    }
    assert_eq!(Deadline::unbounded().at(), None);
}
