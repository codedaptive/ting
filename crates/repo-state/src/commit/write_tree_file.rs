use std::path::Path;

use crate::VcsError;

pub(super) fn write_tree_file(path: &Path, bytes: &[u8]) -> Result<(), VcsError> {
    let failed = |error: std::io::Error| VcsError::Failed(format!("could not write {}: {error}", path.display()).into());
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(failed)?;
    }
    std::fs::write(path, bytes).map_err(failed)
}
