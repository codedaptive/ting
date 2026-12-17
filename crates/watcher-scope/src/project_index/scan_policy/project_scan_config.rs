//! `project_scan_config`: the precedence policy for root-aware project operations.

use std::path::Path;

use source_api::SourceSettings;
use ::shared_model::ScanConfig;

/// Takes one owned snapshot for this operation. Explicit settings replace the project's settings, even when
/// empty; only an absent override loads `root`'s configuration. Watcher sources call this again on scope rebuilds.
/// Use the scan root, not the database's parent: a pinned index may live elsewhere. Keeping the owned snapshot
/// throughout an operation prevents config edits from mixing discovery rules with different extraction overrides.
pub fn project_scan_config(
    root: &Path,
    explicit: Option<&ScanConfig>,
) -> ScanConfig {
    match explicit {
        Some(config) => config.clone(),
        None => source_files::DiskSource.load_scan_config(root),
    }
}
