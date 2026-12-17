//! A fixture index settled against the files on disk.

use std::path::Path;

use ::shared_model::FileRecord;
use ::store_location::database_path;
use ::store_handle::Store;
use ::graph_data::StoreBatch;

/// Settle the index under `root` against disk, then finish one empty index job. A record whose file `root.join(path)`
/// is not a regular file is removed with its rows, as a sync removal deletes them (`Store::replace_file_rows`); every
/// other record is rewritten with the file's content hash, size and whole-millisecond mtime (`source_files::stat_of`),
/// its other fields kept; a file on disk with no record is left alone. Then the write count rises by one and the
/// incomplete mark is cleared (`Store::finish_index_job`, server spec rules 52 and 56). The catch-up sync the machine
/// server's builder queues when a tool-form call holds the root then finds no recorded file to re-extract (no
/// `Removed`, `Modified` or `Restat`; a file on disk with no record is still `Added`). It still runs a job, so the
/// tests prime each server with `suspects` and wait for the builder's catch-up-end line (`wait_for_catch_up`) before
/// they compare an answer.
///
/// Two write transactions: it runs as setup before any server opens the index, so no reader sees the gap between
/// them. A removed file's incoming edges are not turned back into pending references as a sync removal does; the
/// fixtures record no extracted rows for the files they remove. Proved by the integration tests that read through it:
/// `partial_answer_sign` (the `zit_cli_partial_*` answers), `routed_tool_commands` (the explore and guidance
/// comparisons, the `suspects_case` reports and the exact `node -f` answers) and `cli_same_answer` (its `callers`,
/// `callees`, `impact`, `implementations` and `affected` checks).
pub(crate) fn settle_index(root: &Path) {
    let writer = Store::open_writer(&database_path(root)).unwrap();
    let (mut rewritten, mut missing) = (Vec::new(), Vec::new());
    for record in writer.all_files().unwrap() {
        match on_disk(root, record) {
            Ok(record) => rewritten.push(record),
            Err(path) => missing.push(path),
        }
    }
    let missing: Vec<&str> = missing.iter().map(String::as_str).collect();
    let batch = StoreBatch { files: &rewritten, ..StoreBatch::default() };
    writer.replace_file_rows(&missing, &batch).unwrap();
    writer.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
    writer.close().unwrap();
}

/// `record` with the disk's hash, size and mtime, or its path when its file is not a regular file.
fn on_disk(root: &Path, record: FileRecord) -> Result<FileRecord, String> {
    let file = root.join(&record.path);
    let metadata = match std::fs::metadata(&file) {
        Ok(metadata) if metadata.is_file() => metadata,
        _ => return Err(record.path),
    };
    let text = std::fs::read_to_string(&file).unwrap();
    Ok(FileRecord {
        content_hash: ::source_model::hash_content(&text),
        size: metadata.len(),
        modified_at: ::source_files_limits::stat_of(&metadata, metadata.len()).modified_at,
        ..record
    })
}
