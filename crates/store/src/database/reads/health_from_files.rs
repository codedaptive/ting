use ::shared::{FileRecord, IndexHealth, MissingSymbols};

use crate::database::base::store_error::StoreError;

pub(in crate::database) fn health_from_files(
    files: impl Iterator<Item = Result<FileRecord, StoreError>>,
) -> Result<IndexHealth, StoreError> {
    let mut health = IndexHealth::default();
    for file in files {
        let file = file?;
        match ::shared::missing_symbols(&file) {
            Some(MissingSymbols::NeedsReindex) => health.needs_reindex.push(file.path),
            Some(MissingSymbols::ParseErrors) => health.parse_errors.push(file.path),
            None => {}
        }
    }
    health.needs_reindex.sort_unstable();
    health.parse_errors.sort_unstable();
    Ok(health)
}
