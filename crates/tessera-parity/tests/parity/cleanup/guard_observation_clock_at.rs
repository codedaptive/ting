//! Maps a logical clock point onto the observation deadline the engine computed for its fixture.
use std::time::Instant;

use super::GuardObservationClock;

impl GuardObservationClock {
    pub fn at(self, deadline: Instant) -> Instant {
        match self {
            GuardObservationClock::BeforeDeadline(by) => deadline
                .checked_sub(by)
                .expect("the scripted point is after the process started"),
            GuardObservationClock::AtDeadline => deadline,
            GuardObservationClock::AfterDeadline(by) => deadline + by,
        }
    }
}
