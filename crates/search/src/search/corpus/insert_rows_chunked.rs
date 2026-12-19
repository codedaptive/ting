use persistence_kit::{SqliteShard, StorageResult, TypedValue};

const INSERT_ROWS: usize = 65_536;

pub(super) fn insert_rows_chunked<T>(
    shard: &SqliteShard,
    table: &str,
    columns: &[&str],
    items: &[T],
    to_row: impl Fn(&T) -> Vec<TypedValue>,
    progress: &mut dyn FnMut(),
) -> StorageResult<()> {
    insert_chunks(shard, table, columns, items, INSERT_ROWS, to_row, progress)
}

pub(super) fn insert_chunks<T>(
    shard: &SqliteShard,
    table: &str,
    columns: &[&str],
    items: &[T],
    chunk_size: usize,
    to_row: impl Fn(&T) -> Vec<TypedValue>,
    progress: &mut dyn FnMut(),
) -> StorageResult<()> {
    let mut rows = Vec::new();
    for chunk in items.chunks(chunk_size) {
        rows.clear();
        rows.extend(chunk.iter().map(&to_row));
        shard.insert(table, columns, &rows)?;
        progress();
    }
    Ok(())
}
