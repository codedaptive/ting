use std::collections::HashMap;
use persistence_kit::{SqliteShard, TypedValue};
use ::shared::FileRecord;
use super::COLD_SHARD_CHUNK;
use crate::database::base::store_error::StoreError;
use crate::row::{file_record_to_columns, typed_value};

const FILE_COLS: [&str; 10] = [
    "path",
    "content_hash",
    "language",
    "size",
    "modified_at",
    "indexed_at",
    "node_count",
    "errors",
    "generated",
    "test_level",
];

pub(in crate::database) fn write_cold_files(
    shard: &SqliteShard,
    files: &[FileRecord],
) -> Result<usize, StoreError> {
    let mut last: HashMap<&str, &FileRecord> = HashMap::with_capacity(files.len());
    for file in files {
        last.insert(file.path.as_str(), file);
    }
    let mut sorted: Vec<&FileRecord> = last.into_values().collect();
    sorted.sort_unstable_by(|a, b| a.path.cmp(&b.path));

    let mut chunk_rows: Vec<Vec<TypedValue>> = Vec::with_capacity(COLD_SHARD_CHUNK);
    for chunk in sorted.chunks(COLD_SHARD_CHUNK) {
        chunk_rows.clear();
        for file in chunk {
            let cols = file_record_to_columns(file).map_err(StoreError::Row)?;
            chunk_rows.push(cols.into_iter().map(|(_, v)| typed_value(v)).collect());
        }
        shard
            .insert("files", &FILE_COLS, &chunk_rows)
            .map_err(StoreError::Kit)?;
    }
    Ok(files.len())
}
