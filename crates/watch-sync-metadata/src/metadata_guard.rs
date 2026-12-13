//! `metadata_guard`: the watcher's `is_unchanged` hook over the disk and the index's records.

use std::path::PathBuf;
use std::sync::Arc;

use super::is_file_state_current::is_file_state_current;
use ::source_files_limits::stat_of;
use ::shared::FileRecord;

type RecordLookup = Arc<dyn Fn(&str) -> Option<FileRecord> + Send + Sync>;

/// The fork's guard closure: one `stat` and one record lookup per source event, true when the file under `root`
/// still matches its record (`is_file_state_current`). The file's size and time are read as discovery records them
/// (`stat_of`). A file that cannot be stat'ed, or is not a regular file, counts as changed, so the sync reconciles it.
pub fn metadata_guard(root: PathBuf, lookup: RecordLookup) -> Arc<dyn Fn(&str) -> bool + Send + Sync> {
    Arc::new(move |rel: &str| {
        let stat = std::fs::metadata(root.join(rel)).ok().filter(|m| m.is_file()).map(|m| stat_of(&m, m.len()));
        is_file_state_current(stat, lookup(rel).as_ref())
    })
}
