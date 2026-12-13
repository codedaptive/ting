use crate::layers::store_layer;
use crate::lock::{with_record_lock, LOCK_WAIT};
use crate::paths::record_path;
use crate::records::{parse_record, write_record, RegisteredProject};
use shared_paths::canonical_path;
use std::io;
use std::path::Path;

/// The decision `settle_project_if_unchanged` applies to an unchanged record (the fork's `RecordSettlement`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordSettlement {
    /// Drop the record, and the root's layer record with it.
    Remove,
    /// Record this as the root's git common dir; every other field stays.
    UpdateCommonDir(String),
    /// Leave the record as it is.
    Keep,
}

/// The result of `settle_project_if_unchanged` (the fork's `'removed' | 'updated' | 'kept' | 'changed' | 'gone'`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettleOutcome {
    /// The record was unchanged and removed, with its layer record.
    Removed,
    /// The record was unchanged and its common dir was rewritten.
    Updated,
    /// The record was unchanged and left as it is.
    Kept,
    /// The record differs from the expected one, or its file does not parse; left as it is.
    Changed,
    /// There is no record.
    Gone,
}

/// Settles `expected.root`'s record under its record lock, only while the record is still exactly `expected` (every
/// field). `expected.root` is used as the canonical root it already is, not canonicalized again, so the record of a
/// folder that is gone is still found. A record file that does not parse is `Changed`, no file is `Gone`, and a
/// record that differs is `Changed`; each is left as it is and `decide` is not run. Otherwise `decide` runs under the
/// same lock and its answer is applied: `Keep` is `Kept`; `UpdateCommonDir` writes the record with that common dir
/// and every other field kept, `Updated`; `Remove` removes the record and then its layer record, `Removed` (or
/// `Gone` when the record file had already gone). An error from `decide` is returned and the record stays.
pub fn settle_project_if_unchanged(
    state_dir: &Path,
    expected: &RegisteredProject,
    decide: impl FnOnce() -> io::Result<RecordSettlement>,
) -> io::Result<SettleOutcome> {
    let root = expected.root.as_str();
    with_record_lock(state_dir, root, LOCK_WAIT, || {
        let file = record_path(state_dir, root);
        let Some(current) = std::fs::read_to_string(&file).ok().and_then(|text| parse_record(&text, root)) else {
            return Ok(if file.exists() { SettleOutcome::Changed } else { SettleOutcome::Gone });
        };
        if current != *expected {
            return Ok(SettleOutcome::Changed);
        }
        match decide()? {
            RecordSettlement::Keep => Ok(SettleOutcome::Kept),
            RecordSettlement::UpdateCommonDir(dir) => {
                write_record(&file, &RegisteredProject { common_dir: Some(dir), ..current })?;
                Ok(SettleOutcome::Updated)
            }
            RecordSettlement::Remove => {
                Ok(if remove_record_and_layer(state_dir, root)? { SettleOutcome::Removed } else { SettleOutcome::Gone })
            }
        }
    })
}

/// What removing a record file reports: true when it was removed, false when there was none (`NotFound`); any other
/// error is returned as it is.
pub(crate) fn removal_outcome(removal: io::Result<()>) -> io::Result<bool> {
    match removal {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// Removes `canonical_root`'s record file, then its layer record; the caller holds the record lock. The record goes
/// first so a failure between the two leaves the layer file in place, and `copy_in_applies` refusing. True when a
/// record was removed, false when there was none (a missing layer record is fine either way); any other failure to
/// remove either is returned.
pub(crate) fn remove_record_and_layer(state_dir: &Path, canonical_root: &str) -> io::Result<bool> {
    let removed = removal_outcome(std::fs::remove_file(record_path(state_dir, canonical_root)))?;
    store_layer(state_dir, canonical_root, None)?;
    Ok(removed)
}

/// Removes `root`'s record and then its layer record (by its canonical path) under the record lock; the root's files
/// and index are left alone. The record goes first so a failure between the two leaves the layer file in place, and
/// `copy_in_applies` refusing. True when a record was removed, false when there was none (a missing layer record is
/// fine either way); any other failure to remove either is returned.
pub fn unregister_project(state_dir: &Path, root: &Path) -> io::Result<bool> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    with_record_lock(state_dir, &canonical, LOCK_WAIT, || remove_record_and_layer(state_dir, &canonical))
}
