//! `same_data_folder`: whether two data-folder names resolve to one folder at a root.

use ::store::location::index_dir_in;
use std::path::Path;

/// Whether `folder` and `server` resolve to the same data folder at `root` (`index_dir_in`).
pub(crate) fn same_data_folder(root: &Path, folder: Option<&str>, server: Option<&str>) -> bool {
    index_dir_in(root, folder) == index_dir_in(root, server)
}
