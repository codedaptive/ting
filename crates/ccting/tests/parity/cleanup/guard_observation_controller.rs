//! The scripted probe and clock for one fixture. Steps are consumed in order; only a `RealKernelUntilAbsent` step is
//! answered more than once, staying at the front until the kernel reports an absence. `current` is the consumed step
//! whose `after` point the next clock read takes. The record keeps every probe answered with its source, so an
//! injected answer stays visible beside a real kernel one.
use std::collections::VecDeque;
use std::path::PathBuf;

use super::{GuardObservationStep, GuardProbeFact};

pub struct GuardObservationController {
    pub root: PathBuf,
    pub steps: VecDeque<GuardObservationStep>,
    pub current: Option<GuardObservationStep>,
    pub probes: Vec<GuardProbeFact>,
    pub exhausted: bool,
}
