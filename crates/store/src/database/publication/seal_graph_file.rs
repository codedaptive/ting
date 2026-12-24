use std::fs;
use std::path::Path;

use super::checkpoint::checkpoint;
use super::require_available::require_available;
use super::sync_files::sync_files;
use super::sync_folder::sync_folder;
use crate::database::base::file_error::file_error;
use crate::location::{remove_database_files, search_index_file_path};
use crate::{Store, StoreError};

impl Store {
    pub fn seal_graph_file(self, named: &Path) -> Result<(), StoreError> {
        let own = self.layer.as_ref().map_or(&self, |layer| &layer.overlay);
        own.require_writer()?;
        let search = search_index_file_path(named);
        let targets = [named, search.as_path()];
        for target in targets {
            require_available(target)?;
        }
        checkpoint(own)?;
        let path = own.path().to_path_buf();
        self.close()?;
        let files = sync_files(&path)?;
        if let Some(folder) = named.parent() {
            fs::create_dir_all(folder).map_err(|e| file_error(folder, e))?;
        }
        for (file, target) in files.iter().zip(targets) {
            fs::rename(file, target).map_err(|e| file_error(target, e))?;
        }
        sync_folder(&path)?;
        sync_folder(named)?;
        for file in &files {
            remove_database_files(file).map_err(|e| file_error(file, e))?;
        }
        for target in targets.into_iter().take(files.len()) {
            make_read_only(target).map_err(|e| file_error(target, e))?;
        }
        Ok(())
    }
}

fn make_read_only(path: &Path) -> std::io::Result<()> {
    let mut permissions = fs::metadata(path)?.permissions();
    permissions.set_readonly(true);
    fs::set_permissions(path, permissions)
}
