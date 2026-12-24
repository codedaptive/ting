use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::database::base::file_error::file_error;
use crate::location::{search_index_file_path, sidecar_path};
use crate::StoreError;

pub(super) fn checkpointed_files(path: &Path) -> Result<Vec<PathBuf>, StoreError> {
    let mut files = vec![path.to_path_buf()];
    let search = search_index_file_path(path);
    if search.try_exists().map_err(|e| file_error(&search, e))? {
        files.push(search);
    }
    for file in &files {
        let wal = sidecar_path(file, "-wal");
        match fs::metadata(&wal) {
            Ok(meta) if meta.len() == 0 => {}
            Ok(_) => return Err(StoreError::NotCheckpointed { path: file.clone() }),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(file_error(&wal, error)),
        }
    }
    Ok(files)
}
