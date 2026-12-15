//! `is_file_state_current`: whether a file's metadata still matches what the index recorded for it.

use ::source_data::SourceStat;
use shared_model::FileRecord;

/// The fork's `isIndexedFileStateCurrent`, over values so any host can pin it: true only when the file is on disk
/// as a regular file (`current`, its size and whole-millisecond modification time), the index has a record of it
/// (`tracked`), and both size and modification time are equal. Windows' change stream also reports last-access
/// updates, so a read looks like an edit; such an event is then dropped.
///
/// A missing or unreadable file (`current` `None`), a file the index does not hold, or a modification time the
/// platform did not give (0, as `read_bounded_source` records it; the fork's `Number.isFinite` check) is never
/// current, so removals and odd file systems still reach a sync.
pub fn is_file_state_current(current: Option<SourceStat>, tracked: Option<&FileRecord>) -> bool {
    match (current, tracked) {
        (Some(stat), Some(record)) => {
            stat.modified_at != 0 && stat.size == record.size && stat.modified_at == record.modified_at
        }
        _ => false,
    }
}
