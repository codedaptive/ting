use std::path::{Path, PathBuf};

use super::hold_key::HoldKey;
use super::root_initialized::root_initialized;
use super::InitAnswer;
use crate::folder::index_folder;
use ::store::location::{database_path_in, has_schemaless_db_in};
use ::watch_sync::WatchSyncError;

pub(super) fn check_init_database(root: &Path, key: &HoldKey) -> Result<PathBuf, Result<InitAnswer, WatchSyncError>> {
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
    Ok(db_path)
}
