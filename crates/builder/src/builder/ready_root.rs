use std::io::ErrorKind;
use std::path::Path;

use super::check_init_database::check_init_database;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::InitAnswer;
use crate::folder::index_folder;
use ::index::discard_project_index;
use ::store::location::create_directory_in;
use ::watch_sync::WatchSyncError;

pub(super) fn ready_root(shared: &ServiceShared, root: &Path, key: &HoldKey) -> Result<bool, Result<InitAnswer, WatchSyncError>> {
    let db_path = check_init_database(root, key)?;
    let data_folder = index_folder(key.folder.as_deref());
    let key = &key.root;
    match create_directory_in(root, data_folder.as_deref()) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            return Err(Ok(InitAnswer::AlreadyInitialized { root: key.clone() }));
        }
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
