//! One scripted group observation: the answer it gives, and the logical clock points read before and after it. A
//! `RealKernelUntilAbsent` step reads `before` around each pending kernel answer and `after` only once it is consumed.
use super::{GuardObservationClock, GuardObservationProbe};

#[derive(Clone, Copy, Debug)]
pub struct GuardObservationStep {
    pub probe: GuardObservationProbe,
    pub before: GuardObservationClock,
    pub after: GuardObservationClock,
}
