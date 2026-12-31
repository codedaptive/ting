use super::{deadline_tests::FakeClock, Deadline};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[test]
fn elapsed_includes_time_after_the_bound() {
    let received = Instant::now();
    let clock = Arc::new(FakeClock(Mutex::new(received + Duration::from_millis(2300))));
    let deadline = Deadline::since(clock, received, Duration::from_secs(2));
    assert_eq!(deadline.elapsed(), Duration::from_millis(2300));
}
