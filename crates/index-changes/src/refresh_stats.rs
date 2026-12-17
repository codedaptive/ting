//! `refresh_stats`: update only the stored stats of files whose content hashes match.

use ::source_data::SourceStat;
use graph_api::{FileReads, FileWrites};
use graph_data::{GraphError, StoreBatch};

/// Record the stat used by the pre-filter without replacing any extraction rows or other file metadata
/// (`4fdda779`, `src/extraction/index.ts`:4029-4032). Missing records are skipped. All remaining records are written
/// in one transaction; an empty list or one with no remaining records writes nothing. The fork commits each
/// refresh separately and checks WAL backpressure between commits (:4033-4039); this single transaction has no
/// between-commit point. On an overlay write handle the record is written to the overlay as its stat record, so the
/// base's content at the path stays visible and the base is not written. Returns the number of file records written.
pub fn refresh_stats(store: &(impl FileReads + FileWrites), stats: &[(String, SourceStat)]) -> Result<usize, GraphError> {
    let mut records = Vec::with_capacity(stats.len());
    for (path, stat) in stats {
        let Some(mut record) = store.file_by_path(path)? else {
            continue;
        };
        record.size = stat.size;
        record.modified_at = stat.modified_at;
        records.push(record);
    }
    if records.is_empty() {
        return Ok(0);
    }
    store.write_batch(&StoreBatch { files: &records, ..StoreBatch::default() })?;
    Ok(records.len())
}
