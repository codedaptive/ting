use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use persistence_kit::RowStore;

use super::put_search_file::put_search_file;
use crate::database::base::file_error::file_error;
use crate::location::{search_file_owner, search_generation_path};
use crate::StoreError;

pub(super) fn adopt_search_files(
    rows: &dyn RowStore, graph_id: i64, file: &Path,
) -> Result<(), StoreError> {
    let files = switched_files(file)?;
    let Some((&highest, _)) = files.last_key_value() else {
        return Ok(());
    };
    put_search_file(rows, graph_id, 0, &search_generation_path(file, 0), false)?;
    for (generation, path) in files {
        put_search_file(rows, graph_id, generation, &path, generation == highest)?;
    }
    Ok(())
}

fn switched_files(file: &Path) -> Result<BTreeMap<i64, PathBuf>, StoreError> {
    let mut files = BTreeMap::new();
    let Some(folder) = file.parent() else {
        return Ok(files);
    };
    let entries = match folder.read_dir() {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(files),
        Err(error) => return Err(file_error(folder, error)),
    };
    for entry in entries {
        let entry = entry.map_err(|error| file_error(folder, error))?;
        let path = entry.path();
        let Some((store, generation)) = search_file_owner(&path) else {
            continue;
        };
        if generation < 1 || store != file || path != search_generation_path(file, generation) {
            continue;
        }
        if entry.file_type().map_err(|error| file_error(&path, error))?.is_file() {
            files.insert(generation, path);
        }
    }
    Ok(files)
}
