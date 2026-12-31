use std::collections::BTreeSet;

use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::pending_references_in_files_after::FILE_CHUNK;

pub(in crate::database) fn file_path_chunks(table: &str, files: &[String]) -> Vec<StoragePredicate> {
    let unique: BTreeSet<_> = files.iter().collect();
    unique.into_iter().collect::<Vec<_>>().chunks(FILE_CHUNK).map(|chunk| {
        let paths = chunk.iter().map(|path| TypedValue::Text(path.to_string())).collect();
        StoragePredicate::In(Column::new(table, "file_path"), paths)
    }).collect()
}
