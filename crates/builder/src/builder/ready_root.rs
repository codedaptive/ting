use std::io::ErrorKind;
use std::path::Path;

use super::hold_key::HoldKey;
use super::root_initialized::root_initialized;
use super::service_shared::ServiceShared;
use super::InitAnswer;
use crate::folder::index_folder;
use ::index::discard_project_index;
use ::store::location::{create_directory_in, database_path_in, has_schemaless_db_in};
use ::watch_sync::WatchSyncError;

pub(super) fn ready_root(shared: &ServiceShared, root: &Path, key: &HoldKey) -> Result<bool, Result<InitAnswer, WatchSyncError>> {
    let already = || Err(Ok(InitAnswer::AlreadyInitialized { root: key.root.clone() }));
    if root_initialized(root, key) {
        return already();
    }
    let data_folder = index_folder(key.folder.as_deref());
    let data_folder = data_folder.as_deref();
    let db_path = database_path_in(root, data_folder);
    if db_path.is_file() && !has_schemaless_db_in(root, data_folder) {
        if root_initialized(root, key) {
            return already();
        }
        return Err(Err(WatchSyncError::Failed(format!(
            "{} is not a Ting index; init left it untouched",
            db_path.display()
        ))));
    }
    let key = &key.root;
    match create_directory_in(root, data_folder) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => return already(),
        Err(e) => return Err(Err(WatchSyncError::Failed(format!("could not create the index folder of {key}: {e}")))),
        Ok(()) => {}
    }
    if !db_path.is_file() {
        return Ok(false);
    }
    match discard_project_index(&db_path) {
        Ok(Some(warning)) => shared.log(&format!("{key}: {warning}")),
        Ok(None) => {}
        Err(e) => return Err(Err(WatchSyncError::Failed(format!("could not discard the database of {key}: {e}")))),
    }
    Ok(true)
}
