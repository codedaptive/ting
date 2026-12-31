//! A logical clock point relative to the observation deadline. Scripts name boundary points without elapsed-time
//! assertions; the observation engine still polls real children and enforces its physical deadline.
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GuardObservationClock {
    BeforeDeadline(Duration),
    AtDeadline,
    AfterDeadline(Duration),
}
