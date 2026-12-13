//! Completed creation evidence survives observation-only teardown; it grants no renewed numeric-pid authority.
use std::process::ExitStatus;

use super::GuardProbeFact;

#[derive(Clone, Debug, PartialEq)]
pub struct GuardProbeProof {
    pub pid: u32,
    pub expected: u32,
    pub status: ExitStatus,
    pub group: GuardProbeFact,
}
