//! What taking a writer lock found.

use super::WriterLockInfo;
use std::path::PathBuf;

/// The outcome of `try_acquire_writer_lock`: the slot is this process's (with the record now in place), or
/// another holder's (`existing`, None when its record cannot be read).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriterAcquire {
    Acquired {
        pid_path: PathBuf,
        info: WriterLockInfo,
    },
    Taken {
        existing: Option<WriterLockInfo>,
        pid_path: PathBuf,
    },
}
