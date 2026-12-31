use std::path::{Path, PathBuf};

use super::hold::Hold;
use super::hold_key::HoldKey;
use crate::folder::index_folder;
use ::store::location::database_path_in;

pub(super) fn hold_index_file(key: &HoldKey, hold: &Hold) -> PathBuf {
    match &hold.store {
        Some(store) => store.path().to_path_buf(),
        None => database_path_in(Path::new(&key.root), index_folder(key.folder.as_deref()).as_deref()),
    }
}
