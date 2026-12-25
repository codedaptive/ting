use std::path::{Path, PathBuf};

use host_lock::writer::WRITER_LOCK_FILE;
use store::Store;

use super::clone_or_copy::clone_or_copy;
use super::side_file::side_file;
use super::stage_search_sidecar::stage_search_sidecar;
use super::take_writer_lock::take_writer_lock;
use super::{wal_verdict, SeedError, SeedMethod};
use crate::folder::{release_writer_lock_in, LiveHandle};

pub(super) fn fenced_snapshot(
    source: &Path,
    folder: Option<&str>,
    source_db: &Path,
    staged: &Path,
    source_store: Option<&Store>,
    check: &dyn Fn() -> Result<(), SeedError>,
) -> Result<(SeedMethod, Vec<(PathBuf, String)>), SeedError> {
    if let Some(store) = source_store {

        let _ = store.truncate_wal();
        return checked_copy(source_db, staged, check);
    }
    if !take_writer_lock(source, folder)? {
        return Err(SeedError::SourceBusy(format!(
            "{}'s writer lock is held by another process",
            source.display()
        )));
    }
    let copied = checkpoint_and_copy(source_db, staged, check);
    release_writer_lock_in(source, folder, WRITER_LOCK_FILE);
    copied
}

fn checkpoint_and_copy(source_db: &Path, staged: &Path, check: &dyn Fn() -> Result<(), SeedError>) -> Result<(SeedMethod, Vec<(PathBuf, String)>), SeedError> {
    let _live = LiveHandle::open(source_db, "a sibling's seed checkpoint");
    let store = open_checkpoint_writer(source_db)?;
    let _ = store.truncate_wal();
    checked_copy(source_db, staged, check)
}

#[cfg(not(test))]
fn open_checkpoint_writer(source_db: &Path) -> Result<Store, store::StoreError> {
    Store::open_writer(source_db)
}

#[cfg(test)]
fn open_checkpoint_writer(source_db: &Path) -> Result<Store, store::StoreError> {
    Store::open_writer_with_busy_timeout(source_db, std::time::Duration::from_millis(100))
}

fn checked_copy(source_db: &Path, staged: &Path, check: &dyn Fn() -> Result<(), SeedError>) -> Result<(SeedMethod, Vec<(PathBuf, String)>), SeedError> {
    let before = wal_len(source_db);
    check()?;
    let method = clone_or_copy(source_db, staged)?;
    wal_verdict(before, wal_len(source_db))?;
    check()?;
    Ok((method, stage_search_sidecar(source_db, staged)))
}

pub(super) fn wal_len(db: &Path) -> Option<u64> {
    std::fs::metadata(side_file(db, "-wal")).ok().map(|metadata| metadata.len())
}
