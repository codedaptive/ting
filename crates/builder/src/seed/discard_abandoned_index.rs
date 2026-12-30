//! `discard_abandoned_index`: remove the index a killed build left behind.

use std::path::Path;

use host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use store::location::database_path_in;

use super::clear_data_folder::clear_data_folder;
use super::is_unfinished_index;
use super::take_root_lock::take_root_lock;
use crate::folder::{index_folder, release_writer_lock_in};

/// The writer-lock mode this call's records carry.
const DISCARD_LOCK_MODE: &str = "seed";

/// Discard the abandoned index of `root` in `folder` (`is_abandoned_index`; None is the default folder,
/// `index_folder`, and the locks are that folder's): take its `rebuild.pid` (so no reader opens it meanwhile) and
/// its `writer.pid` (so no writer is mid-index; the fork takes `codegraph.lock`, which Ting does not have), check
/// again that it still reads as unfinished (`is_unfinished_index`), then remove everything in its data folder but
/// `.gitignore` and those two locks, and release the locks this call took. True when the index is gone (it may
/// already have been); false when a rebuild holds the root (`rebuild_held`), when a live process holds either lock,
/// when it no longer reads as unfinished, or when an entry could not be removed. The `rebuild_held` check is
/// made once, on entry. The caller must make sure no hold of this builder takes `root` meanwhile: taking a lock
/// answers Acquired for this process's own record, and this call then releases it. That is why the builder calls it
/// (`discard_abandoned_root`) only for a root it has no hold of, marked `building`, which keeps a hold off until it
/// returns.
/// The fork's `discardAbandonedIndex` (`4fdda779 seed.ts:305-341`), which also discards an index with a schema whose
/// `index_state` is not "complete"; Ting keeps that one (SPEC rule 56).
pub fn discard_abandoned_index(root: &Path, rebuild_held: &dyn Fn(&Path) -> bool, folder: Option<&str>) -> bool {
    let db = database_path_in(root, index_folder(folder).as_deref());
    if !db.exists() {
        return true;
    }
    if rebuild_held(root) || !take_root_lock(root, folder, DISCARD_LOCK_MODE, REBUILD_LOCK_FILE) {
        return false;
    }
    let discarded = take_root_lock(root, folder, DISCARD_LOCK_MODE, WRITER_LOCK_FILE) && {
        let removed = is_unfinished_index(&db) && db.parent().is_some_and(clear_data_folder);
        release_writer_lock_in(root, folder, WRITER_LOCK_FILE);
        removed
    };
    release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
    discarded
}
