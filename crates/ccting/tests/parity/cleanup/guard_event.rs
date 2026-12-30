//! Boundary facts precede derived exit events; the pre-delete snapshot retains creation ownership and kernel status.
use std::path::PathBuf;
use std::process::ExitStatus;

use super::{GuardProbeFact, GuardProbeProof};

#[derive(Clone, Debug, PartialEq)]
pub enum GuardEvent {
    Signal(u32),
    /// Ok(()) means kill returned 0; Err(errno) means kill returned -1 with that errno.
    /// None is the controlled ClaimSuccess backend, not an actual signal result. No outcome proves exit.
    SignalOutcome(u32, Option<Result<(), i32>>),
    ChildStatus(u32, Result<Option<ExitStatus>, String>),
    GroupProbe(GuardProbeFact),
    GroupExited(u32),
    ExitProved(u32),
    /// Immutable creation, kernel status and raw group evidence, published before filesystem removal.
    PreDelete(PathBuf, Vec<GuardProbeProof>),
    Deleted(PathBuf),
    Retained(PathBuf, String),
}
