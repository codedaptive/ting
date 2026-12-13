//! The answer one scripted group probe gives: a fixture-injected errno, the real kernel once, the real kernel once after
//! a real stall, or the real kernel until it reports an absence.
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GuardObservationProbe {
    InjectedError(Option<i32>),
    RealKernel,
    /// Sleeps the real duration, then reads the real kernel once, as `RealKernel` does.
    RealKernelAfterStall(Duration),
    /// The real kernel on each read of the step; a present or unknown answer keeps the step pending.
    RealKernelUntilAbsent,
}
