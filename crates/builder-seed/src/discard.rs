use crate::abandoned::is_unfinished_index;
use crate::locks::take_root_lock;
use builder_folder::{index_folder, read_writer_lock_in, release_writer_lock_in};
use host_lock_rebuild::REBUILD_LOCK_FILE;
use host_lock_writer::WRITER_LOCK_FILE;
use std::io::{Error, ErrorKind};
use std::path::Path;
use store_location::database_path_in;

/// The entries of the data folder a clear keeps.
const KEPT: [&str; 3] = [".gitignore", REBUILD_LOCK_FILE, WRITER_LOCK_FILE];

/// Remove every entry of `dir` but `KEPT`, folders with their contents; true when each is gone.
pub(crate) fn clear_data_folder(dir: &Path) -> bool {
    let Ok(mut entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries.all(|entry| {
        let Ok(entry) = entry else {
            return false;
        };
        let name = entry.file_name();
        if KEPT.iter().any(|kept| name == *kept) {
            return true;
        }
        let removed = match entry.file_type() {
            Ok(kind) if kind.is_dir() => std::fs::remove_dir_all(entry.path()),
            _ => std::fs::remove_file(entry.path()),
        };
        match removed {
            Err(error) => error.kind() == ErrorKind::NotFound,
            Ok(()) => true,
        }
    })
}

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
/// `index_state` is not "complete"; Tessera keeps that one (SPEC rule 56).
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

/// Drop `root`'s index in `folder` (None is the default folder, `index_folder`): remove everything in its data
/// folder but `.gitignore`, `writer.pid` and `rebuild.pid`, which are the caller's own and stay as they are. With no
/// index there, nothing is touched. Takes and releases no lock: the caller must hold the root's `writer.pid` in that
/// folder and have closed its store on that index. An `Other` error when an entry could not be removed.
pub fn discard_index_files(root: &Path, folder: Option<&str>) -> std::io::Result<()> {
    let db = database_path_in(root, index_folder(folder).as_deref());
    if !db.exists() || db.parent().is_some_and(clear_data_folder) {
        return Ok(());
    }
    Err(Error::other(format!("could not remove the index of {}", root.display())))
}

/// The writer-lock mode this call's records carry.
const REGISTER_LOCK_MODE: &str = "register";

/// Drop `root`'s index in `folder` (None is the default folder, `index_folder`; the locks are that folder's), which
/// an overlay registered over a base is built at, and which an index registered over a base replaces when it was
/// copied in: a copied-in index is not the folder's own (spec rule 11). With no index there, nothing is taken. Takes `rebuild.pid` (so no reader opens it meanwhile) then `writer.pid`
/// (so no writer is mid-index), removes everything in the data folder but `.gitignore` and those two locks
/// (`discard_index_files`), and releases both, leaving no lock file of its own. `WouldBlock` when a live process
/// holds either lock, this process included: when either lock file already names this process, nothing is taken or
/// removed, so a builder that holds the root never loses its `writer.pid`; such a caller drops the index with
/// `discard_index_files`. An `Other` error when an entry could not be removed.
pub fn discard_replaced_index(root: &Path, folder: Option<&str>) -> std::io::Result<()> {
    if !database_path_in(root, index_folder(folder).as_deref()).exists() {
        return Ok(());
    }
    let in_use = || Error::new(ErrorKind::WouldBlock, format!("the index of {} is in use", root.display()));
    let own = |file| read_writer_lock_in(root, folder, file).is_some_and(|holder| holder.pid == std::process::id());
    if own(REBUILD_LOCK_FILE) || own(WRITER_LOCK_FILE) {
        return Err(in_use());
    }
    if !take_root_lock(root, folder, REGISTER_LOCK_MODE, REBUILD_LOCK_FILE) {
        return Err(in_use());
    }
    if !take_root_lock(root, folder, REGISTER_LOCK_MODE, WRITER_LOCK_FILE) {
        release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
        return Err(in_use());
    }
    let dropped = discard_index_files(root, folder);
    release_writer_lock_in(root, folder, WRITER_LOCK_FILE);
    release_writer_lock_in(root, folder, REBUILD_LOCK_FILE);
    dropped
}
