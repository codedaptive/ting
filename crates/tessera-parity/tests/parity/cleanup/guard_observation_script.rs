//! Builds a finite step queue for the fixture at `root`; exhaustion fails closed. A `RealKernelUntilAbsent` step can
//! answer repeatedly without consuming the step, but cannot extend the observation engine's physical deadline.
use std::collections::VecDeque;
use std::path::Path;

use super::{GuardObservationController, GuardObservationStep};

pub fn guard_observation_script(
    root: &Path,
    steps: Vec<GuardObservationStep>,
) -> GuardObservationController {
    GuardObservationController {
        root: root.to_path_buf(),
        steps: VecDeque::from(steps),
        current: None,
        probes: Vec::new(),
        exhausted: false,
    }
}
