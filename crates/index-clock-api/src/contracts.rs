use super::PoolClock;
use std::time::{Duration, Instant};

/// Exercise one new clock. A simulated clock advances only by the wait requests it accepts.
pub fn check(make: impl Fn() -> Box<dyn PoolClock>, simulated: bool) {
    let start = Instant::now();
    let clock = make();
    let created = Instant::now();
    let mut previous = clock.now();
    if simulated {
        assert_eq!(previous, Duration::ZERO);
    } else {
        assert!(previous <= start.elapsed());
    }
    for wait in [Duration::ZERO, Duration::from_nanos(1), Duration::from_secs(7)] {
        assert_eq!(clock.skip(wait), simulated);
        let reading = clock.now();
        assert!(reading >= previous);
        if simulated {
            assert_eq!(reading, previous + wait);
        } else {
            assert!(reading <= start.elapsed());
        }
        previous = reading;
    }
    std::thread::sleep(Duration::from_millis(1));
    let lower = created.elapsed();
    let after = clock.now();
    if simulated {
        assert_eq!(after, previous);
    } else {
        assert!(after >= lower && after <= start.elapsed());
        assert!(after > previous);
    }
}
