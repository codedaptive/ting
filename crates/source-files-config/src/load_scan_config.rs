//! Discovery settings from one coherent project configuration snapshot.

use std::path::Path;

use source_model::ScanConfig;

use crate::load_parsed_config::load_parsed_config;

/// The four discovery settings from a single validated, mtime-cached snapshot, with owned outputs, and the index
/// folder this process's `CCTING_DIR` sets (`.ccting` by default). Missing, unreadable or malformed config uses empty patterns and overrides.
pub fn load_scan_config(root: &Path) -> ScanConfig {
    let mut scan = load_parsed_config(root).scan;
    scan.index_folder = source_files_paths::env_index_folder();
    scan
}
