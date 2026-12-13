use crate::error::SeedError;
use builder_folder::{read_writer_lock_in, try_acquire_writer_lock_in};
use host_lock::writer::{WriterAcquire, WRITER_LOCK_FILE};
use std::path::Path;
use std::time::Duration;

/// Tries, and the pause between them: the fork's `LOCK_ATTEMPTS` and `LOCK_RETRY_MS` (seed.ts:426-427). A
/// writer holds the lock across one job; past four pauses the holder is busy and the seed gives up.
const LOCK_ATTEMPTS: u32 = 5;
const LOCK_RETRY: Duration = Duration::from_millis(100);

/// The writer-lock mode a seed's record carries.
const SEED_LOCK_MODE: &str = "seed";

/// Take `root`'s writer lock in `folder`: Ok(true) when this seed now holds it (the caller releases it with
/// `release_writer_lock_in`), Ok(false) when another holder, this process included (`own_lock_verdict`), kept it
/// through every try, and an error when the lock could not be written.
pub(crate) fn take_writer_lock(root: &Path, folder: Option<&str>) -> Result<bool, SeedError> {
    let taken =
        retry_lock(LOCK_ATTEMPTS, LOCK_RETRY, &mut || try_writer_lock_once(root, folder), &mut std::thread::sleep);
    taken.transpose().map(|held| held.is_some())
}

/// One try: Some(Ok) when the lock is this seed's own, None for a miss, Some(Err) when it could not be written.
/// The record is read before the try, since an `Acquired` answer alone does not say whether this process held the
/// lock already. The read and the try cannot race another take in this process: a seed runs on the builder's job
/// runner, the only thread that takes `writer.pid` (`seed_from_sibling`).
pub(crate) fn try_writer_lock_once(root: &Path, folder: Option<&str>) -> Option<Result<(), SeedError>> {
    let existing_pid = read_writer_lock_in(root, folder, WRITER_LOCK_FILE).map(|holder| holder.pid);
    match try_acquire_writer_lock_in(root, folder, SEED_LOCK_MODE, WRITER_LOCK_FILE) {
        Ok(acquire) => {
            let acquired = matches!(acquire, WriterAcquire::Acquired { .. });
            own_lock_verdict(existing_pid, std::process::id(), acquired).then_some(Ok(()))
        }
        Err(error) => Some(Err(SeedError::from(error))),
    }
}

/// Whether this call now holds `lock_file` of `root` in `folder` (`try_acquire_writer_lock_in`), its record carrying
/// `mode`.
pub(crate) fn take_root_lock(root: &Path, folder: Option<&str>, mode: &str, lock_file: &str) -> bool {
    matches!(try_acquire_writer_lock_in(root, folder, mode, lock_file), Ok(WriterAcquire::Acquired { .. }))
}

/// Call `attempt` up to `attempts` times, calling `sleep(delay)` between two tries but not after the last, and
/// return the first `Some` (the fork's `acquireWithRetry`, seed.ts:421-439). A writer holds `writer.pid` across
/// one job, so past a few tries the holder is busy and the caller gives up rather than wait.
pub fn retry_lock<T>(
    attempts: u32,
    delay: Duration,
    attempt: &mut dyn FnMut() -> Option<T>,
    sleep: &mut dyn FnMut(Duration),
) -> Option<T> {
    for n in 0..attempts {
        if let Some(taken) = attempt() {
            return Some(taken);
        }
        if n + 1 < attempts {
            sleep(delay);
        }
    }
    None
}

/// True when the lock is the seed's own: `acquired` (the try answered `Acquired`) and the record read before the
/// try (`existing_pid`, None when there was none) did not name this process (`own_pid`). `try_acquire_writer_lock`
/// answers `Acquired` to a process that already holds the lock, and `release_writer_lock` removes any record with
/// this process's pid, so a seed taking a lock another part of this process holds (the builder's hold on the
/// source or the target) would strip that holder's fence when it released. The fork's `FileLock` never re-enters
/// (seed.ts:421-439), so such a try is a miss: `SourceBusy` for the source, `TargetLocked` for the target.
pub(crate) fn own_lock_verdict(existing_pid: Option<u32>, own_pid: u32, acquired: bool) -> bool {
    existing_pid != Some(own_pid) && acquired
}

/// Ok when the source's WAL was absent or empty both before and after the copy, so every committed page was in
/// the main file being copied and no writer appended meanwhile. It stands in for the fork's read transaction held
/// across the copy (seed.ts:515-522): an empty WAL before and after, taken under `writer.pid` with the builder
/// running one job at a time, is enough for this builder's writers, and a grown WAL discards
/// the copy. Otherwise `SourceBusy` naming both sizes, an absent WAL as 0.
pub fn wal_verdict(before: Option<u64>, after: Option<u64>) -> Result<(), SeedError> {
    let (before, after) = (before.unwrap_or(0), after.unwrap_or(0));
    if before == 0 && after == 0 {
        return Ok(());
    }
    Err(SeedError::SourceBusy(format!("the source WAL held {before} bytes before the copy and {after} after")))
}
