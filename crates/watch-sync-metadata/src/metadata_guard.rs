//! `metadata_guard`: the watcher's `is_unchanged` hook over the disk and the index's records.

use std::path::PathBuf;
use std::sync::Arc;

use super::is_file_state_current::is_file_state_current;
use source_api::SourceRead;
use shared_model::FileRecord;

type RecordLookup = Arc<dyn Fn(&str) -> Option<FileRecord> + Send + Sync>;

/// The fork's guard closure: one `stat` and one record lookup per source event, true when the file under `root`
/// still matches its record (`is_file_state_current`). The file's size and time are read as discovery records them
/// (`stat_of`). A file that cannot be stat'ed, or is not a regular file, counts as changed, so the sync reconciles it.
pub fn metadata_guard(
    sources: Arc<dyn SourceRead + Send + Sync>,
    root: PathBuf,
    lookup: RecordLookup,
) -> Arc<dyn Fn(&str) -> bool + Send + Sync> {
    Arc::new(move |rel: &str| {
        let stat = sources.stat(&root.join(rel)).ok();
        is_file_state_current(stat, lookup(rel).as_ref())
    })
}
