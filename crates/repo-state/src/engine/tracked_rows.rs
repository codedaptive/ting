use std::collections::HashMap;

use ::shared::FileRecord;
use ::source_files::SourceStat;

pub(super) fn tracked_rows(
    files: Vec<FileRecord>,
) -> (Vec<(String, String)>, HashMap<String, (SourceStat, i64)>) {
    let mut tracked = Vec::with_capacity(files.len());
    let mut stamps = HashMap::with_capacity(files.len());
    for file in files {
        let stat = SourceStat { size: file.size, modified_at: file.modified_at };
        stamps.insert(file.path.clone(), (stat, file.indexed_at));
        tracked.push((file.path, file.content_hash));
    }
    (tracked, stamps)
}
