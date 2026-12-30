//! `discard_replaced_index`: drop the index a registration over a base replaces.
//! Proved by zit_seed_then_register_over_base and zit_pin_then_register_over_base in
//! crates/ccting/tests/sync/builder_register_project.rs, and by discard_replaced_index_refuses_this_process_own_locks
//! in the integration group of discard_replaced_index_tests.rs.

use std::io::{Error, ErrorKind};
use std::path::Path;

use host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use store::location::database_path_in;

use super::discard_index_files;
use super::take_root_lock::take_root_lock;
use crate::folder::{index_folder, read_writer_lock_in, release_writer_lock_in};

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
pub(crate) fn discard_replaced_index(root: &Path, folder: Option<&str>) -> std::io::Result<()> {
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
