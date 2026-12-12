use std::path::Path;
use std::time::Duration;

use host_lock::writer::{WriterAcquire, WRITER_LOCK_FILE};

use super::own_lock_verdict::own_lock_verdict;
use super::{retry_lock, SeedError};
use crate::folder::{read_writer_lock_in, try_acquire_writer_lock_in};

const LOCK_ATTEMPTS: u32 = 5;
const LOCK_RETRY: Duration = Duration::from_millis(100);

const SEED_LOCK_MODE: &str = "seed";

pub(super) fn take_writer_lock(root: &Path, folder: Option<&str>) -> Result<bool, SeedError> {
    let taken =
        retry_lock(LOCK_ATTEMPTS, LOCK_RETRY, &mut || try_writer_lock_once(root, folder), &mut std::thread::sleep);
    taken.transpose().map(|held| held.is_some())
}

pub(super) fn try_writer_lock_once(root: &Path, folder: Option<&str>) -> Option<Result<(), SeedError>> {
    let existing_pid = read_writer_lock_in(root, folder, WRITER_LOCK_FILE).map(|holder| holder.pid);
    match try_acquire_writer_lock_in(root, folder, SEED_LOCK_MODE, WRITER_LOCK_FILE) {
        Ok(acquire) => {
            let acquired = matches!(acquire, WriterAcquire::Acquired { .. });
            own_lock_verdict(existing_pid, std::process::id(), acquired).then_some(Ok(()))
        }
        Err(error) => Some(Err(SeedError::from(error))),
    }
}
