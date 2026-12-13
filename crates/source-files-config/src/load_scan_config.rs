//! Discovery settings from one coherent project configuration snapshot.

use std::path::Path;

use source_files_paths::ScanConfig;

use crate::load_parsed_config::load_parsed_config;

/// The four discovery settings from a single validated, mtime-cached snapshot, with owned outputs, and the index
/// folder this process's `CCTING_DIR` sets (`.ccting` by default). Missing, unreadable or malformed config is `ScanConfig::default()`.
pub fn load_scan_config(root: &Path) -> ScanConfig {
    let config = load_parsed_config(root);
    ScanConfig {
        include: config.include,
        exclude: config.exclude,
        include_ignored: config.include_ignored,
        overrides: config.extensions,
        index_folder: source_files_paths::env_index_folder(),
    }
}
