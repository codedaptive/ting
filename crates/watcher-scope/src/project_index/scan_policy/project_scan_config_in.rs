//! `project_scan_config_in`: the project's scan config for an index kept in a named folder.

use std::path::Path;

use ::source_files::ScanConfig;

use super::project_scan_config;

/// `root`'s own settings (`project_scan_config` with no override) with `index_folder` set to `folder`, so the walk
/// and the watcher of the index kept in `folder` skip that folder (server spec rule 39).
pub fn project_scan_config_in(root: &Path, folder: &str) -> ScanConfig {
    ScanConfig { index_folder: folder.to_string(), ..project_scan_config(root, None) }
}
