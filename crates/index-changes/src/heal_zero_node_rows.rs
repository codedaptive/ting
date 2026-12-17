//! `heal_zero_node_rows`: drop wiped records so a sync can extract them again.

use shared_model::FILE_LEVEL_LANGUAGES;
use graph_api::{FileReads, FileWrites};
use graph_data::GraphError;

/// The fork's `healZeroNodeRows` (`4fdda779`, `src/extraction/index.ts`:3293-3316): even an empty file in a
/// symbol-bearing language keeps a file node, so an error-free zero-node record is a wiped parse. Its matching
/// hash would otherwise keep reconciliation from repairing it. File-level languages legitimately have no nodes;
/// rows with recorded errors are deliberate skip markers, so both are kept. Like the fork, healing has no
/// cancellation checkpoint. `before_delete` runs once, right before the first delete, and never when nothing is
/// healed: a deleted row is a write a job must be marked for first (server spec rule 56), so the caller sets its
/// incomplete mark there; its error is returned before any row is deleted. Returns the deleted records' paths, in
/// `Store::all_files` order (by path).
pub fn heal_zero_node_rows(
    store: &(impl FileReads + FileWrites),
    before_delete: &mut dyn FnMut() -> Result<(), GraphError>,
) -> Result<Vec<String>, GraphError> {
    let mut healed = Vec::new();
    for record in store.all_files()? {
        if record.node_count == 0
            && !FILE_LEVEL_LANGUAGES.contains(&record.language)
            && record.errors.as_ref().is_none_or(Vec::is_empty)
        {
            if healed.is_empty() {
                before_delete()?;
            }
            store.delete_file_rows(&record.path)?;
            healed.push(record.path);
        }
    }
    Ok(healed)
}
