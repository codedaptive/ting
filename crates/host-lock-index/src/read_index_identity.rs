//! Reading a project's index identity in the process's own folder.

use super::{process_index_folder, read_index_identity_at_database, IndexIdentity};
use ::store::location::database_path_in;
use std::path::Path;

/// The identity of the project's index database in the process's own folder (`CCTING_DIR`, as the store
/// resolves it: `database_path_in(root, process_index_folder())`), or none when its metadata cannot be read.
pub fn read_index_identity(project_root: &Path) -> Option<IndexIdentity> {
    read_index_identity_at_database(&database_path_in(project_root, process_index_folder().as_deref()))
}
