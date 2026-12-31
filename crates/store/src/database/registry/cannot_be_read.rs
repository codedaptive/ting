use std::path::Path;

use crate::database::base::kit_refused_foreign_file::kit_refused_foreign_file;
use crate::StoreError;

pub(super) fn cannot_be_read(path: &Path, error: &StoreError) -> bool {
    match error {
        StoreError::NoIndex { .. } | StoreError::SchemaVersion { .. } => true,
        StoreError::Kit(inner) => error.is_not_a_database() || kit_refused_foreign_file(inner, path),
        _ => false,
    }
}
