use builder_folder::{index_folder, lock_path_in, read_writer_lock_in};
use ccsrv_lock::lockfile::is_process_alive;
use host_lock_rebuild::REBUILD_LOCK_FILE;
use host_lock_writer::WRITER_LOCK_FILE;
use ccvcslib::{OwnRepository, Vcs};
use shared_git::default_vcs;
use std::path::Path;
use store_location::{classify_db_file, database_path_in, DbFileKind};

/// True when `root`'s own index in `folder` (None is the default folder, `index_folder`) was left behind by a killed
/// build before its schema: a `rebuild.pid` is there in that folder whose holder is neither this process nor a rebuild
/// `rebuild_held` sees, no live process holds that folder's `writer.pid`, and the database file is no file, 0 bytes or
/// a SQLite file with no store version (`is_unfinished_index`). The first test is one stat, so a finished index costs
/// nothing more;
/// without a `rebuild.pid` nothing is judged abandoned, since a build that takes none looks the same from outside.
/// `root` must be a checkout root (a repository entry ccvcslib's `own_repository` sees at the root; a dangling `.git`
/// link is none): a plain directory's index is never replaced. The fork's `isAbandonedIndex`
/// (`4fdda779 seed.ts:280-303`) also judges an index with a schema whose `index_state` is not "complete" abandoned;
/// Tessera holds that one and its catch-up finishes it (SPEC rule 56).
pub fn is_abandoned_index(root: &Path, rebuild_held: &dyn Fn(&Path) -> bool, folder: Option<&str>) -> bool {
    if !lock_path_in(root, folder, REBUILD_LOCK_FILE).exists() {
        return false;
    }
    if !default_vcs().own_repository(root).is_ok_and(|own| own != OwnRepository::None) {
        return false;
    }
    if read_writer_lock_in(root, folder, REBUILD_LOCK_FILE).is_some_and(|holder| holder.pid == std::process::id())
        || rebuild_held(root)
    {
        return false;
    }
    if read_writer_lock_in(root, folder, WRITER_LOCK_FILE)
        .is_some_and(|holder| holder.pid > 0 && is_process_alive(holder.pid))
    {
        return false;
    }
    is_unfinished_index(&database_path_in(root, index_folder(folder).as_deref()))
}

/// True when the build of the database file `db` positively died before its schema: there is no file at `db` (a
/// broken symlink included), or the file is 0 bytes or a SQLite file with no store version. Every file with a store
/// schema is false, whatever its build state: it is kept and held, and the catch-up judges its completeness from its
/// own completion mark (`Store::own_completion`). A directory is false. A file that is not SQLite is false: an
/// encrypted index whose key can't be read looks the same, so it is never taken for an unfinished one. A file
/// `classify_db_file` cannot classify (no permission, busy, a symlink to an existing file) is false too.
pub fn is_unfinished_index(db: &Path) -> bool {
    if matches!(db.try_exists(), Ok(false)) {
        return true;
    }
    if db.is_dir() {
        return false;
    }
    matches!(classify_db_file(db), Ok(DbFileKind::NoFile | DbFileKind::NoStoreVersion))
}
