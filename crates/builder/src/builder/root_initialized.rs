use std::path::Path;

use super::hold_key::HoldKey;
use crate::folder::index_folder;
use ::store::location::is_initialized_in;

pub(super) fn root_initialized(root: &Path, key: &HoldKey) -> bool {
    is_initialized_in(root, index_folder(key.folder.as_deref()).as_deref())
}
