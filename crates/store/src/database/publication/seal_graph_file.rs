use std::fs;
use std::path::Path;

use super::checkpoint::checkpoint;
use super::file_targets::file_targets;
use super::require_available::require_available;
use super::sync_files::sync_files;
use crate::database::base::file_error::file_error;
use crate::database::base::sync_folder::sync_folder;
use crate::location::remove_database_files;
use crate::{Store, StoreError};

impl Store {
    pub fn seal_graph_file(self, named: &Path) -> Result<(), StoreError> {
        let own = self.layer.as_ref().map_or(&self, |layer| &layer.overlay);
        own.require_writer()?;
        require_available(named)?;
        checkpoint(own)?;
        let path = own.path().to_path_buf();
        self.close()?;
        let files = sync_files(&path)?;
        let targets = file_targets(&files, named)?;
        if let Some(folder) = named.parent() {
            shared::create_owner_only_dir_all(folder).map_err(|e| file_error(folder, e))?;
        }
        let mut tiers = files.iter().zip(&targets);
        let store = tiers.next();
        for (file, target) in tiers.chain(store) {
            fs::rename(file, target).map_err(|e| file_error(target, e))?;
        }
        sync_folder(&path)?;
        sync_folder(named)?;
        for file in &files {
            remove_database_files(file).map_err(|e| file_error(file, e))?;
        }
        for target in &targets {
            make_read_only(target).map_err(|e| file_error(target, e))?;
        }
        Ok(())
    }
}

fn make_read_only(path: &Path) -> std::io::Result<()> {
    let mut permissions = fs::metadata(path)?.permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        permissions.set_mode(0o400);
    }
    #[cfg(not(unix))]
    permissions.set_readonly(true);
    fs::set_permissions(path, permissions)
}
