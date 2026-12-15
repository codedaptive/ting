//! `discard_project_index`: discard a project's database and search sidecar before rebuilding.

use std::io;
use std::path::Path;

use ::store_location::remove_database_files;
use index_search::discard_index;
use index_search::sink_warning;
use search_writer::SearchWriter;

/// Removes the database file at `db_path`, attempts WAL/SHM cleanup, then discards its search sidecar, delta and
/// base tiers through `discard_index`. `db_path` is the caller-selected database file, not a project root; no
/// location is selected here. Reuse this path for the build: deletion can change the next location selection.
/// The caller owns the writer/rebuild locks and must release any writers it holds beforehand. A missing index
/// is already discarded. Main database removal errors are returned before touching search.
///
/// A failed search open or discard is `Ok(Some(warning))`, as for `discard_index`; the store is still gone. An
/// unopenable sidecar can therefore remain with a warning, rather than promising its unconditional removal.
pub fn discard_project_index(db_path: &Path) -> io::Result<Option<String>> {
    remove_database_files(db_path)?;
    if !db_path.parent().is_some_and(Path::is_dir) {
        return Ok(None);
    }
    let mut search = match SearchWriter::open(db_path) {
        Ok(writer) => writer,
        Err(error) => return Ok(Some(sink_warning("open", &error))),
    };
    // Opening search may create files, so the main deletion must precede it. `discard_index` repeats the
    // idempotent deletion of the now-missing database and owns the sidecar's warning policy.
    discard_index(db_path, &mut search, remove_database_files)
}
