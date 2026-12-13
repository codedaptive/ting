use crate::lock::{with_record_lock, LOCK_WAIT};
use crate::merge::{merge_record, now_iso, RegisterOptions, PROJECT_FLAG_PINNED};
use crate::paths::record_path;
use crate::records::{parse_record, write_record, RegisteredProject};
use shared_paths::canonical_path;
use std::io;
use std::path::Path;

/// Sets `PROJECT_FLAG_PINNED` on `root`'s record (by its canonical path), registering the root when it has no
/// record, as one read-modify-write under the record lock, and returns the record. Every other bit and field is kept.
/// A record already pinned is not rewritten. A record that does not parse, or names another root, reads as absent
/// (`parse_record`), as `register_project` documents, so it is replaced by a new pinned record.
pub fn pin_project(state_dir: &Path, root: &Path) -> io::Result<RegisteredProject> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    with_record_lock(state_dir, &canonical, LOCK_WAIT, || {
        let file = record_path(state_dir, &canonical);
        let existing = std::fs::read_to_string(&file).ok().and_then(|text| parse_record(&text, &canonical));
        let (rec, write) = pinned_record(existing, &canonical, &now_iso());
        if write {
            write_record(&file, &rec)?;
        }
        Ok(rec)
    })
}

/// Clears `PROJECT_FLAG_PINNED` on `root`'s record (by its canonical path) under the record lock and returns the
/// record; every other bit and field is kept, and a record not pinned is not rewritten. None when the root has no
/// valid record. A record that does not parse, or names another root, reads as absent (`parse_record`), as
/// `register_project` documents, so it gives None and is left as it is.
pub fn unpin_project(state_dir: &Path, root: &Path) -> io::Result<Option<RegisteredProject>> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    with_record_lock(state_dir, &canonical, LOCK_WAIT, || {
        let file = record_path(state_dir, &canonical);
        let Some(existing) = std::fs::read_to_string(&file).ok().and_then(|text| parse_record(&text, &canonical))
        else {
            return Ok(None);
        };
        let (rec, write) = unpinned_record(existing);
        if write {
            write_record(&file, &rec)?;
        }
        Ok(Some(rec))
    })
}

/// `existing` (or, when None, a new record for `canonical_root` registered at `now_iso`; `merge_record` with no
/// options) with the pinned bit set, and whether it must be written: false only when `existing` was already pinned,
/// which leaves it as it was.
pub(crate) fn pinned_record(
    existing: Option<RegisteredProject>,
    canonical_root: &str,
    now_iso: &str,
) -> (RegisteredProject, bool) {
    let mut rec = merge_record(existing, canonical_root, &RegisterOptions::default(), now_iso);
    if rec.flags & PROJECT_FLAG_PINNED != 0 {
        return (rec, false);
    }
    rec.flags |= PROJECT_FLAG_PINNED;
    (rec, true)
}

/// `rec` with the pinned bit cleared, and whether it must be written: false when it was not pinned, which leaves it
/// as it was.
pub(crate) fn unpinned_record(mut rec: RegisteredProject) -> (RegisteredProject, bool) {
    if rec.flags & PROJECT_FLAG_PINNED == 0 {
        return (rec, false);
    }
    rec.flags &= !PROJECT_FLAG_PINNED;
    (rec, true)
}
