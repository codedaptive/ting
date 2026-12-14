use crate::error::SeedError;
use crate::locks::{take_writer_lock, wal_verdict};
use crate::seed::SeedMethod;
use crate::staging::stage_search_sidecar;
use builder_folder::release_writer_lock_in;
use host_lock::writer::WRITER_LOCK_FILE;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use store_handle::Store;

/// Copy `source_db` (the database of the worktree `source`) to `staged` under the fence (the fork's
/// `fencedSnapshot`, seed.ts:492-534), then its search sidecar under the same fence (`stage_search_sidecar`), and
/// return how the database was copied with the sidecar copies staged (none when the sidecar is absent or may be
/// torn). Tessera's fence is the source's `writer.pid` in `folder`. When this builder holds it, `source_store` is its
/// open writer: its TRUNCATE checkpoint runs and the copy follows, the builder running one job at a time so nothing
/// writes meanwhile. Otherwise the seed takes the lock itself (`SourceBusy` when another holder keeps it), opens a writer
/// to checkpoint, and holds the lock until the copies end.
///
/// Runs inside a seed job on the builder's job runner (`seed_from_sibling`), the only thread that takes
/// `writer.pid`, so no other take in this process races the lock. With `source_store` Some, the caller keeps its
/// hold on the source owned for the whole call, so its release and stop must wait for this job.
pub(crate) fn fenced_snapshot(
    source: &Path,
    folder: Option<&str>,
    source_db: &Path,
    staged: &Path,
    source_store: Option<&Store>,
) -> Result<(SeedMethod, Vec<(PathBuf, String)>), SeedError> {
    if let Some(store) = source_store {
        // The outcome is not read: the WAL check around the copy decides whether the snapshot is clean.
        let _ = store.truncate_wal();
        return checked_copy(source_db, staged);
    }
    if !take_writer_lock(source, folder)? {
        return Err(SeedError::SourceBusy(format!("{}'s writer lock is held by another process", source.display())));
    }
    let copied = checkpoint_and_copy(source_db, staged);
    release_writer_lock_in(source, folder, WRITER_LOCK_FILE);
    copied
}

/// Under the source's writer lock: open a writer, checkpoint, and copy. The writer closes when this returns, before
/// the lock goes; the fork releases the lock first (seed.ts:526-533). Closing under the lock means the close-time
/// checkpoint SQLite runs still has the source to itself; the cost is only that other writers wait that much
/// longer, and nothing in the copy depends on the order.
fn checkpoint_and_copy(source_db: &Path, staged: &Path) -> Result<(SeedMethod, Vec<(PathBuf, String)>), SeedError> {
    let store = open_checkpoint_writer(source_db)?;
    let _ = store.truncate_wal();
    checked_copy(source_db, staged)
}

/// The writer `checkpoint_and_copy` checkpoints with: `Store::open_writer`, whose 30 s busy timeout is also how
/// long the TRUNCATE checkpoint waits on a reader pinning the WAL.
fn open_checkpoint_writer(source_db: &Path) -> Result<Store, store_kit::StoreError> {
    Store::open_writer(source_db)
}

/// Copy, accepted only when the source's WAL was empty before and after it (`wal_verdict`); then the sidecar.
fn checked_copy(source_db: &Path, staged: &Path) -> Result<(SeedMethod, Vec<(PathBuf, String)>), SeedError> {
    let before = wal_len(source_db);
    let method = clone_or_copy(source_db, staged)?;
    wal_verdict(before, wal_len(source_db))?;
    Ok((method, stage_search_sidecar(source_db, staged)))
}

/// The size of `<db>-wal`, None when it is absent (the fork's `walSize`, seed.ts:469-475).
pub(crate) fn wal_len(db: &Path) -> Option<u64> {
    std::fs::metadata(side_file(db, "-wal")).ok().map(|metadata| metadata.len())
}

/// Clone `source` to `staged` on macOS (APFS `clonefile(2)` through `/bin/cp -c`, which shares the blocks), and
/// copy it anywhere else or when the clone fails, removing what `cp` left first (the fork's `cloneOrCopy`,
/// seed.ts:478-490). `cp`'s output is discarded: its failure only selects the copy. The fork bounds `cp` with a
/// 60 s timeout; std's `Command` has none, and a clone is a metadata-only call.
pub(crate) fn clone_or_copy(source: &Path, staged: &Path) -> Result<SeedMethod, SeedError> {
    #[cfg(target_os = "macos")]
    {
        use std::process::{Command, Stdio};
        let cloned = Command::new("/bin/cp")
            .arg("-c")
            .arg(source)
            .arg(staged)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        if cloned {
            return Ok(SeedMethod::Clone);
        }
        let _ = std::fs::remove_file(staged);
    }
    std::fs::copy(source, staged)?;
    Ok(SeedMethod::Copy)
}

/// `database` with `suffix` appended to its file name: `<db>-wal`, `<db>-shm`, `<db>-journal`.
pub(crate) fn side_file(database: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(database);
    name.push(suffix);
    PathBuf::from(name)
}
