//! The initialized index shared by server selection and CLI upward path resolution.

use super::nearest_index_root_in;
use super::server_data_folder;
use std::path::{Path, PathBuf};

/// `nearest_index_root_in` for the data folder the server's own `CCTING_DIR` names (`server_data_folder`), as
/// the store's `is_initialized` reads it.
pub fn nearest_index_root(probe: &dyn root_api::RootProbe, path: &Path) -> Option<PathBuf> {
    nearest_index_root_in(probe, path, server_data_folder().as_deref())
}
