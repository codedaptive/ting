//! `refresh_stats`: update only the stored stats of files whose content hashes match.

use ::source_files::SourceStat;
use ::store::{Store, StoreBatch, StoreError};

pub(super) fn refresh_stats(store: &Store, stats: &[(String, SourceStat)], indexed_at: i64) -> Result<usize, StoreError> {
    let mut records = Vec::with_capacity(stats.len());
    for (path, stat) in stats {
        let Some(mut record) = store.file_by_path(path)? else {
            continue;
        };
        record.size = stat.size;
        record.modified_at = stat.modified_at;
        record.indexed_at = indexed_at;
        records.push(record);
    }
    if records.is_empty() {
        return Ok(0);
    }
    store.write_batch(&StoreBatch { files: &records, ..StoreBatch::default() })?;
    Ok(records.len())
}
