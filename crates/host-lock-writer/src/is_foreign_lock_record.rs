//! Whether a writer record is no holder's.

use super::{
    is_foreign_lock_record_with_identity, process_index_folder, read_index_identity, WriterLockInfo,
};
use std::path::Path;

/// Applies the shared reused-PID and copied-index rules with the project's index identity in the process's own
/// folder (`CCTING_DIR`), probing the recorded root in that same folder.
/// The identity is read only when the record's root and identity fields make a copied index possible.
pub fn is_foreign_lock_record(record: &WriterLockInfo, project_root: &Path) -> bool {
    is_foreign_lock_record_with_identity(record, project_root, process_index_folder().as_deref(), || {
        read_index_identity(project_root)
    })
}
