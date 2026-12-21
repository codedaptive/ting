use std::path::Path;

use ::host_lock::writer::{writer_lock_held_message, WriterLockInfo};

pub(super) enum LayerWait<'a> {
    WriterLock(Option<&'a WriterLockInfo>, &'a Path),
    Rebuild,
    PriorBuild,
    Closing,
}

impl LayerWait<'_> {
    pub(super) fn message(&self, root: &str) -> String {
        match self {
            Self::WriterLock(existing, pid_path) => writer_lock_held_message(*existing, pid_path),
            Self::Rebuild => format!("a rebuild of {root} is under way"),
            Self::PriorBuild => format!("an earlier build of {root} is under way"),
            Self::Closing => format!("the index of {root} is being closed"),
        }
    }
}
