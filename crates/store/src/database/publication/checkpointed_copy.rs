use std::fs;
use std::path::Path;

use super::checkpointed_files::checkpointed_files;
use super::file_targets::file_targets;
use super::require_available::require_available;
use crate::database::base::file_error::file_error;
use crate::StoreError;

pub(super) fn checkpointed_copy(source: &Path, dest: &Path) -> Result<(), StoreError> {
    let files = checkpointed_files(source)?;
    require_available(dest)?;
    if let Some(folder) = dest.parent() {
        shared::create_owner_only_dir_all(folder).map_err(|e| file_error(folder, e))?;
    }
    let targets = file_targets(&files, dest)?;
    let mut tiers = files.iter().zip(&targets);
    let store = tiers.next();
    for (file, target) in tiers.chain(store) {
        fs::copy(file, target).map_err(|e| file_error(target, e))?;
        make_writable(target).map_err(|e| file_error(target, e))?;
    }
    Ok(())
}

fn make_writable(path: &Path) -> std::io::Result<()> {
    let mut permissions = fs::metadata(path)?.permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        permissions.set_mode(permissions.mode() | 0o200);
    }
    #[cfg(not(unix))]
    permissions.set_readonly(false);
    fs::set_permissions(path, permissions)
}
