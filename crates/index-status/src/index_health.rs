//! `index_health`: the indexed files whose symbols are missing although their content hash is current.

use shared_model::{FileRecord, IndexHealth, MissingSymbols};

/// The fork's `getIndexHealth` (`4fdda779`, `src/index.ts`:2992-3013): each file goes to the list
/// `shared::missing_symbols` names for it, which holds the per-file rule, or to neither. Both lists are sorted by
/// path, whatever the input order.
pub(crate) fn index_health(files: &[FileRecord]) -> IndexHealth {
    let mut health = IndexHealth::default();
    for file in files {
        match shared_model::missing_symbols(file) {
            Some(MissingSymbols::NeedsReindex) => health.needs_reindex.push(file.path.clone()),
            Some(MissingSymbols::ParseErrors) => health.parse_errors.push(file.path.clone()),
            None => {}
        }
    }
    health.needs_reindex.sort();
    health.parse_errors.sort();
    health
}
